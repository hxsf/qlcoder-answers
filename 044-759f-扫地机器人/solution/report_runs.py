"""Replay robot puzzle routes and join batch attempts with the website ledger."""

import argparse
from collections import Counter
from contextlib import ExitStack
import csv
import hashlib
import json
import os
from pathlib import Path
import re
from tempfile import NamedTemporaryFile


TASK = Path(__file__).resolve().parents[1]
METRICS = ("windows", "required", "conditional_moves", "start_candidates", "end_candidates",
           "forced", "chains", "cuts", "preprocessing_ms", "solve_ms", "total_ms")
PROFILE_COLUMNS = ("model_before_sat_ms", "sat_iteration", "first_sat_ms", "later_sat_ms",
                   "extract_ms", "add_cuts_ms")
WINDOW_COLUMNS = ("endpoint_window", "endpoint_regions", "endpoint_ms", "window_feedback",
                  "seeded_moves", "extra_window", "extra_tiles")
COLUMNS = ("level", "attempt", "run", "map_source", "rows", "cols", "floor", "map_sha256",
           "local_status", "elapsed_ms", "limit_ms", "backend", "window", "quadrants",
           "last_logged_stage", *METRICS, "local_x", "local_y", "local_slides",
           "website_status", "submission", "website_route_vs_local")
FORM = re.compile(r"level=([0-9]+)&x=([0-9]+)&y=([0-9]+)&map=([01]+)")
ANSWER = re.compile(r"x=([1-9][0-9]*)&y=([1-9][0-9]*)&path=([udlr]*)")


def parse_record(text):
    match = re.fullmatch(r"level=([0-9]+)&(.+)", text.strip())
    if not match or not ANSWER.fullmatch(match[2]):
        raise ValueError("invalid recorded answer")
    return int(match[1]), match[2]


def read_ledger(path):
    ledger = {}
    for line in path.read_text().splitlines():
        level, answer = parse_record(line)
        if level in ledger:
            raise ValueError(f"{path}: duplicate level {level}")
        ledger[level] = answer
    if set(ledger) != set(range(len(ledger))):
        raise ValueError(f"{path}: missing accepted level")
    return ledger


def by_level(paths, total):
    result = {}
    for path in paths:
        if not path.stem.isascii() or not path.stem.isdecimal():
            raise ValueError(f"unexpected level filename: {path}")
        level = int(path.stem)
        if level in result or level >= total:
            raise ValueError(f"duplicate or out-of-range level: {path}")
        result[level] = path
    return result


def run_records(root, kind, total):
    records = {}
    for level, path in by_level((root / kind).glob("*.txt"), total).items():
        try:
            text = path.read_text()
        except FileNotFoundError:
            # A pending marker is removed immediately after its durable receipt is saved.
            if kind == "pending":
                continue
            raise
        n, answer = parse_record(text)
        if n != level:
            raise ValueError(f"{path}: recorded level differs from filename")
        records[n] = answer
    return records


def read_run(root, total):
    by = root / "by-level"
    if not by.is_dir():
        raise ValueError(f"missing run directory {by}")
    attempts = by_level((p for p in by.iterdir() if p.is_dir()), total)
    # Read transient markers before receipts so a concurrent confirmation supersedes its marker.
    pending = run_records(root, "pending", total)
    receipts = run_records(root, "receipts", total)
    for n in pending.keys() | receipts.keys():
        if n not in attempts:
            if not (by / str(n)).is_dir():
                raise ValueError(f"{root}: level {n} has a POST record but no local attempt")
            attempts[n] = by / str(n)
        if n in receipts and n in pending and receipts[n] != pending[n]:
            raise ValueError(f"{root}: level {n} has conflicting receipt and pending answers")
    return root, attempts, pending, receipts


def read_form(path):
    match = FORM.fullmatch(path.read_text().strip())
    if not match:
        raise ValueError(f"{path}: invalid input form")
    n, x, y, tiles = match.groups()
    return dict(level=int(n), x=int(x), y=int(y), map=tiles)


def read_map(level, archive, attempts):
    board = None
    if archive:
        board = read_form(archive) if archive.suffix == ".txt" else json.loads(archive.read_bytes())
    for _, directory, _, _ in attempts:
        path = directory / "input.txt"
        if not path.exists():
            if (directory / "result.tsv").exists():
                raise ValueError(f"{directory}: published result lacks input")
            continue
        other = read_form(path)
        if board is not None and other != board:
            raise ValueError(f"{path}: conflicting map")
        board = other
    if board is None:
        return None, {"map_source": "none"}
    x, y, tiles = board["x"], board["y"], board["map"]
    if (board["level"] != level or min(x, y) <= 0 or x*y != len(tiles)
            or not re.fullmatch("[01]+", tiles)):
        raise ValueError("invalid map")
    raw = f"level={level}&x={x}&y={y}&map={tiles}\n".encode("ascii")
    return board, dict(map_source="archive" if archive else "batch_only", rows=x, cols=y,
                       floor=tiles.count("0"), map_sha256=hashlib.sha256(raw).hexdigest())


def replay(answer, board):
    match = ANSWER.fullmatch(answer)
    if not match or board is None:
        raise ValueError("invalid answer or missing map for replay")
    x, y, path = match.groups()
    r, c = int(x)-1, int(y)-1
    h, w = board["x"], board["y"]
    tiles = bytearray(board["map"], "ascii")
    if not (0 <= r < h and 0 <= c < w and tiles[r*w+c] == 48):
        raise ValueError("route starts outside floor")
    tiles[r*w+c] = 49
    steps = {"u": (-1, 0), "d": (1, 0), "l": (0, -1), "r": (0, 1)}
    for move in path:
        dr, dc = steps[move]
        old = r, c
        while 0 <= r+dr < h and 0 <= c+dc < w and tiles[(r+dr)*w+c+dc] == 48:
            r, c = r+dr, c+dc
            tiles[r*w+c] = 49
        if (r, c) == old:
            raise ValueError("empty slide")
    if 48 in tiles:
        raise ValueError("unswept floor")
    return x, y, len(path)


def window_workers(directory, settings):
    configured = int(settings["window_workers"]) if "window_workers" in settings else None
    experiment = directory / "review-config.json"
    if experiment.is_file():
        config = json.loads(experiment.read_bytes())
        if "workers" in config:
            workers = config["workers"]
            if type(workers) is not int or (configured is not None and configured != workers):
                raise ValueError(f"{experiment}: inconsistent window worker count")
            configured = workers
    if configured is None:
        return 1  # The original solver processed windows sequentially.
    if configured < 1:
        raise ValueError(f"{directory}: invalid window worker count")
    return configured


def full_profile(log):
    # Counters are snapshots taken on phase entry. A killed operation adds
    # nothing until the next snapshot; discard a partially written final line.
    row = {}
    thread = None
    counted = set()
    for match in re.finditer(r"^full_phase=[^\n]+\n", log, re.MULTILINE):
        fields = dict(word.split("=", 1) for word in match[0].split() if "=" in word)
        phase = fields["full_phase"]
        source = fields.get("thread")
        if not source or (thread is not None and (source != thread or phase == "propagate")):
            return {}  # Multiple full::solve calls cannot share a set of counters.
        thread = source
        if phase == "sat":
            iteration = int(fields["iteration"])
            row["sat_iteration"] = iteration
            if iteration == 1:
                row["model_before_sat_ms"] = fields["full_elapsed_ms"]
                counted.add("first_sat_ms")
            else:
                counted.add("later_sat_ms")
        elif phase in {"extract", "add_cuts"}:
            counted.add(f"{phase}_ms")
        row.update((key, fields[key]) for key in counted if key in fields)
    return row


def collect_attempt(directory, board, verified, accepted, include_profile=False):
    path = directory / "result.tsv"
    if not path.exists():
        return {"local_status": "unfinished" if board else "no_map"}
    match = re.fullmatch(r"(sat|unsat|timeout|error)\t([0-9]+)\n?", path.read_text())
    if not match:
        raise ValueError(f"{path}: invalid result")
    status, elapsed = match[1], int(match[2])
    settings = dict(line.split("=", 1) for line in (directory / "settings.txt").read_text().splitlines())
    row = {k: settings[k] for k in ("backend", "window", "quadrants", "limit_ms")}
    row["window_workers"] = window_workers(directory, settings)
    limit = int(row["limit_ms"])
    if (limit <= 0 or (status == "timeout" and elapsed < limit)
            or (status in {"sat", "unsat"} and elapsed >= limit)):
        raise ValueError(f"{path}: inconsistent deadline")
    log = (directory / "solver.log").read_text()
    full_backends = {name.lower() for name in re.findall(r"^full_backend=([\w-]+)\b", log, re.MULTILINE)}
    if "full_backend" in settings:
        full_backends.add(settings["full_backend"].lower())
    if len(full_backends) > 1:
        raise ValueError(f"{directory}: inconsistent full solver backend")
    row["full_backend"] = next(iter(full_backends), row["backend"])
    if include_profile:
        transforms = set(re.findall(r"^grid_transform=([\w-]+)\b", log, re.MULTILINE))
        if "grid_transform" in settings:
            transforms.add(settings["grid_transform"])
        if len(transforms) > 1:
            raise ValueError(f"{directory}: inconsistent grid transform")
        row["grid_transform"] = next(iter(transforms), "identity")
        if row["quadrants"] == "false":
            row.update(full_profile(log))
    metrics = dict(re.findall(r"\b(\w+)=([0-9]+(?:\.[0-9]+)?)\b", log))
    if include_profile:
        for key in ("endpoint_window", "endpoint_regions", "endpoint_ms", "extra_window", "extra_tiles"):
            if key in metrics:
                row[key] = metrics[key]
        for key in ("endpoint_window", "extra_window"):
            if key in settings:
                row.setdefault(key, settings[key])
        if "tile_seeded" in metrics or "overlap_fixed" in metrics:
            row["seeded_moves"] = metrics.get("tile_seeded", metrics.get("overlap_fixed"))
            row["window_feedback"] = "1"
        if "window_feedback" in settings:
            feedback = settings["window_feedback"]
            row.setdefault("window_feedback", feedback if feedback != "auto"
                           else str(int(settings["endpoint_window"] != "off")))
        if int(metrics.get("full_chains", 0)) > 0:
            row["chains"] = metrics["full_chains"]
            row["forced"] = metrics["full_forced"]
    if "floor" in metrics and int(metrics["floor"]) != board["map"].count("0"):
        raise ValueError(f"{directory}: log and map disagree")
    row.update({k: metrics[k] for k in METRICS if k in metrics})
    row.update(local_status=status, elapsed_ms=elapsed)
    phases = re.findall(r"^full_phase=([a-z_]+)\b", log, re.MULTILINE) if status == "timeout" else []
    if phases:
        row["last_logged_stage"] = f"full_{phases[-1]}"
    elif "total_ms" in metrics:
        row["last_logged_stage"] = "global_solve_complete"
    elif "preprocessing_ms" in metrics:
        row["last_logged_stage"] = "preprocessing_complete"
    elif "windows_done" in metrics or re.search(r"\bwindow_begin\b", log):
        row["last_logged_stage"] = "window_proofs_in_progress"
    else:
        row["last_logged_stage"] = "no_stage_stat"
    answer_path = directory / "answer.txt"
    if status == "sat":
        answer = answer_path.read_text().strip()
        if answer not in verified:
            verified[answer] = replay(answer, board)
        row["local_x"], row["local_y"], row["local_slides"] = verified[answer]
        if accepted:
            row["website_route_vs_local"] = "same" if answer == accepted else "different_valid"
    elif answer_path.exists() or (status == "unsat" and accepted):
        raise ValueError(f"{directory}: non-SAT result conflicts with a solution")
    return row


def rows_for_level(n, archive, runs, accepted, historical_last, source_hash, local_answers, include_profile=False):
    attempts = [(root, levels[n], pending.get(n), receipts.get(n))
                for root, levels, pending, receipts in runs if n in levels]
    board, info = read_map(n, archive, attempts)
    if source_hash is not None and info.get("map_sha256") != source_hash:
        raise ValueError("map differs from the archived source SHA-256")
    info.update(level=n, website_status="accepted" if accepted else "no_record")
    verified = {}
    if accepted:
        verified[accepted] = replay(accepted, board)
    if not attempts:
        yield dict(info, local_status="not_run" if board else "no_map",
                   submission="historical_before_run" if accepted and n <= historical_last else "no_attempt")
    verdicts = set()
    for i, (root, directory, pending, receipt) in enumerate(attempts, 1):
        row = collect_attempt(directory, board, verified, accepted, include_profile)
        verdicts.add(row["local_status"])
        if {"sat", "unsat"} <= verdicts:
            raise ValueError("one run found a path for a map another run reported UNSAT")
        if (receipt or pending) and row["local_status"] != "sat":
            raise ValueError(f"{root}: POST record without a SAT result")
        if receipt:
            if receipt != accepted:
                raise ValueError(f"{root}: confirmed receipt differs from website ledger")
            submission = "confirmed"
        elif pending:
            if pending not in verified:
                verified[pending] = replay(pending, board)
            submission = "pending_unconfirmed"
        elif accepted and n <= historical_last:
            submission = "historical_before_run"
        else:
            submission = "no_receipt" if row["local_status"] == "sat" else "not_submitted"
        yield dict(info, **row, attempt=i, run=root.as_posix(), submission=submission)
    # Every entry in verified has been replayed. Keep one route for each level
    # whose solution is not already available in the separate judge ledger.
    if local_answers is not None and not accepted and verified:
        local_answers.write(f"level={n}&{next(iter(verified))}\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runs", nargs="+", type=Path, help="run roots in attempt order")
    parser.add_argument("--task", choices=("044", "150"), default="044")
    parser.add_argument("--maps", type=Path, help="directory of extracted per-level JSON maps")
    parser.add_argument("--accepted", type=Path, help="existing judge ledger")
    parser.add_argument("--levels", type=int)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--local-answers", type=Path,
                        help="write one replayed route per solved level without judge acceptance")
    args = parser.parse_args()
    task = TASK if args.task == "044" else TASK.parent / "150-76dd-扫地机器人-2"
    total, historical_last = (1000, 50) if args.task == "044" else (200, 3)
    if args.levels is None:
        args.levels = total
    args.maps = args.maps or (task / "question/levels" if args.task == "044"
                              else task.parent / "target/ql150-batch/maps")
    args.accepted = args.accepted or task / "solution/accepted.txt"
    if not args.maps.is_dir() or not 1 <= args.levels <= total:
        parser.error("invalid map directory or level count")
    outputs = [args.output] if args.local_answers is None else [args.output, args.local_answers]
    if len({p.resolve() for p in [*outputs, args.accepted]}) != len(outputs) + 1:
        parser.error("report, local answers and judge ledger must be different files")
    if len({p.resolve() for p in args.runs}) != len(args.runs):
        parser.error("the same run directory was provided twice")
    runs = [read_run(path, args.levels) for path in args.runs]
    accepted = read_ledger(args.accepted)
    if len(accepted) > args.levels:
        raise ValueError("website level exceeds declared range")
    maps = by_level(args.maps.glob("*.json"), args.levels)
    hashes = {}
    if args.task == "150":
        manifest = json.loads((task.parent / "assets/resources.json").read_bytes())
        src, = (c for c in manifest["level_collections"] if c["task"] == 150)
        hashes = {row["level"]: row["sha256"] for row in src["sources"]}
        if set(hashes) != set(range(total)):
            raise ValueError("missing source hashes in the official map collection")
        for n in range(min(historical_last + 1, args.levels)):
            maps.setdefault(n, task / f"question/{n}.txt")
        confirmed = {n for _, _, _, receipts in runs for n in receipts}
        for n in accepted:
            if n > historical_last and n not in confirmed:
                raise ValueError(f"level {n}: accepted ledger entry lacks a receipt in the supplied runs")
    # Save only complete reports, including when a live run is being checkpointed.
    counts = Counter()
    temporaries = []
    try:
        with ExitStack() as stack:
            files = []
            for out in outputs:
                temp = stack.enter_context(NamedTemporaryFile(
                    mode="w", encoding="utf-8", newline="", dir=out.parent, delete=False))
                temporaries.append(Path(temp.name))
                files.append(temp)
            columns = list(COLUMNS)
            if args.task == "150":
                window_index = columns.index("window")
                columns[window_index:window_index] = ["full_backend", "grid_transform"]
                columns.insert(columns.index("window") + 1, "window_workers")
                columns.extend(PROFILE_COLUMNS)
                columns.extend(WINDOW_COLUMNS)
            writer = csv.DictWriter(files[0], fieldnames=columns, delimiter="\t", lineterminator="\n")
            writer.writeheader()
            local_answers = files[1] if args.local_answers is not None else None
            for n in range(args.levels):
                try:
                    for row in rows_for_level(n, maps.get(n), runs, accepted.get(n),
                                              historical_last, hashes.get(n), local_answers,
                                              include_profile=args.task == "150"):
                        if args.task == "044":
                            row.pop("window_workers", None)
                            row.pop("full_backend", None)
                        writer.writerow(row)
                        counts[row["local_status"]] += 1
                except (ValueError, OSError, KeyError) as exc:
                    raise ValueError(f"level {n}: {exc}") from None
        for tmp, out in zip(temporaries, outputs):
            os.replace(tmp, out)
    finally:
        for tmp in temporaries:
            tmp.unlink(missing_ok=True)
    print(f"website_accepted={len(accepted)} archive_maps={len(maps)} rows={sum(counts.values())}",
          *(f"{key}={value}" for key, value in sorted(counts.items())))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as error:
        raise SystemExit(str(error))
