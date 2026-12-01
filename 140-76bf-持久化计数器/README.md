---
id: 140
hexid: 76bf
title: 持久化计数器
source: https://qlcoder.app/task/76bf
archived_on: '2026-12-01'
sources:
- https://qlcoder.app/task/76da
- https://qlcoder.app/archive/q/77f7
- https://github.com/hxsf/qlcoder-answers/tree/8f1fd88ee3c8b7b823fc17d272d1359a0e24e566/140_%E6%8C%81%E4%B9%85%E5%8C%96%E8%AE%A1%E6%95%B0%E5%99%A8
availability: 历史题面
solution_status: 未解决
prerequisites: null
points: null
scoring: 排行榜（据现站悬赏榜）
ranking_metric: byte（悬赏榜未说明排序方向）
author:
  name: null
  avatar: null
  avatar_url: null
  role: null
  location: null
  note: null
statement_source: 原始题面缺失
---

# 持久化计数器

## 题面

旧站题面正文尚未找回。下节引文是站方在悬赏榜中留下的记录。[千里码悬赏榜](../149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md)

## 历史资料

> 答案框里预填的代码还在（get、put、init 三个函数，用题目给的 read_file、write_file 读写文件），榜单按 byte 排

根据旧作答草稿，需要让 URL 等字符串键的访问次数跨进程保存。put(key) 为指定键加一；get(key) 查询当前计数，初见的键应返回零；init() 从文件恢复已保存的状态。输入是这些键的更新和查询，输出是查询所得的次数。旧草稿提到按字节读写文件；原站提供的存储容量、访问次数限制及提交接口的精确签名未能确认。

## 题解与验证

旧站记录的目标是按键累计次数，让计数在进程重启后仍可读取。新站保留了本题的讨论索引，未恢复原始题面与评测接口。[官方讨论存档](https://qlcoder.app/archive/q/77f7)

原脚本 `main.py` 先把 URL 字符映射成小整数。执行 `python3 main.py` 可看到编码序列及解码所得的 `http://baidu.com`。历史草稿中的磁盘读写和计数函数尚未实现，当前结果只验证了字符编码。
