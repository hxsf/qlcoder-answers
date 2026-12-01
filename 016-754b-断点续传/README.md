---
id: 16
hexid: 754b
title: 断点续传
source: https://qlcoder.app/task/754b
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 6
points: 40
scoring: 题页显示积分
author:
  name: 蔡超凡
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 迅雷科技 基础研发主管
  location: 广东省|深圳
  note: 你们还记得当年的网际快车和网络蚂蚁么...?
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 断点续传

## 题面

用户使用迅雷的客户端软件下载文件时，可能会在下载过程中遇到网络故障，或者其他原因不能继续下载文件。但之后你重新打开迅雷客户端软件，可以从已经下载的部分开始继续下载未完成的部分，而没有必要从头开始下载。这就是所谓的断点续传。

如图，可以直接从35%之后继续下载。\
![断点续传](question/144050908972994.png)

这里有一个大小为100G的[文件](https://qlcoder.app/download/hugefile)，答案在该文件的第12345678901Byte至12345678999Byte，千万不要从头开始下载哦。

### 资源存档说明

- hugefile · 题目文件按范围读取，仓库保存了题目指定区间的响应

## 题解与验证

从题面指定的大文件中读取字节区间 12345678901–12345678999。HTTP Range 请求允许客户端只取所需片段。

在本目录运行 `sh do.sh`。现站对该范围请求返回“这题的答案是 content-range”。`question/hugefile.range` 保存了实际响应正文，`question/144050908972994.png` 是题面示意图。答案 **content-range** 已通过网站判题。
