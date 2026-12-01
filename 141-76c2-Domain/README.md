---
id: 141
hexid: 76c2
title: Domain
source: https://qlcoder.app/task/76c2
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 6
points: 45.45
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 百度seo中很重要的一条：不要用vps
statement_source: 现站题面
---

# Domain

## 题面

通过dns服务器，我们很容易根据网站的域名找到对应服务器的ip地址。

大部分中小企业网站都存放在由一台服务器划分出来的若干虚拟主机上，由多个网站共享一台服务器和IP地址，一些WEB服务器中有成百上千个域名共享一个IP地址的情况。

百度，360等搜索引擎的爬虫，在爬取到一个新的站点的时候，对一个网站的初始质量判断中，非常重要的一条就是：该网站域名是否有独立的ip。一个没有独立ip的网站往往意味着架设在稳定性不高的vps上。

因此我们需要根据ip来反查域名。

本题的答案是`1.1.1.1`这个ip对应的域名。

## 题解与验证

在题目目录运行 `dig +short -x 1.1.1.1 @1.1.1.1`。PTR 记录返回 `one.one.one.one.`，末尾的点表示 DNS 根。Google 公共 DNS 的 PTR 查询得到同一结果，提交域名 `one.one.one.one`。

2026-12-01，新站判题通过。
