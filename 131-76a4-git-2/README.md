---
id: 131
hexid: 76a4
title: git-2
source: https://qlcoder.app/task/76a4
archived_on: '2026-12-01'
sources:
- https://qlcoder.app/task/76da
- https://github.com/qlcoder-oreo/task76a4/tree/d09ead3cf5ef7cf7327dcbbf5ab373ec7b5989ff
- https://github.com/qlcoder-oreo/task76a4/tree/88dccd64d23d66300ad59a660bacb678904f5e66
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

# git-2

## 题面

旧站题面正文尚未找回。下节引文是站方在悬赏榜中留下的记录。[千里码悬赏榜](../149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md)

## 历史资料

> 题目用的仓库还在（一万次提交，配一个单元测试），不知道要交的答案是什么格式

本仓库旧目录名为 git-bisect。题目仓库的首尾版本、测试方法和本地定位结果见下节。旧站要求提交哪一次提交、使用何种标识格式，目前无法从原始题面确认。

## 题解与验证

题目提供了一个有 10,000 次提交的 Git 仓库。每个版本包含 `source.py` 和测试 `unit.py`。首个版本的测试通过，题目锁定的最后一个版本失败，可以用测试退出码驱动 `git bisect` 定位首次失败的提交。[原题仓库](https://github.com/qlcoder-oreo/task76a4)

在本题目录执行以下命令。初始化会从 GitHub 下载题目历史。二分结束后回到题目锁定的版本。

```sh
git submodule update --init -- question/76a4
cd question/76a4
git bisect start d09ead3c 88dccd64
PYTHONDONTWRITEBYTECODE=1 git bisect run python3 unit.py
git bisect reset
```

在原仓库的独立副本上实测，首次失败提交为 `ceae71a5ae10d3c23c8c6b522d77e57436572521`。新站未恢复完整题面，线上提交格式未知。
