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
statement_source: 题面节选与转述
---

# XSS-1

## 题面

xss一直是一个困扰qlcoder的问题呢。

展示用户提交的信息是非常危险的。因此奥利奥在意见反馈的预览页做了1点点小小的xss防御工作。

反馈预览会把用户输入呈现在网页上。题目以这个场景说明跨站脚本风险，以及渲染时区分文本和可执行内容的重要性。新站在隔离浏览器中校验预览结果，原评测要求结果与提交者的站内用户名一致。

## 题解与验证

仓库保留了原有的网页练习记录。新站使用隔离的浏览器进行判题，本题未提交。
