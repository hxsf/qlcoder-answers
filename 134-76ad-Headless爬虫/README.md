---
id: 134
hexid: 76ad
title: Headless爬虫
source: https://qlcoder.app/task/76ad
archived_on: '2026-12-01'
availability: 暂停提交
solution_status: 未解决
prerequisites:
- 24
points: 1000
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: PhantomJS和selenium是反爬虫team的噩梦..!
statement_source: 现站题面
---

# Headless爬虫

## 题面

很多时候我们的爬虫会爬取到有很多js script和ajax交互的网页。往往不执行这些js甚至获取不到你想要的信息。比如随处可见的瀑布流排版和加载更多。\
而且这些js脚本往往巨复杂无比，并且用专门的混淆工具混淆过。\
所以~一般的`curl`就玩不下去啦！！！

这个时候怎么办呢？

你需要的是[phantomjs](http://phantomjs.org) or selenium。

在这里我推荐phantomJS。

PhantomJS 是一个基于 WebKit 的服务器端 JavaScript API。它全面支持web而不需浏览器支持，其快速，原生支持各种Web标准： DOM 处理，CSS 选择器，JSON， Canvas, 和 SVG。 PhantomJS 可以用于 页面自动化 ， 网络监测 ， 网页截屏 ，以及 无界面测试 等。

通过phantomJS，你可以构建非常完善的模拟用户行为的spider。也可以构建健全的网页自动化测试服务。

---

目前市面上的信用卡管理app有很多。比较著名的有

51信用卡，网易有钱，挖财等等\
这些信用卡app的一个1个核心功能，就是帮助用户管理信用卡的账单记录。\
而这些记录一般在用户的邮箱内，以邮件的形式存储。\
拿163邮箱举例，51信用卡的爬虫，需要先根据用户的账号密码信息登录163邮箱。\
然后爬取用户的信用卡账单邮件。

---

这里有1000个网易163邮箱的账号和密码信息：163.txt。

请从<http://reg.163.com/>页面登陆，进入\
进入`https://reg.163.com/account/accountInfo.jsp` 查看个人昵称。

当你获取了其中任意500个昵称之后，通过此题。（之所以这么设置是因为有些账号可能因为各种原因被禁，但是总体的可用率会超过80%）

请提交这些账号和昵称。\
你的提交信息共500行，每行分别是网易邮箱的账号和昵称，中间用逗号隔开。\
格式如下:

```
〔邮箱已隐去〕,6b4a8648
〔邮箱已隐去〕,aabbcc
…
…
```

<strong>本题暂不能提交。</strong>题目要用一份第三方邮箱的账号密码名单去登录别人的网站，复活版不提供这份名单。

## 题解与验证

这道题讨论需要 JavaScript 渲染的网页，以及无头浏览器在此类页面中的作用。原题依赖一个外部邮箱服务和历史账号材料。新站页面注明这道题暂停提交。[新站题面](https://qlcoder.app/task/76ad)

据本仓库维护者说明，旧站练习使用的邮箱账号由主办方专门申请。目录按原样保存旧站题目输入和两份实验脚本。复活站已暂停提交，本次归档没有使用账号登录。
