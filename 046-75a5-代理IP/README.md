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
statement_source: 现站题面
---

# 代理IP

## 题面

在工作中很多时候我们会需要用到代理ip……

1. 突破自身IP访问限制，访问国外站点，教育网、过去的169网等。
2. 网络用户可以通过代理访问国外网站。
3. 访问一些单位或团体内部资源，如某大学FTP（前提是该代理地址在该资源 的允许访问范围之内），使用教育网内地址段免费代理服务器，就可以用于对教育网开放的各类FTP下载上传，以及各类资料查询共享等服务。
4. 突破中国电信的IP封锁：中国电信用户有很多网站是被限制访问的，这种限制是人为的，不同Serve对地址的封锁是不同的。所以不能访问时可以换一个国外的代理服务器试试。
5. 提高访问速度：通常代理服务器都设置一个较大的硬盘缓冲区，当有外界的信息通过时，同时也将其保存到缓冲区中，当其他用户再访问相同的信息时， 则直接由缓冲区中取出信息，传给用户，以提高访问速度。
6. 隐藏真实IP：上网者也可以通过这种方法隐藏自己的IP，免受攻击。
7. 爬竞争对手数据等无节操的爬虫。
8. 马甲&水军……

等等…

这里有一个只能访问千里码的代理IP：168.144.250.19，端口：8080

请使用**该代理IP**访问[指定网页](https://qlcoder.app/train/proxy)，即可获取本题答案。

## 题解与验证

题面提供了只用于千里码的 HTTP 代理和练习页。让这一条请求经题目指定的代理访问 HTTPS 练习页即可，无需登录：

```sh
curl -fsS --max-time 15 --proxy http://168.144.250.19:8080 https://qlcoder.app/train/proxy
```

2026-12-01 实测练习页返回 `恭喜你,本题的答案是 [Squid]`。提交 `Squid`，新站判题通过。
