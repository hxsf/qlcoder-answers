---
id: 127
hexid: '7698'
title: RPC
source: https://qlcoder.app/task/7698
archived_on: '2026-12-01'
sources:
- https://qlcoder.app/task/76da
- https://github.com/L1nwatch/qlcoder/blob/master/RPC/task7698.thrift
- https://github.com/L1nwatch/qlcoder/blob/master/README.md
- https://github.com/hxsf/qlcoder-answers/tree/8f1fd88ee3c8b7b823fc17d272d1359a0e24e566/RPC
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

# RPC

## 题面

旧站题面正文尚未找回。下节引文是站方在悬赏榜中留下的记录。[千里码悬赏榜](../149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md)

## 历史资料

> 判题和接口定义文件（task7698.thrift）都还在，只缺题面

根据题目给定的 Apache Thrift 契约向服务请求一个字符串答案。请求结构 Auth 含 username（字符串）和 type（枚举）；查询答案使用 GET_ANSWER，接口方法 getTaskInfo 接收 Auth 并返回字符串。旧题服务的实际返回和评分格式未恢复。

## 题解与验证

旧站第 127 题使用 Thrift，通过定义中的 `getTaskInfo` 获取结果。同期的接口文件名包含 `7698`。[历史接口定义](https://github.com/L1nwatch/qlcoder/blob/master/RPC/task7698.thrift)

`index.js` 留有接口和客户端草稿。调用处缺少接口要求的 `Auth` 参数，也没有留存服务端响应。已用 `node --check index.js` 检查语法，未访问旧主机。

新站另有同名的第 104 题，使用 Protocol Buffers 的 `getTask`，页面注明原服务已停止，接口定义文件及答案缺失。[新站第 104 题](https://qlcoder.app/task/7653)
