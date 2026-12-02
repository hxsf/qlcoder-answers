---
id: 56
hexid: 75c3
title: smallest
source: https://qlcoder.app/task/75c3
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 51
points: 55.56
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 10年前照着wiki上的代码写了一段，跑到今天终于把『战争与和平』转换好了。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# smallest

## 题面

上面一题只是一个bwt的教学题，这题是相对应的实战篇。

这里有一个文本文件:[战争与和平](question/144982851178300.txt)

这题的答案是这段文本经过bwt转换后的md5值。

如上题举例:

- 原文 : ^bananabananabanana|
- bwt转换后 : |nnnnbbbnn^aaaaaaaaa
- md5之后 : bc900e3422bdab3deeb75838e5d09c03 (英文字符统一小写)

## 题解与验证

使用仓库附件算得的 MD5 摘要已通过新站判定。[Rust 实现](src/main.rs) · [循环移位的倍增排序与复现命令](writeups/prefix-doubling.md)
