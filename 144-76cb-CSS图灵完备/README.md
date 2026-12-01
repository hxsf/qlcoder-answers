---
id: 144
hexid: 76cb
title: CSS图灵完备
source: https://qlcoder.app/task/76cb
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 10
points: 58.82
scoring: 题页显示积分
author:
  name: shinian
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 千里码 网站开发
  location: 浙江省|杭州
  note: CSS中真的藏匿着图灵机的灵魂吗？
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# CSS图灵完备

## 题面

众所周知，CSS是用来控制样式的，是一种用于网页排版的语言。然而，**CSS是图灵完备的吗**？

图灵完备就意味着这门语言的能力和一个[图灵机](https://zh.wikipedia.org/wiki/%E5%9B%BE%E7%81%B5%E6%9C%BA)是等价的，也就是说，图灵机能做的事情，CSS也能做。

然而要知道，我们日常所使用大多数编程语言，比如C、Java、Python等等，其能力，也不会超过一个普通的图灵机。

如果说CSS的图灵完备的，也就意味着我们今天所使用的一切程序，包括操作系统、浏览器、大型网络游戏等，都可以用CSS来编写出来。

大多数人会认为，CSS连if-else，内存访问之类的基本操作都没有，谈何图灵完备？

Stack Overflow上也有[这个问题](http://stackoverflow.com/questions/2497146/is-css-turing-complete)，虽然大多数人都持否定看法，然而，某个回答者用CSS编写了[Rule 110](https://en.wikipedia.org/wiki/Rule_110)的模拟程序。而Rule 110的计算能力和图灵机是等价的，从而证明了CSS是图灵完备的。

回答者给出了整个程序的全部[代码](http://jsfiddle.net/Camilo/eQyBa/)，供大家学习。

虽然这段程序是否真的证明了CSS是图灵完备的，还存在争议。但这段程序无疑向大家表名了CSS是可以实现一些简单的编程。而其中的奥秘，就在于**CSS选择器**。

现在这里有了一个[简单的网页](question/connect-three-demo.html)，里面实现了一个简单功能：

- 对格子点击，格子的内容会在点和圈之间切换
- 如果有任意三个格子内容是圈，下方p标签的内容为`connected`
- 如果没有三个格子内容是圈，下方p标签的内容为`not_connected`

现在要你提交一段CSS代码使得：

- 任意横着或竖着或斜着的三个圈相连（五子棋规则下三子相连），下方p标签的内容为`connected`
- 否则下方p标签的内容为`not_connected`

你提交的CSS代码会被嵌入到示例CSS注释中标明的那一段中间（请查看示例网页的CSS代码）。

例如，提交`input:checked ~ input:checked ~ input:checked ~ p:after {content: "connected";}`就得到了示例网页的CSS代码。

后台用Selenium控制FireFox(具体版本为:`Mozilla Firefox 45.3.0`)进行测试，测试大概需要10s~30s（取决于你提交的CSS的复杂程度）。

由于测试一次速度较慢，推荐本地调试好，确认无误后才提交。

提示：

1. 阅读Rule110的CSS实现并理解
2. 仔细查看示例网页的CSS和HTML代码
3. 如果不熟悉CSS选择器，建议查阅[标准](https://www.w3.org/TR/css3-selectors/)

提交后排队评测，一般十几秒出结果。现在用无头 Chromium 检查（题面里说的 Firefox 45 是原站的）。想在本机跑：把 CSS 写进题面的示例网页，用浏览器打开，再把 [connect-check.js](question/connect-check.js) 整段粘进控制台（F12），它摆的盘面和线上评测一样。

## 题解与验证

在 7×7 棋盘上用 CSS 判断是否有横、竖或任一斜向的连续三子。成立时段落的 `::after` 显示 `connected`。[新站题面](https://qlcoder.app/task/76cb)

每行有七个复选框和一个行末 `label`。横向相邻格在 DOM 中相距 1 个元素，纵向相距 8 个，两条对角线分别相距 7、9 个。用相邻兄弟选择器匹配三个已选框，再改变后续段落的生成内容。行末标签阻断了错误的跨行匹配。

`index.html` 保留了可直接打开的答案页，提交的四条 CSS 位于文件内标明的区域。`question/` 存放题面示例与检查器。打开答案页后，在浏览器控制台执行 `question/connect-check.js` 的内容。本地 Chromium 和新站评测均通过全部 4,842 个盘面。
