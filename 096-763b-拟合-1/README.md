---
id: 96
hexid: 763b
title: 拟合-1
source: https://qlcoder.app/task/763b
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 12
points: 38.46
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 回归、插值、逼近、拟合...大家会不会傻傻分不清楚
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 拟合-1

## 题面

在数据分析中，经常会根据现有的数据集来预测未来的走势。比如对股市过去的交易数据进行分析来预测未来股市的走向，对过去天气各种指标的分析来预测未来几天的天气

其中比较基础的一种根据现有数据集（点集）描绘未来走势曲线的方式:拟合。

线性拟合是拟合中运用比较广泛的。

matlab和excel都有关于线性拟合的工具包。

![题图](question/145613768581731.jpg)

这里有一个1000行的[文本文件](question/145613865992313.txt)，文件的每一行有2个浮点数，代表一个点的坐标(x,y)。（所有点都在第一象限）

请找出一条直线 `Y=a*X+b`，使文件中所有点和该直线的距离的和最短。

你提交的答案包含2个浮点数a,b,中间用`-`分隔。（举例:`3.14-5.18`）

通过条件：提交答案所得的各点到直线的最短距离的和 <= 1300时，即为通过。

## 题解与验证

对 [1,000 个平面点](question/145613865992313.txt) 拟合直线 `y = ax + b`。每点到直线的垂直距离是 `|a*x+b-y| / sqrt(a²+1)`。题面允许距离总和小于或等于 1,300 的结果。

[nihe.xlsx](nihe.xlsx) 保留了早期的散点图和线性趋势线。用 Python 3.10+ 标准库做普通最小二乘拟合，再用题目实际采用的距离核对是否过线。

```sh
python3 - <<'PYTHON'
from math import hypot
from pathlib import Path
from statistics import linear_regression

rows = Path("question/145613865992313.txt").read_text().splitlines()
points = [tuple(map(float, row.split())) for row in rows]
a, b = linear_regression(*zip(*points))
a, b = round(a, 6), round(b, 6)
print(f"{a}-{b}")
print(sum(abs(a*x+b-y) / hypot(a, 1) for x, y in points))
PYTHON
```

答案 `7.153247-7.996202` 的距离总和约为 `1244.720802`，新站已判定正确。
