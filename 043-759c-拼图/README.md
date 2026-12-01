---
id: 43
hexid: 759c
title: 拼图
source: https://qlcoder.app/task/759c
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 19
points: 83.33
scoring: 题页显示积分
author:
  name: bsguedes
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: Porto Alegre postal service Computer Engineer
  location: null
  note: 'you shall not pass !!! PS: bsguedes说他不需要键盘，这个出题送的键盘就给第一个做出的coder啦。'
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 拼图

## 题面

拼图游戏是广受欢迎的一种智力游戏，它的变化多端，难度不一，让人百玩不厌。

个性化的拼图，拼凑的不仅仅是一张照片，而是一个故事，一段回忆，一缕温情。每一片的单片都有它自己的位置，就像每段回忆都有它的故事，你要将它放在专属的地方，放对了就慢慢丰富起来，放错了就无法完整。

你可以把你记忆中最深的片段，可以是你挚爱的照片，可以是你最难忘的一瞬留念，做成拼图，在思念的季节里一一拼起，把片片散落的记忆重新组合，用指尖温习甜蜜，把心湖里最美丽的涟漪荡漾开来。如下图：

![题图](question/144566441752215.png)

---

在图像图形领域，**图像相似度检测**是一个比较难的技能点。
其中的应用领域有:

- 两个人相貌的相似度比较。夫妻相比较，现在相亲节目非常流行。
- 同款以及相似款商品的搜索。（喜欢黑白格子衣服的mm可以搜到类似的黑白格子的其他款式的衣服）。

下面是一个非常碎片化的[拼图文件](question/pieces.zip)，共4800片。请利用图形图像相关知识把他复原。

本题答案，将在拼图正确拼装后，显示在拼图上。

“出题人说”里提到的键盘是原站当年的活动，早已结束。

## 题解与验证

把 `question/pieces.zip` 内的 4800 块 PNG 拼接成照片，读出照片中显示的文字。`question/144566441752215.png` 是题面示意图。

每块图片有 28 × 28 个像素，中心网格步长为 20。可先用各侧五处凸凹的形状排除不匹配的相邻块，再按边界接触像素的颜色差排序，优先合并在两个方向上都显著优于其他候选的拼接关系。

在本题目录用 Python 3.13 建立独立环境，安装已验证的 NumPy 和 Pillow 版本后运行。

```sh
python3.13 -m venv .venv
.venv/bin/python -m pip --no-cache-dir install -r requirements.txt
.venv/bin/python solve.py /tmp/qlcoder-043.png
```

脚本将 4800 块全部排入 80 × 60 的网格，并把拼好的图片保存到指定路径。

复原的路牌从上到下为 `PIAZZA`、`DEL`、`POPOLO`，右上另有小字 `R.IV`。保留主要文字的大小写并用空格连接，**PIAZZA DEL POPOLO** 已通过网站判题。小写形式未通过。
