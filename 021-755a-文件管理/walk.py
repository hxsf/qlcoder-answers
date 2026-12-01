from pathlib import Path
import sys

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("root")
largest = max(root.rglob("*.txt"), key=lambda path: path.stat().st_size)
print(largest.relative_to(root), largest.stat().st_size)
print(largest.read_text(encoding="gbk"))
