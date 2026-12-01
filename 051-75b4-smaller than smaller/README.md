---
id: 51
hexid: 75b4
title: smaller than smaller
source: https://qlcoder.app/task/75b4
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 40
points: 47.62
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: babababa~~banana..洗脑循环100遍
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# smaller than smaller

## 题面

压缩算法在IT领域运用面非常之广。

- 文件压缩（zip，rar，tar)
- 图片压缩（jpg，png）
- 音频（mp3）
- 动画的帧内压缩和帧间压缩

最最最简单的字符串压缩方式就是[游程编码](http://www.cnblogs.com/xudong-bupt/p/3761417.html)

举例:

- 压缩前的字符串是: dfffffeeeeettttrrrrttttt （长度:24）
- 压缩后是: d1f5e5t4r4t5 (长度:12)为了方便大家理解避免歧义,本题中如果连续出现30个a,会被压缩成a9a9a9a3

将连续出现的字符统计出来表示成字符+数字的形式。

压缩了50%。

但是实际情况，往往有很多字符串，没有连续几个字符在一起的情况。比如banana。

- 压缩前: bananabananabanana(长度:18)
- 压缩后: b1a1n1a1n1a1b1a1n1a1n1a1b1a1n1a1n1a1(长度:36)

非常的sad..反而越压越长了…

肿么办,[Burrows–Wheeler transform](https://en.wikipedia.org/wiki/Burrows%E2%80%93Wheeler_transform)是一个优秀的重排序方案。**请仔细看wiki中的例子以及"^|"的意义。**

经过bwt之后

^bananabananabanana| 就变成了 |nnnnbbbnn^aaaaaaaaa
(其中^代表原字符串头，|代表原字符串尾)

|nnnnbbbnn^aaaaaaaaa 就可以按照游程编码压缩成为 |1n4b3n2^1a9（长度:12）

当然，我们也可以根据相应的|1n4b3n2^1a9 还原得到原来的字符串。

接下来有一段歌词，摘自[小黄人banana之歌](https://www.youtube.com/watch?v=sFukyIIM1XI):BABABABANANABABABABABANANABABABABABANANABANANANAAHH

这题的答案是 这段歌词 bwt算法外加游程编码后的压缩结果。

## 题解与验证

将给定歌词做 Burrows–Wheeler 变换（BWT），再对结果做游程编码。输入的大小写会影响排序。题面给出的歌词保存在 [question/lyrics.txt](question/lyrics.txt)。[新站题面](https://qlcoder.app/task/75b4)

## 题解

保留原 JavaScript 的循环移位做法。在歌词前后加上 `^` 和 `|`，对所有循环移位按字典序排序，拼出各行的最后一个字符。接着按连续相同字符分组，每段最多编码 9 个字符。例如连续 18 个 A 编为 `A9A9`。

在本题目录运行 `node main.js`，输出 `N3B9B2N1A1N5B4A2^1A9A4H1A9|1H1`。新站已判定正确。
