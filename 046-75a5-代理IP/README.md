---
id: 46
hexid: 75a5
title: 代理IP
source: https://qlcoder.app/task/75a5
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 6
points: 90.91
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 很多时候爬虫都是需要配合代理ip的哦，否则妥妥的被封。。。
  avatar_type: 站点默认头像
statement_source: 题意转述
---

# 代理IP

## 题面

HTTP 代理可以转发请求，也可充当缓存，让使用者和站点之间多出一个网络节点。原题在专用代理与指定练习页上演示这一关系，答案是页面返回的文本。

## 题解与验证

题面提供了只用于千里码的 HTTP 代理和练习页。让这一条请求经题目指定的代理访问 HTTPS 练习页即可，无需登录：

```sh
curl -fsS --max-time 15 --proxy http://168.144.250.19:8080 https://qlcoder.app/train/proxy
```

2026-12-01 实测练习页返回 `恭喜你,本题的答案是 [Squid]`。提交 `Squid`，新站判题通过。
