---
id: 82
hexid: '7611'
title: floodfill-1
source: https://qlcoder.app/task/7611
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 65
points: 83.33
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: floodfill 本身的思想很简单，但是对于图形图像这么复杂的事情来说，在实际工作中想要有非常好的效果也是很不容易的。目前美图秀秀的抠图功能已经基本可以虐掉photoshop了。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# floodfill-1

## 题面

抠图，是图像处理中最常做的操作之一，将图像中需要的部分从画面中精确地提取出来。
qlcoder中，展示mac奖励的图片，就是用美图秀秀从mac官网抠下来的啦。

![题图](question/145284784756574.png)

![题图](question/145284791955830.png)

目前很多图片处理工具都有类似的抠图功能比如，美图秀秀，photoshop。

在抠图过程中，最基本的一步就是分离前景背景，其中会用到一个填充方法叫做[floodfill](https://en.wikipedia.org/wiki/Flood_fill)。

![题图](question/145284748141674.gif)

floodfill的思想很简单，在这里不做过多的介绍，大家有兴趣可以看看：

- <https://zh.wikipedia.org/wiki/Flood_fill>

接下来有一张图片，该图片中有一条很长很长的蚊香蛙的背部图案，这个图案是一个文件的二进制表达。
每一环是一个bit，白色为1，蓝色为0，蚊香的最中心开始是文件头。

当你用floodfill正确的解析了这个文件，你会看到本题的答案。
![题图](question/145284816889895.png)

## 题解与验证

先从图片中心沿螺旋做四邻域广度优先搜索，记录到每个前景像素的最短步数。然后按颜色做第二次填充。原图的两种主色是白色和 RGB `(35, 182, 153)` 的蓝绿色。对每个通道允许 48 的偏差，并去掉面积不足 5 像素的抗锯齿碎片后，每个剩余色块对应一位。

按色块内像素的平均步数由小到大排列，依次将蓝绿色记为 0、白色记为 1。共得到 8,360 位，每八位按高位在前组装成一个字节，恰好还原一张 80 × 40 的 PNG。图中文字是 **Kakkl**，最后一位为小写字母 l。新站判题通过。

在本题目录使用 Python 3 和 ImageMagick 运行：

```sh
python3 solve.py > /tmp/qlcoder-082-answer.png
magick /tmp/qlcoder-082-answer.png -scale 600% /tmp/qlcoder-082-zoom.png
shasum -a 256 /tmp/qlcoder-082-answer.png
```

原尺寸结果共 1,045 字节，SHA-256 为 `b81b884aac8f019da9b1a2a6a2e7bf22bfb9a33f6554a8d8efd74779ce7e795f`。已逐块核对 PNG 的 CRC。
