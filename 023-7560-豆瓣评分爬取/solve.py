from decimal import Decimal
from pathlib import Path
import re


pages = Path(__file__).parent / "question" / "douban-top250" / "source"
ratings = []
for page in sorted(pages.glob("start-*.html")):
    html = page.read_text(encoding="utf-8")
    ratings.extend(Decimal(value) for value in re.findall(r'property="v:average">([\d.]+)<', html))

if len(ratings) != 250:
    raise ValueError(f"榜单应有 250 项，实际读取 {len(ratings)} 项")
print(sum(ratings[:166]))
