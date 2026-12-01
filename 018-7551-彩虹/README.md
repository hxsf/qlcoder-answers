---
id: 18
hexid: '7551'
title: 彩虹
source: https://qlcoder.app/task/7551
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 3
points: 31.25
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 这题对熟练使用qq的同学来说只需要一首歌的时间,我来送大家一首歌~
statement_source: 现站题面
---

# 彩虹

## 题面

彩虹

- 色彩对网站的重要程度不言而喻。淘宝网全站的黄色基调不是偶尔，因为黄色能刺激人类的购买消费欲望哦~
  同样的网站不同的配色能给人完全不一样的感觉。最近非常流行的秘密花园,就是靠各种不同的配色获得完全不同的视觉效果而流行起来的，欣赏一下吧^_^
  ![题图](question/74024.jpg)
- 了解色彩的基本原理是非常有必要的。
- 那么问题来了,下面这张图片是一张纯色图片。这题的答案就是这张图片色彩的rgb值。（答案格式:100-212-312,三个数字分别代表red,green,blue分量的色彩）
- ![题图](question/61244.jpg)

[题页配音](https://qlcoder.app/uploads/music.mp3)

### 资源存档说明

- music.mp3 · 原地址返回 HTTP 404

## 题解与验证

用 ImageMagick 检查题面末尾的纯色图。在本目录运行：

```sh
magick question/61244.jpg -format '%k %[pixel:p{0,0}]\n' info:
```

输出 `1 srgb(176,223,229)`。全图只有一种颜色，按题意以连字符连接红、绿、蓝分量，答案为 **176-223-229**。

2026-12-01，新站判题通过。
