---
id: 135
hexid: 76b0
title: XSS-1
source: https://qlcoder.app/task/76b0
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 11
points: 71.43
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 因为xss的问题奥利奥已经送出去1把键盘啦！
statement_source: 现站题面
---

# XSS-1

## 题面

xss一直是一个困扰qlcoder的问题呢。

这里是一个qlcoder的[意见反馈页](https://qlcoder.app/download/sug.html)，奥利奥每天早起都会浏览一遍。

展示用户提交的信息是非常危险的。因此奥利奥在意见反馈的预览页做了1点点小小的xss防御工作。

请提交你的反馈，当你能通过注入在 反馈预览页 alert出你的用户名，通过此题。

点题面里的链接，意见反馈页会下载到本机，用浏览器打开它来试，预览页也在这个文件里。试成了，把同样的反馈交到下面，排队评测，一般十几秒出结果：评测机用无头 Chromium 打开预览页，弹出的 alert 和你的用户名一字不差就通过。评测时没有网络，引不到站外的脚本。

## 题解与验证

仓库保留了原有的网页练习记录。新站使用隔离的浏览器进行判题，本题未提交。
