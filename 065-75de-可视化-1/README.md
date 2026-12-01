---
id: 65
hexid: 75de
title: 可视化-1
source: https://qlcoder.app/task/75de
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 18
points: 41.67
scoring: 题页显示积分
author:
  name: julytail
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蘑菇街 打杂
  location: null
  note: 我在工作中做了一套自动化的根据数据生成相应图片，并生成相应邮件的系统，公司的运营可以选择订阅这套系统，这样他们会在每天早上收到数据邮件，并很直观的评估出自己在内容运营和推广上的成果。每每新入职的同事，我就告诉他们这些邮件是我每天早上爬起来专门整理好发的，他们都感激涕零，排队请我吃饭。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 可视化-1

## 题面

作为一个数据挖掘工程师，我在工作中很多时候需要自己做图，让其他运营同事更直观的理解用户沉淀在网站上的行为数据。这个过程我们称之为数据可视化，这可是大数据分析中很重要的一个环节。有道是一图胜千言，无图无真相。

![题图](question/145035198038693.jpg)

目前数据可视化有非常多实用的工具，我在工作中主要用的是[R](https://www.r-project.org/)，它能集数据分析和可视化于一身，比matlab好用呢，而且开源免费…

[这个文件](question/145035182953188.txt)包含1万行，
每行有两个数，代表一个小圆的圆心位置，圆的半径统一是5..

当你把这些小圆画出来，就可以很直观的看到答案了。

## 题解与验证

输入中每行是一对像素坐标。以白色为底，在每个点画一个半径 5 的黑圆，相邻黑圆会连成文字。在本目录运行：

```sh
awk '{print "circle", $1 "," $2, $1+5 "," $2}' question/145035182953188.txt |
  magick -size 600x420 xc:white -fill black -draw @/dev/stdin -trim +repage /tmp/qlcoder-065.png
```

打开生成的 PNG，图中文字为 **d3js.org**。

2026-12-01，新站判题通过。
