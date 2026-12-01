---
id: 76
hexid: 75ff
title: 高阶函数
source: https://qlcoder.app/task/75ff
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 73
points: null
scoring: 最优化问题
ranking_metric: 正确程序的字节数越少越好
acceptance: 用 qllv1.0 输出程序本身，题面要求执行指令数小于 10,000。
scoring_note: 代码长度小于 170 且过题可获 qll-master 勋章；这是额外奖励条件。
leaderboard: 优秀代码排行榜
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 拥有qll-master勋章的用户享有以下特权:如果bat等公司招聘qll工程师,将有免笔试免面试免试用的优先录用权。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 高阶函数

## 题面

一般的函数，是用作处理数据的。
直白一点说，就是，函数的输入是数据，函数的输出也是数据。

高阶函数，是函数式编程中的基本功。

所谓高阶函数，是处理函数的函数。函数的输入是函数，函数的输出也是函数。

关于如何正确的在工作和项目中使用高阶函数，以及使用的好处和意义。目前竟然没有深得我心的文章，我之后再补。

---

//以下其实有2000字

#### 论高阶函数

…

…

…

---

高阶函数中，有一种最特别的高阶函数，它没有输入，输出的是该函数本身。这种函数就好像能自我复制一样，业界称之为[Quine](https://en.wikipedia.org/wiki/Quine_(computing))。

下图为Turritopsis nutricula,它在性成熟后会重新回到水螅型(Polyp)状态，并且可以无限重复这一过程，从而拥有了返老还童的能力。

![题图](question/145104410832161.jpg)

请用[qllv1.0](https://qlcoder.app/train/qllv1) 写一个qll版的quine，它的输出是代码本身。

这意味着如果你的代码作为字符串A,长度为100，程序输出的字符串B,长度也为100，AB两个字符串完全相等。

为了保护服务器端qll解释器避免死循环，本题只接受执行指令数小于10000的代码，大于10000的代码作为死循环强制kill。

通过此题并且代码长度小于170的用户，将得到 qll-master的勋章一枚。

## 离线语言参考

[QLL v1.0 指令表](question/qll-reference.html)收录了该版本的语言说明、指令含义与示例。需要在线运行代码时，可使用[官网练习页](https://qlcoder.app/train/qllv1)。
