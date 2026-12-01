---
id: 97
hexid: 763e
title: 拟合-2
source: https://qlcoder.app/task/763e
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 96
points: 50
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 最小二乘法是机器学习的基础的基础的基础。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 拟合-2

## 题面

用多项式来拟合点集在数据分析中经常用到。

最小二乘法是常用的求该多项式曲线的方法。

这里有一个10000行的[文本文件](question/145622513871043.txt)，文件的每一行有2个浮点数，代表一个点的坐标(x,y)。（所有点都在第一象限）

请找出一个多项式曲线 `Y=a*X^5+b*X^4+c*X^3+d*X^2+e*X+f`，使文件中所有点和该曲线的垂直距离的平方的和最短。

一个点(x,y)到该曲线的垂直距离为`abs(a*x^5+b*x^4+c*x^3+d*x^2+e*x+f-y)`。

你提交的答案包含6个浮点数a,b,c,d,e,f
。中间用`:`分隔。（举例:`-3.14:5.18:3.15:-3.16:-3.17:5.31`）

通过条件：提交答案所得的各点到曲线的垂直距离的平方和 <=8195000 时，即为通过。
