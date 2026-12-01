from itertools import combinations
from pathlib import Path
import re


statement = Path(__file__).with_name("README.md").read_text(encoding="utf-8")
rows = re.findall(r"^\| (\d+) \| (\d+) \|$", statement, re.MULTILINE)
weights = {int(number): int(weight) for number, weight in rows}
if len(rows) != 15 or set(weights) != set(range(1, 16)):
    raise ValueError("题面表格应包含编号 1 到 15 的全部货物，每件恰好一行")

best_weight = 0
best_load = ()
for count in range(1, len(weights) + 1):
    for load in combinations(weights, count):
        weight = sum(weights[number] for number in load)
        if best_weight < weight <= 5000:
            best_weight, best_load = weight, load

print(best_weight)
print("-".join(map(str, best_load)))
