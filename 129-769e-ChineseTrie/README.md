---
id: 129
hexid: 769e
title: ChineseTrie
source: https://qlcoder.app/task/769e
archived_on: '2026-12-01'
sources:
- https://qlcoder.app/task/76da
- https://github.com/StdioA/qlcoder/blob/master/ChineseTrie/Main.java
- https://github.com/StdioA/qlcoder/blob/master/ChineseTrie/exe.py
- https://github.com/hxsf/qlcoder-answers/tree/8f1fd88ee3c8b7b823fc17d272d1359a0e24e566/129_ChineseTrie
availability: 历史题面
solution_status: 未解决
prerequisites: null
points: null
scoring: null
author:
  name: null
  avatar: null
  avatar_url: null
  role: null
  location: null
  note: null
statement_source: 原始题面缺失
---

# ChineseTrie

## 题面

旧站题面正文尚未找回。下节引文是站方在悬赏榜中留下的记录。[千里码悬赏榜](../149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md)

## 历史资料

> 题面给了一段 Java：用 new Random(10) 生成 5000 万个汉字串

用规定的 Java 伪随机序列生成五千万个词，求把所有词插入同一棵前缀树后节点的总数，根节点也计一个。生成器以 10 为 java.util.Random 的种子；每个词先取 nextInt(4)+2 作为长度，再对每个位置取 0x4e00+nextInt(0x9fa5-0x4e00) 对应的字符。输入由生成器产生，输出一个整数。

## 题解与验证

根据仓库旧题解，使用 Java 的 `Random(10)` 生成五千万个长度为 2 至 5 的汉字串，求所有字符串构成的前缀树节点数，含根节点。新站原题链接尚未恢复。

按首字分桶后，每个词最多只剩四个字。每个字用 15 位编码，零值留作串尾，因此对桶内的 `long` 排序就等价于按后缀字典序排序。相邻词的公共前缀已经出现过，只累计其余字符对应的新节点。

在题目目录执行 `java -Xmx650m src/Main.java`（JDK 11+）。全量实测输出 `122254118`。用 `java src/Main.java 20000` 做小规模复核，新旧算法对前两万个词都得到 `63023`。
