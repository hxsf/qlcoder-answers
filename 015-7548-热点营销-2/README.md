---
id: 15
hexid: '7548'
title: 热点营销-2
source: https://qlcoder.app/task/7548
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 14
points: 41.67
scoring: 题页显示积分
author:
  name: 李凌
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 腾讯 社交网络事业群招聘经理
  location: 广东省|深圳
  note: 腾讯的关系链路是上亿级别的,大家可以通过这题感受下。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 热点营销-2

## 题面

- 本题与‘热点营销-1’题型一致，仅改变微信用户数量（100000）和[关系列表](question/144341511030664.txt)。
- 请问，若需要使一个广告让这100000个微信用户都看到，请问初始至少将这条广告传播个几个人？

## 题解与验证

每个好友连通分量都需要一个种子用户。遍历附件时，用并查集合并每条好友边的两个端点，只有原本分属两个集合时才把总数减一。初始集合数取题面给出的 100,000，这样关系表中未出现的用户也各自占一个集合。

在本题目录运行 `python3 solve.py`，结果为 **16161**。另用广度优先搜索核对了全部用户，得到相同的 16,161 个分量，其中 13,488 个是没有好友的用户。提交时只填数字 `16161`。

2026-12-01，新站判题通过。
