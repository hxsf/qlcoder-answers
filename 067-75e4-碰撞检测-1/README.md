---
id: 67
hexid: 75e4
title: 碰撞检测-1
source: https://qlcoder.app/task/75e4
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 63
points: 45.45
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 碰撞检测需要非常深的计算几何的基本功，尤其是3维碰撞检测，和凸包等等都有很大的关系。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 碰撞检测-1

## 题面

碰撞检测是游戏开发的基本功。我相信现在基本只要是个游戏就会用到碰撞检测吧。
这里有关于云风大神在实战中介绍的[3d碰撞检测](http://blog.codingnow.com/2006/12/collision.html)。

![题图](question/145052542850067.png)

[这个博客](http://www.cnblogs.com/kenkofox/archive/2011/09/06/2168944.html)里有一个比较好的小球碰撞的demo。

在一个1000\*1000cm的矩形中，有9个小球，小球的半径为5cm，小球绝对刚性，整个系统中不需要考虑摩擦力。
每次碰撞均符合动量守恒定律和动能守恒定律。

接下去有9行，每行4个整数。分别代表9个小球的初始状态。
前2个数字代表小球初始的圆心坐标(x,y)。

后面两个数字代表小球x轴的速度和y轴的速度(a,b),单位cm/s。
速度为正，代表朝着坐标轴正方向运行，速度为负反之。

每个小球的初始坐标和初始速度如下:

- 10 10 1 2
- 20 20 3 4
- 30 30 5 6
- 40 40 7 8
- 50 50 9 10
- 60 60 -11 -12
- 70 70 -13 -14
- 80 80 -15 -16
- 90 90 -17 -18

请问，经过10分钟后，第一个小球的精确的坐标。（精确到小数点后3位）格式:a,b 。
