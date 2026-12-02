---
id: 8
hexid: '7533'
title: 数据脱敏
source: https://qlcoder.app/task/7533
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 7
points: 28.57
points_as_of: '2026-12-02'
scoring: 题页显示积分
author:
  name: 阿润
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蘑菇街 安全团队负责人 李润哲
  location: 浙江省|杭州
  note: 一切以明码存放用户隐私数据的行为全都是耍流氓= =!
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 数据脱敏

## 题面

当你在建网站的时候，往往需要保存用户的账号密码，由于直接存下用户的明文密码是非常不安全的，大名鼎鼎的csdn曾经就因为被黑客爬了数据库，导致600w用户的信息外泄。密码竟然是明文!!! 用户信息加密去除敏感信息是一个网站开发者的基本功，这里最常用的加密方式当然是md5啦~这里提供一个[md5加密网站](http://tool.chinaz.com/Tools/MD5.aspx)。

由于一次攻击事件,黑客拿到了@shinian的32位经过md5处理后的密码 7E38890B870934B126F66857ED6B57B9,
shinian又是一个很喜欢用8位生日数字作为密码的人…糟糕,好像知道了什么呢！
这题的答案就是shinian的密码明文..

## 核验记录

用 `printf %s administrator | openssl dgst -md5` 计算小写 `administrator`（末尾无换行）的 MD5，得到 `200ceb26807d6bf99fd6f4f0d1ca54d4`，与题面摘要不符。

## 题解与验证

2026-12-02，已在新站技能树核对 hxsf 的通过记录。题页当时显示 28.57 积分。

hxsf 的 Rust 解法保存在 [src/main.rs](src/main.rs)。在本题目录执行 `cargo check --locked --offline -p q-008-7533`，编译检查通过。
