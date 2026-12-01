---
id: 59
hexid: 75cc
title: 我要建站-3
source: https://qlcoder.app/task/75cc
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 28
points: 83.33
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 推荐大家使用mysql...这题是比较好的数据库的入门题。
statement_source: 现站题面
---

# 我要建站-3

## 题面

很多时候我们会需要持久化用户的数据,存储用户的数据有非常多的方式，比如文件系统，数据库（mysql等）,缓存（memcache，redis等）。

请提供一个url（即在答案框内输入你制作的网页的url，网页字符编码请用UTF-8），这个url能接受1个名为registerusername的参数，代表一个用户注册了该网站。

- 如果该用户名还未被使用，那么返回"register success"。
- 否则返回 "already used"。

用户访问url的形式举例:

- <https://qlcoder.app/train/register?registerusername=shinian> (第一次访问，由于shinian没注册，返回 "register success")
- <https://qlcoder.app/train/register?registerusername=shinian> (第二次访问，由于shinian已经注册了，返回 "already used")
- [https://qlcoder.app/train/register?registerusername=jiaye](https://qlcoder.app/train/register?registerusername=shinian) (第三次访问，由于jiaye没注册，返回 "register success")

这里你提交的答案不需要带参数,只需提交: <https://qlcoder.app/train/register> 即可
