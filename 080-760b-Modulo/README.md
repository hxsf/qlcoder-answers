---
id: 80
hexid: 760b
title: Modulo
source: https://qlcoder.app/task/760b
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
levels_passed: 1
prerequisites:
- 25
points: null
scoring: 按关计分
page_score_label: 第x关得x/2分，现有 61 关
levels: 61
level_points: 第 x 关得 x/2 分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 此题应该是最简单的mac题了，mac什么手快有手慢无啊...
statement_source: 现站题面
---

# Modulo

## 题面

![题图](question/145214873650932.jpeg)

ticalc是在pc普及之前比较风靡的可编程计算器。

在国内也有对应的非常流行的设备，我们称之为 文曲星。
然而文曲星的主要功能如下:
![题图](question/145214892351378.png)

当然我们跟父母说得必然是查单词啦~~

在那个时代，有很多非常有意思的基于ticalc和文曲星的puzzle打发了无数的晚自习早自习…
其中公认的最最最有挑战的puzzle,莫过于modu10了。

![题图](question/145214917249126.gif)

举例:

每关会提供一个n行m列的二维地图，这里(n=3,m=3)
初始值

```
010
011
010
```

然后每关会提供a块piece。（这里等于3）

piece1 由3块组成,格式为:`X.,XX`,该格式代表的形状如下:

```
X
XX
```

piece2 由2块组成,格式为`XX`,该格式代表的形状如下:

```
XX
```

piece3 由3块组成,格式为`X,X,X`,该格式代表的形状如下:

```
X
X
X
```

再提供一个modu值，这里的modu=2。

然后你可以把这3块piece放在地图上任意一个位置,不能超出地图的边界。piece不可旋转,每个piece只能用1次也必须用1次。

当你放置一个piece之后，地图上被这个piece覆盖的格子的值会相应的加1。
如果格子中的值等于modu,又会被重置为0..

地图最初的状态

```
010
011
010
```

如果把piece1放在地图的1,1位置(第2行第2列)
piece放置的位置:

```
000
0X0
0XX
```

地图变成了:

```
010
001
001
```

接着把piece2放在地图的0,1位置(第1行第2列)
piece放置的位置:

```
0XX
000
000
```

map变成了

```
001
001
001
```

接着再把piece3放在地图的0,2位置(第一行第三列)
piece放置的位置:

```
00x
00x
00x
```

map变成了

```
000
000
000
```

当map中的每个元素都是0，该题通过。

因此对于以上这关,3个piece的正确的摆放位置是(1,1)(0,1)(0,2),最终编码为:`110102`

对于例子中的这关,你将得到这样一个输入信息。

```
{"map":["010","011","010"],"pieces":["X.,XX","XX","X,X,X"]}
```

提交以下信息可以通过此关。

```
110102
```

本题共63关，第x关得x/2分。(第1关0.5分,第30关15分)

附上自动化提交页面的[传送门](https://qlcoder.app/train/automodu)

现在共 61 关（题面里说的 63 关是原站的）。

#### 奖励规则:

首个通关的coder奖励顶配mac一台。(mac官网macbook系列任选)

〔这是原站 2015–2016 年的活动，早已结束，复活版没有奖品。〕

## 本地示例

题面用一个 3 × 3 的地图和三个图块演示输入格式。[example.json](question/example.json) 保留了这个示例的 `map` 和 `pieces` 字段。现站的 61 个正式关卡通过登录后的[练习入口](https://qlcoder.app/train/automodu)访问。

## 首关输入

练习入口展示的第一关使用模数 2，地图为 3 × 3，提供两个单格图块。后续关卡随账号进度展示。 [本地文件](question/level-1.json) · [来源](https://qlcoder.app/train/automodu)

## 题解与验证

现站首关编号为 1。读取 [level-1.json](question/level-1.json)，初始棋盘只有第 0 行第 0、2 列为 1。两个图块都是单格 `X`，模数为 2，在这两格各放一个即可归零。

| 放置步骤 | 零基坐标（行，列） | 第一行 | 第二行 | 第三行 |
| --- | --- | --- | --- | --- |
| 初始 | — | 101 | 000 | 000 |
| 第一个 X | (0, 0) | 001 | 000 | 000 |
| 第二个 X | (0, 2) | 000 | 000 | 000 |

按图块顺序拼接行号和列号，保留开头的零，首关 `solution` 为 **`0002`**。题面演示的 `110102` 对应 [example.json](question/example.json) 中的三块图形。

在本题目录运行以下代码可重放两次放置并验证最终棋盘。

```python
import json
from pathlib import Path

level = json.loads(Path("question/level-1.json").read_text())
board = [list(map(int, row)) for row in level["map"]]
assert level["pieces"] == ["X", "X"]
for r, c in [(0, 0), (0, 2)]:
    board[r][c] = (board[r][c] + 1) % int(level["modu"])
assert all(cell == 0 for row in board for cell in row)
```

在新站提交首关的 `solution=0002` 后，判题页显示两个图块分别落在 (0, 0)、(0, 2)，最终九格全为 0，并提示「恭喜你,成功通过此关卡」。已验证 1/61 关。
