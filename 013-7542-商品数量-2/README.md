---
id: 13
hexid: '7542'
title: 商品数量-2
source: https://qlcoder.app/task/7542
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 12
points: 37.04
scoring: 题页显示积分
author:
  name: 妙风
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 天猫 技术专家
  location: 浙江省|杭州
  note: 当数据量大到一定程度之后,遇到的问题就完完全全的不一样了
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 商品数量-2

## 题面

- 本题与‘商品数量-1’题型一致，仅改变文本文件。
- 请下载本题[文本文件](question/144043063958496.txt)，计算所有买家查询结果的总和。

## 题解与验证

沿用「商品数量-1」的库存和价格闭区间定义，输入扩大为 100000 条记录，含 33498 次查询。附件位于 `question/144043063958496.txt`。

在本目录运行 `python3 2.py`。脚本用树状数组维护各价格的库存，查询时用两个前缀和相减。另一份实现 `python3 main.py` 维护有序价格列表，用二分查找确定闭区间，逐个累加库存。两者都输出 **3334590479**。已通过网站判题。
