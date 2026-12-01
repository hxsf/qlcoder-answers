---
id: 1
hexid: 751e
title: 码之初
source: https://qlcoder.app/task/751e
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites: []
points: 22.73
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 程序的本质是逻辑与算法,算法的本质是数学。希望各位在IT界摸爬滚打的同时,练好基本功,深挖洞,广积粮。
statement_source: 现站题面
---

# 码之初

## 题面

你好，欢迎来到千里码，我们旨在提升每一位到来的coder的编程水平。在这里你可以了解到其他coder在各大公司会用到的各种实战技能，也可以通过查阅学习资料去掌握这些技能。

作为一位coder，首先需要掌握一门编程语言以及数学常识。我们希望你现在已经掌握了一门编程语言的基本用法。

第**2333**个能被**2或者被3整除**的正整数是多少?

请把答案填入答题框内，如果有问题请点击右侧按钮查阅题目相关讨论区。

被2或者被3整除的正整数依次是：`2,3,4,6,8,9,10,12,14,15,16,18…`。

## 题解与验证

每 6 个连续正整数中有 4 个能被 2 或 3 整除。前 583 组共有 2,332 个，最后一个数为 3,498。再往后第一个符合条件的是 **3500**。用容斥计数复核，`n//2 + n//3 - n//6` 在 3,499 时等于 2,332，在 3,500 时等于 2,333。

2026-12-01 已在新站账号的通关记录中核实。
