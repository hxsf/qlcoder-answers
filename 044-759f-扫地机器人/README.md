---
id: 44
hexid: 759f
title: 扫地机器人
source: https://qlcoder.app/task/759f
archived_on: '2026-12-03'
availability: 开放
solution_status: 已解决
levels_passed: 1000
prerequisites:
- 25
points: null
scoring: 按关计分
page_score_label: 1分/关，共 1000 关
levels: 1000
level_points: 每关 1 分
author:
  name: 端着木鱼敲代码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 千里码 扫地
  location: 浙江省|温州
  note: 自从买了扫地机器人。shinian再也没让我扫过地了。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 扫地机器人

## 题面

手机党慎入,图片+广告开始！！！！！！！！！

---

扫地机器人，又称自动打扫机、智能吸尘、机器人吸尘器等，是智能家用电器的一种，能凭借一定的人工智能，自动在房间内完成地板清理工作。一般采用刷扫和真空方式，将地面杂物先吸纳进入自身的垃圾收纳盒，从而完成地面清理的功能。扫地机器人最早在欧美市场进行销售，随着国内生活水平的提高，逐步进入中国。

那么问题来了——

--扫地机器人哪家强？

--天猫商城找[科沃斯](https://ecovacssz.tmall.com/search.htm)！

![题图](question/144610432115588.png)

[科沃斯地宝](http://www.ecovacs.cn/dibao-list.html)（Ecovacs Deebot），是科沃斯集团研制的一款机器人吸尘器，它集拖扫吸于一体，不用人工和水就能将地面打扫干净，且能设定时间预约打扫，自行充电。前方有设置感应器，可侦测障碍物，如碰到墙壁或其他障碍物，会自行转弯，并依据初始设定，走不同的路线，有规划清扫地面。

补个正脸特写

![题图](question/144611916768698.jpg)

---

我是分割线，代表广告结束

---

对于一个优秀扫地机器人来说，可以在复杂的生活场景中（包括厨房，客厅，餐厅，卧室）规避障碍物，并且利用出色的寻路算法最快速的遍历清扫整个室内的每一个小角落！并且不会在某些区域重复打扫，也不会出现某些区域没有扫到。

在这里，我们会给你一个生活的场景，包括地面和障碍物，你需要给扫地机器人选点一个起始点，以及规划后续的打扫路径，使扫地机器人能一次性扫完整个房间。

由于涉及到加速度以及电池续航能力的考虑，一旦扫地机器人选择了一个方向开始运动，除非碰到了障碍物或者明确已经扫过的地面才会选择换方向。否则前方是没扫过的脏的地面就一直向前扫。（考虑到切换方向需要电池成本）

为了方便大家理解，这里有个[小游戏](https://qlcoder.app/train/cr)，其中箱子代表可能出现的障碍物（比如桌子，椅子，床），剩下的就是需要扫的地面啦！你可以点击任意1个地面开始放置扫地机器人，然后按上下左右键控制扫地机器人的方向。

- 本题共1000关,每个会布置一个室内场景，以01的二维矩阵给出，0代表空地，1代表障碍物。
- 为了便于大家理解，前50关有一个[游戏demo](https://qlcoder.app/train/cr)。
- 本题每关1分，共1000分，希望大家通过程序自动化读取地图，以类似[洗刷刷](../034-7581-%E5%96%9C%E5%88%B7%E5%88%B7/README.md)的方式自动化提交。
- 本题完整版（共1000关）已如期上线，点击查看[程序自动提交页面](https://qlcoder.app/train/autocr)。

#### 奖励规则:

首个通关的coder奖励顶配mac一台。(mac官网macbook系列任选)

〔这是原站 2015–2016 年的活动，早已结束，复活版没有奖品。〕

## 首关输入

现站练习页显示的初始关（level 0）共 3 行 3 列。地图按行排列，0 是需要清扫的地面，1 是障碍物。提交内容包括起点坐标及由 u、d、l、r 表示的移动方向。 [本地文件](question/level-0.txt) · [来源](https://qlcoder.app/train/autocr)

## 题解与验证

现站有 1,000 个正式关卡，编号从 0 到 999。2026-12-03 已取得 level 0–999 的正式通过记录，共 **1000/1000 关**。level 0–50 此前已通过，本轮从 level 51 开始使用原生 Rust 客户端逐关取题并提交。[程序提交页](https://qlcoder.app/train/autocr) · [已判通过的起点和路径](solution/accepted.txt)

演示页提供前 50 关的原始数组，去掉最外一圈墙后，数组中的 0 是空地、3 是箱子。level 50 起由登录后的程序提交页给出当前关卡的输入，下方链接保留了 level 50 的原始输入示例。[演示地图](question/mapdata100.js) · [当前关卡格式示例](question/level-50.txt)

两题共用 RustSAT 求解器。默认用 MiniSat 和两组错开的 16×16 窗口，`--backend` 可选 `minisat`、`batsat`、`cadical`。`--full-backend` 可单独指定整图和象限使用的后端，省略时沿用窗口后端。`--proofs` 会以 1 基坐标列出排除的端点、条件必走步和整图上已固定的步。`--quadrants` 额外并行检查两个端点同处一个象限的四种假设。完整模型覆盖跨象限的路线。每张图的标准输出是一行判题参数或 `UNSAT`，统计和证明写到标准错误。[Rust 实现](solution/src/lib.rs) · [窗口证明、转弯约束与链压缩](writeups/window-sat.md) · [窗口走廊与跨窗传播实测](../150-76dd-扫地机器人-2/writeups/levels-161-199.md)

在本题目录执行。前两行批量复现演示关卡，第三行分析演示集之后的第一张正式地图。

```sh
python3 solution/extract_demo.py
cargo run --release --locked -p ql044 -- build/demo/level-*.txt
cargo run --release --locked -p ql044 -- --proofs question/level-50.txt
```

### 关卡 JSON、30 秒批跑与 Rust 提交

已获取的地图逐关保存为 `question/levels/NNN.json`。每份文件含整数 `level`、`x`（行）、`y`（列）及行优先的 01 字符串 `map`。编号 0–49 来自官方演示数组，编号 50 起从正式提交页采录。该页显示当前地图，跳转表单用于回看之前的关卡。[地图目录](question/levels/) · [来源记录](../assets/resources.json)

从本题目录执行以下命令可离线批跑全部已归档地图。每关启动独立的求解进程。30 秒包括启动、窗口预处理、全图求解和回放，超时就终止并回收进程、写下 `timeout`，继续下一张。每关的 `result.tsv` 保存状态和墙钟毫秒数，`solver.log` 保存阶段统计，`answer.txt` 保存通过回放的答案。同一输出目录可以断点续跑；复盘时换一个新目录即可保留原始超时记录。[Rust 批处理器](solution/src/bin/ql044-batch.rs) · [独立性能复盘](writeups/batch-performance.md) · [逐关运行记录](solution/batch-results.tsv)

```sh
cargo build --release --locked -p ql044 --bins
../target/release/ql044-batch --window 8 --out ../target/ql044-run/by-level question/levels
```

第一题的正式提交使用原生 Rust 客户端。它通过登录会话获取当前地图并归档，复用限时批跑结果，回放答案，提交前再次核对当前地图，然后向 `/train/crcheck` 发送包含 CSRF 字段的 POST。成功回执落盘后才将答案写入 `solution/accepted.txt`。网络中断留下的未确认请求会保留在运行目录内，避免重发。远端按顺序放出地图；离线批处理可以跳过超时关，网站需要当前关通过才会放出下一张图。[Rust 提交客户端](solution/src/bin/ql044-submit.rs)

已有 `QLCODER_COOKIE_JAR` 或 `QLCODER_COOKIE` 的会话可直接运行下列命令，也可通过 `--cookie-file 路径` 指定本机已有的 Netscape 文件或单行 Cookie 头。默认连续提交。提交客户端对少于 15,000 个空格的地图使用 8×8 窗口，其余地图使用 16×16，`--window N` 可以手动指定宽度，`--count N` 限定提交关数。复测时指定新运行目录，原目录内的超时记录会保留。

```sh
../target/release/ql044-submit ../target/ql044-run question/levels solution/accepted.txt
```

逐关记录按关号、尝试次数排列。`elapsed_ms` 是本地求解墙钟时间，`website_status` 是该关的最终网站状态，`submission` 给出该次尝试是否收到通过回执。前 51 关标为历史通过。地图 JSON 自身的 SHA-256 收录于资源清单，运行记录中的 `map_sha256` 校验从 JSON 还原的题目输入文本。以下两条从本题目录执行。重建本次 TSV 需要保留在本机的原始运行目录；地图校验可直接在新克隆中执行。[汇总和独立回放程序](solution/report_runs.py) · [归档校验程序](solution/index_levels.py)

```sh
python3 solution/report_runs.py ../target/ql044-run ../target/ql044-review16 --output solution/batch-results.tsv
python3 solution/index_levels.py
```

### 首关手算

现站首关编号为 0。将 [level-0.txt](question/level-0.txt) 的 `map` 每三个字符分为一行，左上、右下是障碍物，其余七格都要清扫。从第一行的中间格出发（零基行号 0、列号 1），依次向右、下、左、下、右滑到头，路径字段为 `rdldr`。下面用数字标出进入每格的次序，起点计为第 1 格。

```text
#12
543
67#
```

从第 3 格向左的一步会连扫第 4、5 格。在本题目录运行以下代码，按遇到边界、障碍或已扫格才停的规则重放路线，输出七个互不重复的位置。

```python
from pathlib import Path
from urllib.parse import parse_qs

level = parse_qs(Path("question/level-0.txt").read_text().strip())
rows, cols = int(level["x"][0]), int(level["y"][0])
floor = {divmod(i, cols) for i, tile in enumerate(level["map"][0]) if tile == "0"}
directions = {"r": (0, 1), "d": (1, 0), "l": (0, -1)}
r, c = 0, 1
order = [(r, c)]
for move in "rdldr":
    dr, dc = directions[move]
    while (r + dr, c + dc) in floor and (r + dr, c + dc) not in order:
        r, c = r + dr, c + dc
        order.append((r, c))
assert len(level["map"][0]) == rows * cols and set(order) == floor
print(order)
```

新站表单采用从 1 开始的行、列坐标。首关提交 `x=1`、`y=2`、`path=rdldr` 后，判题页显示「恭喜你,成功通过此关卡」。
