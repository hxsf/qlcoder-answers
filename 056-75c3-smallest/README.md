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

对附件的原始字节做 Burrows–Wheeler 变换，然后提交结果的 MD5 小写十六进制摘要。[原始附件](question/144982851178300.txt) · [新站题面](https://qlcoder.app/task/75c3)

## 题解

附件有 3,243,651 字节，已经包含首尾标记 `^` 和 `|`。直接列出所有循环移位需要存储超过十万亿个字节。Rust 实现只保存每个移位的起点和排序名次，每轮将比较的前缀长度翻倍，用计数排序更新名次。最后按排序后的起点输出各自的前一个字节，时间复杂度为 O(n log n)，空间复杂度为 O(n)。

从仓库根目录或本题目录执行以下命令。程序将变换结果原样写到标准输出，摘要工具读取这些字节。

```sh
cargo run --offline --quiet --release -p ql056 | openssl dgst -md5
```

使用仓库附件得到 `45a60b91b9faaebced29580e7e17a31c`，新站已判定正确。也可在命令中的 `ql056` 后加 `-- 输入文件路径`，复核其他样本。
