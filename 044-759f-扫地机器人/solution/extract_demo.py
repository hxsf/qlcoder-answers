"""Extract the 50 maps in the site's archived demo into build/demo/."""
import json
from pathlib import Path
import re

task = Path(__file__).resolve().parents[1]
source = (task / "question/mapdata100.js").read_text()
destination = task / "build/demo"
destination.mkdir(parents=True, exist_ok=True)
boards = re.findall(r"levels\[(\d+)\]\s*=\s*(\[.*?\]);", source, re.DOTALL)
if [int(level) for level, _ in boards] != list(range(50)):
    raise ValueError("expected demo levels 0 to 49")
for level, data in boards:
    rows = json.loads(data)
    height, width = len(rows), len(rows[0])
    if min(height, width) <= 2 or any(len(row) != width for row in rows):
        raise ValueError(f"level {level}: invalid dimensions")
    tiles = []
    for r, row in enumerate(rows):
        for c, value in enumerate(row):
            if r in (0, height - 1) or c in (0, width - 1):
                if value != 1:
                    raise ValueError(f"level {level}: invalid border")
            elif value in (0, 3):
                tiles.append("1" if value == 3 else "0")
            else:
                raise ValueError(f"level {level}: invalid tile {value}")
    line = f"level={level}&x={height-2}&y={width-2}&map={''.join(tiles)}"
    (destination / f"level-{int(level):02}.txt").write_text(line + "\n", encoding="ascii")
