---
id: 142
hexid: 76c5
title: 数组压缩
source: https://qlcoder.app/task/76c5
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites: null
points: null
scoring: 最优化问题
ranking_metric: 压缩比越低越好
acceptance: 可无损解码，压缩比小于 0.8；新站按题面给定分布重新生成五个数组。
leaderboard: 压缩比排行榜
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 目前360的工程师已经实现了压缩比在0.5左右的方案，希望能在qlcoder上看到更优秀的代码！
statement_source: 现站题面
tree_position: 官方存档未收录位置
---

# 数组压缩

## 题面

数组是一种最最通用的数据结构，在非常多的时候我们需要用到数组来存储数据。\
对于一个大型的分布式系统来说，经常会在各个服务器之间传输大数组。

对此，apache thrift专门针对数组定制了压缩和解压方案。

对于文本和二进制文件，我们之前提到过了多种压缩方式，包括之前已经介绍的bwt。

360内部强依赖于apache thrift。而在360的业务中，每天在服务器之间传输的int数组(4字节)的元素，大部分（80%以上）都是小整数。（比如343210，31232，12，66）。\
对于目前网卡流量的状态，360的工程师觉得还是有优化空间的。

请实现2个函数`write_to_buffer`和`read_from_buffer`.\
`write_to_buffer`将一个整形数组转化为`bytearray`，这个`bytearray`通过thrift在各个服务器之间传输。因此`bytearray`长度越小，网卡流量就越小。

`read_from_buffer`将`bytearray`还原成数组本身。相当于该数组的反序列化函数。

本题用的测试数据由`360支付金融事业部`提供的真实的线上数据，提供其中1个[测试数组](question/task_142_test1.txt)供各位下载来查看数据分布。

本题重点的考核指标是压缩率。\
如果一个长度为100的int数组，被压缩成了长度为200的bytearray，我们认为压缩比是0.5。\
压缩比小于0.8的方案通过该题。\
为了让大家更方便的理解，答案框内会实现一个压缩比为1.0的方案。

提交后排队评测，一般十几秒出结果。评测用 Python 3（原站是 Python 2.7），答案框里的初始代码已经照 Python 3 改过。每次评测按题面那份测试数组的分布重新生成五个数组；write_to_buffer 和 read_from_buffer 分开在两个进程里运行。这道题按最优化问题计分：取每人最好的一次，压缩比最低的第一名 500 分，往后每名减半，并列的平分。想在本机跑：下载 [check142.py](question/check142.py)，和 `solution.py`、题面里的测试数组放在一起，运行 `python3 check142.py task_142_test1.txt`。

## 作答框初始示例

题页作答框的 Python 3 初始示例，每个整数占 4 字节，压缩比为 1。 [本地文件](question/starter.py) · [来源](https://qlcoder.app/task/76c5)
