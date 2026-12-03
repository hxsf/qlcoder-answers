---
id: 150
hexid: 76dd
title: 扫地机器人-2
source: https://qlcoder.app/task/76dd
archived_on: '2026-12-03'
availability: 开放
solution_status: 已解决
levels_passed: 200
prerequisites:
- 44
points: null
scoring: 按关计分
page_score_label: 5分/关，共 200 关
levels: 200
level_points: 每关 5 分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 房子越换越大，扫地的还是那一台。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 扫地机器人-2

## 题面

[扫地机器人](../044-759f-%E6%89%AB%E5%9C%B0%E6%9C%BA%E5%99%A8%E4%BA%BA/README.md)的房间扫完了？换大房子。

规则和扫地机器人完全一样：给你一个房间的地图，0代表空地，1代表障碍物。你要给扫地机器人选一个起始点，再规划后续的打扫路径，使它一次性扫完整个房间。机器人一旦选了一个方向开始运动，就一直向前扫，碰到障碍物或者已经扫过的地面才能换方向。

- 本题共200关（第0关到第199关），房间都是正方形的：第0关是110×110，最后一关是2000×2000。
- 房间太大，这次没有游戏demo，地图也不在网页上显示：每一关的地图是一个文本文件，到[程序自动提交页面](https://qlcoder.app/train/autocr2)下载。
- 本题每关5分，共1000分。过了一关才能做下一关。

## 地图与提交

全部 200 关已按编号归档为 8 个 gzip 压缩的 JSONL 文件，每片 25 关。每行的 `level`、`x`、`y` 为整数，`map` 为按行展开的字符串。解压后可按编号提取任意关。官方原始文本共 271,101,592 字节，逐关还原后的 SHA-256 均与下载文件一致。[地图目录](question/) · [分片和原始文件校验清单](../assets/resources.json)

地图文件按 `level=…&x=…&y=…&map=…` 给出。这里的 `x`、`y` 分别是行数和列数，`map` 从左到右逐行排列。空地为 0，障碍为 1。

| 编号 | 地图 | 空地数 | 原始文件 |
| --- | --- | ---: | --- |
| 0 | 110 × 110 | 8,068 | [0.txt](question/0.txt) · [来源](https://qlcoder.app/uploads/automap2/0.txt) |
| 1 | 120 × 120 | 9,542 | [1.txt](question/1.txt) · [来源](https://qlcoder.app/uploads/automap2/1.txt) |
| 2 | 130 × 130 | 11,241 | [2.txt](question/2.txt) · [来源](https://qlcoder.app/uploads/automap2/2.txt) |
| 3 | 140 × 140 | 13,157 | [3.txt](question/3.txt) · [来源](https://qlcoder.app/uploads/automap2/3.txt) |

按从 1 开始的行、列填写起点 `x`、`y`。`path` 每个字符表示一次滑行，`u`、`d`、`l`、`r` 分别表示上、下、左、右。登录后以 POST 提交到 `/train/crcheck2`，同时带上同一会话提交页的 `_token`。网站按关卡顺序判题。[程序自动提交页面](https://qlcoder.app/train/autocr2)

## 题解与验证

截至 2026-12-03，网站已连续通过 **200/200 关（level 0–199），整题已解决**。Rust 客户端按关号提交，取得成功回执后登记。逐关 TSV 区分本地求解、回放与网站通过。[通过路线台账](solution/accepted.txt) · [逐关尝试与回执](solution/batch-results.tsv)

首轮用 30 秒限时跑过 level 4–199 全部 196 张地图，解出 62 张，134 张超时。首次慢关复盘又解出 33 张，将进度推进到 level 98。[首轮结果与慢关复盘](writeups/batch-performance.md)

level 99 首次通过使用 28×28 窗口与 MiniSat，耗时 27.822 秒。窗口使用稠密局部编号后，用 MiniSat 证明窗口、CaDiCaL 处理整图，并复用消环图。最终 release 用 22×22 窗口和 8 个窗口线程，求解与独立回放合计 11.464 秒。整图日志区分建模、首次 SAT、增量 SAT、提环和添加子句。[level 99 各窗宽、后端与慢关复测](writeups/level-99.md)

此前整批复测覆盖 level 99–199 的 101 张图，63 张在 30 秒内完成求解和回放，38 张的所有复测均超时。该批新增网站通过 62 关。

随后单独复测 level 161 和 199。窗口内先压缩必走走廊，level 161 在 24.224 秒完成求解和回放，Rust 提交获判通过。level 199 使用 26×26 窗口，将第一组已证实的移动用于第二组，在 23.237 秒内完成原图回放。此时 level 164 和 199 的路线已保存，供后续按关号提交。[两关复盘及复现命令](writeups/levels-161-199.md)

末批有 36 张地图需要新解。26 窗、8 线程并启用跨窗传播，一次解出 33 张。level 162、167、181 经调整窗口或地图方向后均在时限内解出。Rust 顺序提交这 36 条新路线及此前已解的 164、199，新增 38 个网站通过记录。[末批计时与三关复现命令](writeups/levels-161-199.md#剩余-38-关)

### 首四关的历史记录

2026-12-03，程序从正式接口依次提交 level 0–3，四次均收到「恭喜你,成功通过此关卡」。下表的起点和滑动次数取自实际提交内容，坐标从 1 开始。端点和压缩统计取自逐窗验证全部端点候选的模式，当前使用 `--proofs` 可开启。四条路线均已逐格回放。这四关是本次批跑开始前的通过记录。[已判通过的路径](solution/accepted.txt)

| level | 起点（行，列） | 滑动次数 | 窗口筛选后的候选起点 / 终点 | 整图固定的有向步 | 压缩后的链数（含单格链） |
| ---: | --- | ---: | ---: | ---: | ---: |
| 0 | (66, 41) | 4,450 | 3,961 / 7,730 | 0 | 8,068 |
| 1 | (34, 84) | 5,358 | 3 / 2 | 8,592 | 950 |
| 2 | (20, 116) | 6,283 | 27 / 16 | 10,024 | 1,217 |
| 3 | (138, 18) | 7,179 | 8 / 3 | 11,693 | 1,464 |

level 0 的窗口给出 10,462 条条件必走步（逐窗计数，含重叠），全图在端点仍未定位时保留这些条件。level 1 找到 4 个至少含一个端点的窗口，将 9,542 格压成 950 条链。两关的四个同象限端点假设都无解，跨象限的完整模型均找到路线。level 3 实际提交的路径超过站点为 GET 给出的 7,000 字符上限，程序使用 POST 判过。[模型与证明](../044-759f-扫地机器人/writeups/window-sat.md)

首次提交时在 Apple M2 上使用当时的 release 构建、16×16 窗口和 `--quadrants`，顺序运行两个后端各一次。下表是每张图的窗口分析和全图求解总耗时，包含四个象限检查，不含编译、联网和提交时间。

| 后端 | level 0 | level 1 |
| --- | ---: | ---: |
| MiniSat | 8.70 秒 | 9.85 秒 |
| BatSat | 10.32 秒 | 11.70 秒 |

在 level 1 上，MiniSat 的 9.85 秒中有 9.83 秒用于窗口证明。完成压缩后，全图求解连同四个象限检查耗时约 20 毫秒。这组测量覆盖 110×110 和 120×120 两张地图。末关 2000×2000 的限时测量见本轮复盘。[慢关复盘](writeups/batch-performance.md)

本题 crate 复用第 044 题的 RustSAT 实现。在本题目录执行以下命令，第一条离线求解前四关，第二条用 BatSat 和四个象限复核 level 1。

```sh
cargo run --release --locked -p ql150 -- question/{0,1,2,3}.txt
cargo run --release --locked -p ql150 -- --backend batsat --quadrants question/1.txt
```

### 从已归档 JSON 批跑与提交

在本题目录执行以下命令。脚本逐片校验压缩文件，并将每张地图还原为原题输入，核对字节数和 SHA-256 后写入运行目录的 `maps/`。默认从 level 4 跑到 199，使用 MiniSat 和 16×16 窗口，同时运行三张图。每张图由 Rust 批处理器单独计时，求解与独立回放共用 30 秒。到时终止并回收子进程，记录 `timeout`，继续处理后面的地图。[批跑入口](solution/run_batch.py) · [Rust 限时与回放实现](../044-759f-扫地机器人/solution/src/bin/ql044-batch.rs)

```sh
cargo build --release --locked -p ql044 -p ql150 --bins
python3 solution/run_batch.py --out ../target/ql150-batch
```

对单关复测时可把 CPU 用在同一张图的窗口上。例如从本题目录执行下列命令，以四个窗口线程复测 level 62，新运行目录会保留独立的答案、计时和设置。

```sh
python3 solution/run_batch.py --start 62 --end 62 --jobs 1 --window-workers 4 \
  --out ../target/ql150-reproduce-62
```

复测大图时，`--backend minisat --full-backend cadical` 分别选择窗口和整图后端。`--window 22 --window-workers 8 --jobs 1` 是 level 99 最终 release 的实测配置。打开 `QLCODER_FULL_PROFILE=1` 后，超时的日志仍会留下正在执行的阶段和 SAT 轮次。[实测表与复现命令](writeups/level-99.md)

原生 Rust 客户端读取已完成的离线结果，核对第二题正式页公布的关号、尺寸和地图链接，回放路线，并用最新 CSRF 表单向 `/train/crcheck2` 顺序 POST。取得明确成功回执后才更新通过台账。遇到本地超时关，后面已解出的路线保留到网站解锁。下面是从 level 4 起交的命令，续交时将关号替换为网站当前关。登录会话可由 `--cookie-file /dev/stdin` 经管道传入，也支持已有的 `QLCODER_COOKIE_JAR` 配置。[Rust 提交客户端](../044-759f-扫地机器人/solution/src/bin/ql044-submit.rs)

```sh
../target/release/ql044-submit ../target/ql150-batch ../target/ql150-batch/maps \
  solution/accepted.txt --task 150 --expect-level 4
```


已归档的逐关结果见 [batch-results.tsv](solution/batch-results.tsv)。如保留了本次原始运行目录，可在仓库根目录执行以下 Bash 命令重新生成同一份 TSV。运行目录按时间顺序传入，每次尝试保留独立行。`grid_transform` 记录地图变换，默认 `identity`。`full_backend` 记录整图后端，`backend` 记录窗口后端。`model_before_sat_ms` 记录整图开始到首次 SAT 的时间，`sat_iteration` 是最后进入的轮次。另有四项阶段计时分别累计已完成的首次 SAT、后续 SAT、提环与添加子句。端点粗筛、跨窗传播及第三组窗口的参数与计数见表末；早期尝试未记录的指标留空。`website_status` 表示该关的最终网站状态，`submission` 区分该次尝试收到的回执、历史通过及未提交。`local-answers.txt` 仅保存已回放而仍未获网站通过的路线。[报告与独立回放程序](../044-759f-扫地机器人/solution/report_runs.py)

<details>
<summary>本轮运行目录和重建命令</summary>

```bash
study=target/ql150-99
runs=(
  base-minisat-w28-j4 profile-minisat-w24-j4 profile-minisat-w28-j4
  profile-batsat-w24-j4 profile-batsat-w28-j4 dense-minisat-w28-j4
  order-minisat-w24-j4 join6-minisat-w24-j4 join0-minisat-w24-j4
  release-minisat-w32-j4 release-minisat-w28-j4 matching-minisat-w24-j4
  matching-minisat-w28-j4 release-minisat-w32-j6 dense-full-cadical-minisat-w28-j4
  dense-full-cadical-minisat-w32-j6 dense-full-cadical-minisat-w16-j6 dense-full-cadical-minisat-w20-j6
  dense-full-cadical-minisat-w24-j6 final-minisat-cadical-w20-j6 review-minisat-cadical-w24-j6
  subtour-minisat-cadical-w20-j6 csr-minisat-cadical-w20-j6 scheduler-minisat-cadical-w20-j6
  review-minisat-cadical-w28-j6 review-csr-minisat-cadical-w24-j8 review-minisat-cadical-w22-j8
  final-csr-minisat-cadical-w20-j6 final-csr-minisat-cadical-w22-j8 delivered-minisat-cadical-w22-j8
  delivered-minisat-cadical-w26-j8 review-minisat-cadical-w24-j8 review-minisat-cadical-w28-j8
  full-cadical-window-cadical-w22-j8 full-cadical-window-batsat-w22-j8 flipx-minisat-cadical-w22-j8
  r90-minisat-cadical-w24-j8 shipped-minisat-cadical-w22-j8 shipped-r90-minisat-cadical-w24-j8
)
for i in "${!runs[@]}"; do runs[$i]="$study/${runs[$i]}"; done
followups=(
  paired-s22-j4-identity baseline-s22-j8-identity
  coarse28-s16-j8-identity oversub-s22-j12-identity
  oversub-s22-j16-identity slim-s22-j8-identity
  face28-s20-j8-identity localchain-s22-j8-identity
  globalchain28-t1-s20-j8-identity prop28-s18-j8-identity
  globalchain28-t0-s20-j8-identity buffer28-s20-j8-identity
  chainwide-s26-j8-identity chainwide-s28-j8-identity
  faceprop-s22-j8-identity feedback-s22-j8-identity
  feedback-s26-j8-identity corridorcoarse-s22-j8-identity
  corridorcoarse-s26-j8-identity release-s22-j8-identity
  release-s26-j8-identity release-pair-s22-j4-identity
  release-pair-s26-j4-identity
)
for run in "${followups[@]}"; do runs+=("target/ql150-next/runs/$run"); done
last_runs=(
  feedback26 order4-w26 flipx28 conflict26
  project24x26 project26x28 coarse32w22 wide30
  adj-order4-w26 project22x26 f28-transpose release-project24x26
)
for run in "${last_runs[@]}"; do runs+=("target/ql150-finish/runs/$run"); done
python3 '044-759f-扫地机器人/solution/report_runs.py' --task 150 \
  target/ql150-batch target/ql150-review-parallel-minisat-w16-j4 \
  target/ql150-review-parallel-minisat-w24-j4 target/ql150-release-w24-j4 \
  "${runs[@]}" --maps target/ql150-batch/maps --output '150-76dd-扫地机器人-2/solution/batch-results.tsv' \
  --local-answers '150-76dd-扫地机器人-2/solution/local-answers.txt'
```

</details>
