"""Verify the archived JSONL maps and dispatch independent, time-limited Rust runs."""

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import gzip
import hashlib
import json
from pathlib import Path
import subprocess
from tempfile import NamedTemporaryFile


TASK = Path(__file__).resolve().parents[1]
ROOT = TASK.parent


def unpack_maps(directory):
    catalog = json.loads((ROOT / "assets/resources.json").read_text())
    collection, = [item for item in catalog["level_collections"] if item["task"] == 150]
    sources = {item["level"]: item for item in collection["sources"]}
    directory.mkdir(parents=True, exist_ok=True)
    maps = {}
    for part in collection["parts"]:
        shard = ROOT / part["path"]
        if shard.stat().st_size != part["bytes"] or hashlib.sha256(shard.read_bytes()).hexdigest() != part["sha256"]:
            raise ValueError(f"shard checksum mismatch: {shard}")
        with gzip.open(shard, "rb") as stream:
            for level in range(part["first_level"], part["last_level"] + 1):
                row = json.loads(stream.readline())
                if row["level"] != level or level in maps or len(row["map"]) != row["x"] * row["y"]:
                    raise ValueError(f"invalid map at level {level}")
                form = "level={level}&x={x}&y={y}&map={map}\n".format(**row).encode("ascii")
                if len(form) != sources[level]["bytes"] or hashlib.sha256(form).hexdigest() != sources[level]["sha256"]:
                    raise ValueError(f"source checksum mismatch at level {level}")
                path = directory / f"{level:03}.json"
                if path.exists():
                    if json.loads(path.read_bytes()) != row:
                        raise ValueError(f"conflicting existing map: {path}")
                else:
                    with NamedTemporaryFile(mode="w", dir=directory, delete=False) as tmp:
                        json.dump(row, tmp, separators=(",", ":"))
                        tmp.write("\n")
                    Path(tmp.name).replace(path)
                maps[level] = path
            if stream.read(1):
                raise ValueError(f"unexpected additional map in {shard}")
    if set(maps) != set(range(200)):
        raise ValueError("expected levels 0 through 199")
    return maps


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--batch", type=Path, default=ROOT / "target/release/ql044-batch")
    parser.add_argument("--solver", type=Path, default=ROOT / "target/release/ql150")
    parser.add_argument("--start", type=int, default=4)
    parser.add_argument("--end", type=int, default=199)
    parser.add_argument("--jobs", type=int, default=3)
    parser.add_argument("--window", type=int, default=16)
    parser.add_argument("--window-workers", type=int, default=1,
                        help="parallel window proofs within each active map")
    backends = ("minisat", "batsat", "cadical")
    parser.add_argument("--backend", choices=backends, default="minisat")
    parser.add_argument("--full-backend", choices=backends,
                        help="full-map SAT backend (defaults to --backend)")
    args = parser.parse_args()
    if not (0 <= args.start <= args.end < 200) or min(args.jobs, args.window, args.window_workers) < 1:
        parser.error("invalid level range, worker count, or window size")
    maps = unpack_maps(args.out / "maps")
    command = [args.batch.resolve(), "--solver", args.solver.resolve(),
               "--backend", args.backend, "--window", str(args.window), "--out", args.out / "by-level"]
    if args.full_backend is not None:
        command.extend(["--full-backend", args.full_backend])
    if args.window_workers != 1:
        command.extend(["--window-workers", str(args.window_workers)])
    # Each native batch runner controls its solver and replay under one 30 s deadline.
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        jobs = {pool.submit(subprocess.run, [*command, maps[n]]): n
                for n in range(args.start, args.end + 1)}
        errors = [jobs[done] for done in as_completed(jobs) if done.result().returncode]
    if errors:
        raise SystemExit(f"execution errors at levels {sorted(errors)}")


if __name__ == "__main__":
    main()
