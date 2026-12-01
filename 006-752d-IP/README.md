---
id: 6
hexid: 752d
title: IP
source: https://qlcoder.app/task/752d
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 3
points: 30.3
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: Bill Gates在写windows的时候说640K内存对于任何人来说都足够了,Jon Postel在定义ipv4的时候说ip地址的数量够全世界用几百年了...
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# IP

## 题面

本题答案为本网站的[IP地址](https://zh.wikipedia.org/wiki/IP%E5%9C%B0%E5%9D%80)。

## 题解与验证

用公共 DNS 查询新站域名的 IPv4 A 记录。在本题目录执行：

```sh
curl -fsS 'https://dns.google/resolve?name=qlcoder.app&type=A' | python3 -c "import json, sys; print(*(r['data'] for r in json.load(sys.stdin)['Answer'] if r['type'] == 1), sep=chr(10))"
```

2026-12-01，Google Public DNS 和 Cloudflare 的公共解析都返回了 `104.21.56.119`、`172.67.150.212`。DNS 记录可能随时间改变。

新站接受了本次提交的 `104.21.56.119`。
