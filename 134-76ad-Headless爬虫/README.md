---
id: 134
hexid: 76ad
title: Headless爬虫
source: https://qlcoder.app/task/76ad
archived_on: '2026-12-01'
availability: 暂停提交
prerequisites:
- 24
points: 1000
scoring: 题页显示积分
author_note_source: 原注转述
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 作者谈到，自动化浏览器会给反滥用机制带来挑战。
statement_source: 题面节选与转述
---

# Headless爬虫

## 题面

这个时候怎么办呢？

你需要的是[phantomjs](http://phantomjs.org) or selenium。

在这里我推荐phantomJS。

PhantomJS 是一个基于 WebKit 的服务器端 JavaScript API。它全面支持web而不需浏览器支持，其快速，原生支持各种Web标准： DOM 处理，CSS 选择器，JSON， Canvas, 和 SVG。 PhantomJS 可以用于 页面自动化 ， 网络监测 ， 网页截屏 ，以及 无界面测试 等。

通过phantomJS，你可以构建非常完善的模拟用户行为的spider。也可以构建健全的网页自动化测试服务。

这道题以需要 JavaScript 渲染的页面为背景，介绍无头浏览器处理动态内容的用途。原评测要求从第三方邮箱账户页面收集一定数量的资料。新站不再提供账户材料，当前暂停提交。

**本题暂不能提交。**题目要用一份第三方邮箱的账号密码名单去登录别人的网站，复活版不提供这份名单。

## 题解与验证

这道题讨论需要 JavaScript 渲染的网页，以及无头浏览器在此类页面中的作用。原题依赖一个外部邮箱服务和历史账号材料。新站页面注明这道题暂停提交。[新站题面](https://qlcoder.app/task/76ad)

仓库保留了当时的题目材料和两份实验脚本。现有记录没有可核验的提交结果，本次仅做静态归档。
