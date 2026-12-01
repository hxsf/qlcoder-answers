---
id: 104
hexid: '7653'
title: RPC
source: https://qlcoder.app/task/7653
archived_on: '2026-12-01'
availability: 暂停提交
solution_status: 未解决
prerequisites: []
points: 1000
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: null
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# RPC

## 题面

RPC(Remote Procedure Call，远程过程调用)是建立在Socket之上的,出于一种类比的愿望,在一台机器上运行的主程序,可以调用另一台机器上准备好的子程序,就像LPC(本地过程调用).越底层，代码越复杂、灵活性越高、效率越高；越上层，抽象封装的越好、代码越简单、效率越差。Socket和RPC的区别再次说明了这点。在传统的编程概念中，过程是由程序员在本地编译完成，并只能局限在本地运行的一段代码，也即其主程序和过程之间的运行关系是本地调用关系。因此这种结构在网络日益发展的今天已无法适应实际需求。众所周知，传统过程调用模式无法充分利用网络上其他主机的资源（如CPU、Memory等），也无法提高代码在实体间的共享程度，使得主机资源大量浪费。

通过RPC我们可以充分利用非共享内存的多处理器环境（例如通过局域网连接得多台工作站）,这样可以简便地将你的应用分布在多台工作站上，应用程序就像运行在一个多处理器的计算机上一样。你可以方便的实现过程代码共享，提高系统资源的利用率，也可以将以大量数值处理的操作放在处理能力较强的系统上运行，从而减轻前端机的负担。

上题中介绍的protocol buffer和thrift，都是比较经典的rpc框架，利用protocol buffer，你可以非常快速的部署rpc的服务端，也可以非常方便的编写rpc的客户端。

这是一个protocol buffer的message和service的定义文件。

rpc服务端的服务器的地址为：121.201.8.217，端口号为8090。

该service暴露了一个function `getTask`，他的入参是`TaskRequest`，里面的email是你qlcoder上的email。该方法返回值是一个`TaskResponse`，`answer`字段为本题的答案。

<strong>本题暂不能提交。</strong>这道题要调用原站的一台 RPC 服务器（121.201.8.217:8090），原站的服务器早已停了；题面提到的接口定义文件和答案也都没有保存下来。
