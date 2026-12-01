---
id: 60
hexid: 75cf
title: 圆周率压缩法
source: https://qlcoder.app/task/75cf
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 51
points: 76.92
scoring: 题页显示积分
author:
  name: julytail
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蘑菇街 打杂
  location: null
  note: 准备写个圆周率压缩法的压缩器,压缩出来的文件就叫xxx.π
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 圆周率压缩法

## 题面

上次在群里(欢迎各位加群: 480394714)听各路大神讨论压缩算法，其中有个叫“圆周率压缩法”的算法

- 不禁脑洞大开: [π](https://en.wikipedia.org/wiki/Pi) 是一个无限不循环小数，理论上能表达出万物所有的信息。
- 也就是说可以将数字串压缩为π小数点后第x位，再加上一个数字串长度即可表达该数字串。
- 例：
  - [π](https://en.wikipedia.org/wiki/Pi) = 3.1415926535898................
  - 15926这段数字出现π小数点后第3位，将15926这段数字压缩为3,5两个数字即可
  - 26535897这段出现π小数点后第6位，将26535897这段数字压缩为6,8两个数字即可
- 问题：自然常数[e](https://en.wikipedia.org/wiki/E_(mathematical_constant))的前10位数字串 "2718281828" 用圆周率压缩法的表示方式。格式: "a,b"...如果有多种压缩方式，请选择压缩率最高的一种。(意味着压缩后的字符串长度最短)
