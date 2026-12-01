from pathlib import Path
import re


statement = Path(__file__).with_name("README.md").read_text(encoding="utf-8")
rows = re.findall(r"^\| (\d+) \| (\d+) \|$", statement, re.MULTILINE)
weights = {int(number): int(weight) for number, weight in rows}
if len(rows) != 15 or set(weights) != set(range(1, 16)):
    raise ValueError("题面表格应包含编号 1 到 15 的全部货物，每件恰好一行")

capacity = 5000
mask = (1 << (capacity + 1)) - 1
reachable = [1]  # 第 0 位代表空车。每步保留位集，供最后反向选货。
for weight in weights.values():
    previous = reachable[-1]
    reachable.append((previous | (previous << weight)) & mask)

best_weight = reachable[-1].bit_length() - 1
remaining = best_weight
best_load = []
for index, (number, weight) in reversed(list(enumerate(weights.items()))):
    if not (reachable[index] >> remaining) & 1:
        best_load.append(number)
        remaining -= weight
print(best_weight)
print("-".join(map(str, reversed(best_load))))
