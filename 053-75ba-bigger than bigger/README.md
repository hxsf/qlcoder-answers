---
id: 53
hexid: 75ba
title: bigger than bigger
source: https://qlcoder.app/task/75ba
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 51
points: 58.82
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: wiki上的Burrows–Wheeler transform只是说明了原理，从原理到实战还是要经过很漫长的优化的哦...
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# bigger than bigger

## 题面

在[smaller than smaller](../051-75b4-smaller%20than%20smaller/README.md)里我们已经介绍了游程编码和[Burrows–Wheeler transform](https://en.wikipedia.org/wiki/Burrows–Wheeler_transform)转换。这里有[一个文件](question/144957540328740.txt)，该文件的文本内容摘自一本小说，文件经过 [Burrows–Wheeler transform](https://en.wikipedia.org/wiki/Burrows–Wheeler_transform)转换后进行了游程编码。整个编码方式和[smaller than smaller]类似。

这题的答案是该小说的作者名。

由于小说中可能出现数字，为了简化游程编码，文件中统计位的字符范围在[1-9],举例:

- "aaaaa"(连续5个a)会被游程编码为"a5"
- "bbbbbbbbbbbb"(连续12个b)会被游程编码为"b9b3"
- "1111111111111"(连续13个1)会被游程编码为"1914"

因此整个文件的奇数位字符代表出现的具体字符，偶数位字符代表前面1个字符出现的次数。
