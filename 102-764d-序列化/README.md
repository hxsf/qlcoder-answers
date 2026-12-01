---
id: 102
hexid: 764d
title: 序列化
source: https://qlcoder.app/task/764d
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 78
points: 45.45
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: avro有着更为优秀的性能表现，但其稳定性有待观察。。
statement_source: 现站题面
---

# 序列化

## 题面

在实际工作中，我们经常会用到序列化和反序列化。
关于这方面推荐一个我认为[讲得比较细致的博客](http://kb.cnblogs.com/page/515982/)。

对于一个大型网站来说，往往会有上千台服务器。数据结构和对象会在这些服务器之间传递。

考虑一个典型的RPC调用。

A服务器中的应用传递对象给B服务器，B服务器根据A传递的对象参数给出特定的返回值。

因此，在A服务器应用中，会把对象序列化成二进制的流，再通过socket或者http等形式传输到B服务器，B服务器的应用收到二进制流之后，通过反序列化，转换成对象。

上题中的xml和json便是2种比较通用的序列化反序列化方式。

很多语言提供了自己的序列化和反序列化方式。然后实际开发中，由于A服务器中的应用和B服务器中的应用未必是同一种语言(可能一个是php，一个是java)，因此往往需要更通用化的序列化和反序列化方案。

对于一些高性能的场景，往往一次传递的对象数组就非常的巨大。
因此对于序列化和反序列化来说，最重要的2个benchmark的指标是：

1. cpu开销，把对象转成2进制流，并反转成对象的cpu消耗，复杂的序列化协议会导致较长的解析时间，这可能会使得序列化和反序列化阶段成为整个系统的瓶颈。
2. 序列化后用于传输的2进制流的大小。对于海量分布式存储来说数据量往往以TB计算，因此空间开销过大意味着高昂的硬件成本。

目前业界公认的，最为优秀的序列化反序列化方案有：google开源的[protocol buffer](https://developers.google.com/protocol-buffers/)和[apache thrift](http://thrift.apache.org)和[apache avro](http://avro.apache.org/)。

详细参数请查阅:[benchmark](https://code.google.com/p/thrift-protobuf-compare/wiki/Benchmarking)。

---

在这里，我推荐大家使用protocol buffer。

下面有2个文件：

- protobuf的[消息定义](question/145691932573615.proto)
- 根据该消息定义生成的[序列化后二进制文件](question/145691935645609.data)。

当你用protobuf反序列化之后，你会得到一个Task对象，该对象内有一个answer数组。
每一个Answer对象有一个名为data的int型的成员变量。
本题的答案为answer数组中data域的和。
