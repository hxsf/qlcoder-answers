---
id: 5
hexid: 752a
title: 访客统计
source: https://qlcoder.app/task/752a
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 3
points: 27.03
scoring: 题页显示积分
author:
  name: 玉龙
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蚂蚁金服 支付宝微贷事业部高级开发工程师
  location: 浙江省|杭州
  note: 互联网公司最最最关心的数据:uv,没有之一
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 访客统计

## 题面

每一个网站都会根据访客日志统计访客数据，比如UV（Unique Visitor，即访问用户）。

UV能够回答一个关键的市场营销问题：“到底有多少人（潜在客户）看到了你发布的信息（即网站）”。

这道题的任务是根据给出的某购物网站访问日志，统计当天该网站UV。

[日志文件](question/uv.txt)的每一行代表一次访问行为，每行分别包含三项，以空格分隔，格式为：

```
用户访问的时间 用户的id 用户的行为
```

请问8月24号当天，该网站有多少个用户（相同用户id算一个用户）访问？

## 题解与验证

按日志中的访问日期筛选 2015 年 8 月 24 日，再按用户 ID 去重。同一用户当天做过多种操作也只算一次。

在本目录运行 `node uv.js`。脚本读取 `question/uv.txt`，输出 **57856**。另用 `awk '$1 ~ /^2015-08-24_/ {print $2}' question/uv.txt | sort -u | wc -l` 得到相同计数。已通过网站判题。
