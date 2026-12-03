"""校验 044 已归档的地图和资源清单；--write 用当前 JSON 文件刷新快照。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
from tempfile import NamedTemporaryFile


TASK = Path(__file__).resolve().parents[1]
ROOT = TASK.parent
MANIFEST = ROOT / "assets/resources.json"


def inventory():
    files = []
    # The live collector writes .tmp files and renames them into place.
    paths = sorted((TASK / "question/levels").glob("*.json"))
    for path in paths:
        if not re.fullmatch(r"[0-9]{3}\.json", path.name):
            raise ValueError(f"{path}: 关卡文件名格式错误")
        raw = path.read_bytes()
        row = json.loads(raw)
        level = int(path.stem)
        if not isinstance(row, dict) or set(row) != {"level", "x", "y", "map"}:
            raise ValueError(f"{path}: 地图字段错误")
        if (not all(type(row[k]) is int for k in ("level", "x", "y"))
                or row["level"] != level or min(row["x"], row["y"]) < 1):
            raise ValueError(f"{path}: 关号或行列数错误")
        tiles = row["map"]
        if (not isinstance(tiles, str) or len(tiles) != row["x"] * row["y"]
                or tiles.count("0") + tiles.count("1") != len(tiles)):
            raise ValueError(f"{path}: 地图尺寸或字符错误")
        files.append({
            "level": level,
            "path": path.relative_to(ROOT).as_posix(),
            "bytes": len(raw),
            "sha256": hashlib.sha256(raw).hexdigest(),
        })
    if not files:
        raise ValueError("未找到 044 关卡 JSON")
    return files


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="写入资源清单")
    args = parser.parse_args()
    original = MANIFEST.read_bytes()
    manifest = json.loads(original)
    collection, = [c for c in manifest["level_collections"] if c["task"] == 44]
    files = inventory()
    if collection.get("files") == files:
        print(f"044 共 {len(files)} 张地图，路径、字节数及 SHA-256 一致")
        return 0
    if not args.write:
        print(f"044 共 {len(files)} 张地图，资源清单有差异；使用 --write 刷新")
        return 1

    collection["files"] = files
    output = NamedTemporaryFile(dir=MANIFEST.parent, delete=False)
    temporary = Path(output.name)
    try:
        with output:
            output.write((json.dumps(manifest, indent=2, ensure_ascii=False) + "\n").encode())
        temporary.chmod(MANIFEST.stat().st_mode)
        if MANIFEST.read_bytes() != original:
            raise ValueError("资源清单刚被其他进程更新，请重试")
        os.replace(temporary, MANIFEST)
    finally:
        temporary.unlink(missing_ok=True)
    print(f"已登记 044 的 {len(files)} 张地图，合计 {sum(f['bytes'] for f in files)} 字节")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError) as error:
        raise SystemExit(str(error))
