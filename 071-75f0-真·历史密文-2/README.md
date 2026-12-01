---
id: 71
hexid: 75f0
title: 真·历史密文-2
source: https://qlcoder.app/task/75f0
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 70
points: 76.92
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 这题的后面有一道bonus是mac的题目...
statement_source: 现站题面
---

# 真·历史密文-2

## 题面

Quake-III Arena (雷神之锤3)里怎么可能用那么弱智的加密方式,上一题是…教学题，
Quake-III用的真正的加密方式和上一题的唯一区别在于，key是1个16位的byte数组。
整个加密的方式和上题保持一致。

**唯一的区别: key数组的长度从4变成了16,因此代码中的`temp&3`改成`temp&15`,其余保持不变。**

下面这段是用该算法加密后的密文，key什么的我肯定不会告诉你的。这题的答案就在明文里。
密文的长度为216。

```
c49adf6e64df5a31a4752e87da5c3e268378e7a4c8c6e7bbfb99a25e5e3ee4b83a2e8cf1c39f5cc484bf4e87b1c66cd764e4f1666356f7cef9c568d8527995278f8256061597c631942d99abfb9f72819846f09fa62c862764d7f9b983fd8a5047d81dcea89427b0a4fc4257
```
