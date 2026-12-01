---
id: 37
hexid: 758a
title: 访客统计2
source: https://qlcoder.app/task/758a
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 5
points: 41.67
scoring: 题页显示积分
author:
  name: 玉龙
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蚂蚁金服 支付宝微贷事业部高级开发工程师
  location: 浙江省|杭州
  note: 之所以是50亿,一是因为这个数据符合我国的人口预算..二是正好超过了很多机器的内存大小...让问题变得更棘手了
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 访客统计2

## 题面

到这里，访客统计1大家都已经做出来了，大家设想一下，类似支付宝这样的公司，每天的uv可能上亿，访问日志的行数可能上10亿行！！！

ok，这里有个50亿行的日志文件，文件的每一行是一个整数（这个整数是一个用户的userId），代表该userId的用户访问了1次网站…
那么问题来了，访问网站次数最多的用户是哪一个？本题答案就是该用户的userId。

一个50亿行的日志文件，上传到本网站上让大家下载，对此，shinian是拒绝的…

但是，万能的<strong>@玉龙</strong>提供了一个**日志文件的生成器**。**@玉龙**提供的两段生成日志的代码，分别是[java语言描述](question/144423128246709.java)和[c语言描述](question/144423117543815.cpp)。（这两段代码输出一致,只是为了方便各位同学,由于该题非常需要执行效率,抱歉没有提供高级语言的版本）

- PS: 如果你找到了多个userId并列第一,填写任意一个都可通过此题。

## 题解与验证

依题面给定的伪随机生成器依次产生 50 亿个 32 位用户 ID，求出现次数最多的一位用户。排名并列时可提交其中任意一位。官网提供的两份生成器源码已存入 `question/`。

`solve.cpp` 按 ID 的最高两位分四次计数。每次从相同的初始状态生成完整序列，只统计当前分组。每个 ID 先占四位，计数超出 15 时用额外映射存储，故能得到精确次数。位数组约占 512 MiB，无需将 50 亿行写入文件。

```sh
dest=$(mktemp -d)
c++ -O3 -std=c++17 solve.cpp -o "$dest/visitors"
"$dest/visitors"
```

实测输出 `3155345231 13`，该用户共出现 13 次。答案 **3155345231** 已通过网站判题。
