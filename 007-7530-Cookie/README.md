---
id: 7
hexid: '7530'
title: Cookie
source: https://qlcoder.app/task/7530
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 4
points: 30.3
scoring: 题页显示积分
author:
  name: 朱丽霖
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 百度 人力资源-技术岗
  location: 北京市|朝阳
  note: cookie 之所以叫做cookie,因为它像饼干一样干脆利落^_^
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# Cookie

## 题面

在很多年前，电商还是个概念的时候，三线小城买技术书籍是一件很困难的事情。然而，聪明好学的王小明找到了电话购物这条途径。他通常会打电话询问要买的书籍是否有货、价格以及书籍对应的购物代码，然后汇款并在附言中注明地址和购物代码，就可以静静地等候技术书籍的到来啦。

后来有一次，王小明买了一本技术书籍附赠了十次的九折优惠，其实优惠就是一串8位长度神秘代码，汇款的时候附言中写明这串代码就可以享受九折优惠啦。

多年以后，王小明已经成为了Web开发老司机，在新人培训课上，又讲了一次这个电话购物的故事。

“所以，电话就是HTTP协议，优惠代码就是Cookie，当然，服务端要负责跟踪优惠代码的使用次数。在实战中，服务端会先发送一个神秘代码存在客户端这里，然后客户端带着这个特殊代码来服务端就能识别这个用户，从而不需要用户名密码就能进入登录状态。这就是网站实现自动登录的原理，大家懂了吗？”

好了，王老师的课讲完了，我们也把这道题的答案放到你的Cookie里面啦。

## 题解与验证

匿名访问题页，查看 HTTP 响应中题目专用的 Cookie 名。以下命令只输出名称含“答案”的字段名。

```sh
curl -fsS -D - -o /dev/null https://qlcoder.app/task/7530 |
  awk 'tolower($1) == "set-cookie:" && $2 ~ /答案/ {split($2, p, "="); print p[1]}'
```

实测输出 `这题的答案是oreo`，因此答案是 `oreo`。

2026-12-01，新站判题通过。
