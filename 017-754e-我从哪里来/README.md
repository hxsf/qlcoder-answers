---
id: 17
hexid: 754e
title: 我从哪里来
source: https://qlcoder.app/task/754e
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 6
points: 37.04
scoring: 题页显示积分
author:
  name: 王图勇
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 新浪 财经科技事业部技术总监
  location: 北京市|朝阳
  note: 我是谁?我从哪里来?我要到哪里去? 这不仅仅只是人生三问
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 我从哪里来

## 题面

HTTP协议定义了很多HEADER，而Referer就是其中的一种。当浏览器向Web服务器发送请求的时候，一般会带上Referer，告诉服务器我是从哪个页面链接过来的，服务器借此可以得知请求的跳转信息。比如从我主页上链接到一个朋友那里，他的服务器就能够从HTTP Referer中统计出每天有多少用户点击我主页上的链接访问他的网站。

Referer其实应该是英文单词Referrer，不过拼错的人太多了，所以编写标准的人也就将错就错了。 关于HTTP Referer使用非常简单，使用场合比较多的是用于页面统计、资源防盗链等。

这题的答案非常简单，是`referer`，但是只有来自于[我党官网](http://cpc.people.com.cn/)的用户才有资格提交哦！

## 题解与验证

题目考察 HTTP 的 Referer 请求头。题面直接给出答案 **referer**，并要求提交请求满足指定来源条件。

在登录状态下使用普通网页表单提交该答案，站点因来源不匹配拒绝了提交。本题没有本地输入文件。
