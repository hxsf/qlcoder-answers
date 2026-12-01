---
id: 113
hexid: 766e
title: File in File
source: https://qlcoder.app/task/766e
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 40
points: 52.63
scoring: 题页显示积分
author_note_links:
- http://tfs.taobao.org
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: TaobaoFileSystem是比较经典的blob存储系统，如果大家有兴趣可以访问 http://tfs.taobao.org 。
statement_source: 现站题面
---

# File in File

## 题面

### File in File

互联网应用经常需要存储用户上传的图片，比如facebook相册。

facebook目前存储了2600亿张照片，总大小为20PB，每张照片约为80KB。用户每周新增照片数量为10亿。（总大小60TB），平均每秒新增3500张照片（3500次写请求），读操作峰值可以达到每秒百万次。

考虑到一台标配的服务器的硬盘是10TB，理论上可以存 10TB/80KB=1.3亿张左右的照片。

然而linux服务器的文件索引的设计最多只支持500w左右的文件数，如果超过500w，性能会大幅下降。

在普通的linux文件系统中，读取一个文件包括三次磁盘io:首先读取目录元数据到内存，其次把文件中的inode节点装载到内存，最后读取实际的文件内容。由于小文件个数太多，无法将所有的目录以及文件的inode信息缓存到内存，因此磁盘IO次数很难达到每个图片读取只需要一次磁盘IO的理想状态。

因此，facebook的图片存储系统haystack设计采用的思路是: 多个逻辑图片文件共享一个物理文件。

1个物理文件的大小=32MB。因此linux服务器中的文件个数在 10TB/32MB=1024\*1024/32=327680..远远小于linux服务器的文件索引的阈值。

照片文件在物理文件中的存放为依次的顺序存放。每个照片文件的存放规格如下:

1. 1字节的标记位。0代表接下来的照片仍然可用，1代表接下来的照片已经被删除，2代表该物理文件接下来已经没有图片了。
2. 4字节的size。标记照片的大小x。
3. x字节，照片文件本身。

这里有一块遵循该规格的[物理文件](question/rf.data),里面存放着诺干张图片，正确的拿到图片即可看到本题的答案。

## 题解与验证

[rf.data](question/rf.data) 把多个小文件顺序装进同一容器。每条记录先读 1 字节标志，正常或删除的记录再读 4 字节大端长度和对应负载。标志 0 的记录可导出，1 跳过，读到标志 2 就停止。

```sh
node main.js /tmp/qlcoder-113-images
```

从本题附件可导出 480 个有效文件（其中也含非图片文件）。输出目录里的 `1025_0` 是一张 300×300 PNG，对应第 26 条记录。图上写明答案为 `Blob`，新站已判定正确。
