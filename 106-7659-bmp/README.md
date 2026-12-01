---
id: 106
hexid: '7659'
title: bmp
source: https://qlcoder.app/task/7659
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 101
points: 55.56
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: bmp由于格式本身没有任何压缩算法，往往用来保存高清的高质量的无损的大图。在摄影方面运用比较广泛。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# bmp

## 题面

bmp是最标准最易理解的图片存储格式。是windows系统下通用的位图格式。
详情可以看
[bmp file format](https://en.wikipedia.org/wiki/BMP_file_format)

jpg,png都是采用了图片的有损压缩算法从而达到较大的压缩比。

下有一个标准的bmp格式的图片，但是一般的文件浏览器无法正常的打开它。
当你了解了bmp格式的原理后，相信你可以以正确的方式打开图片，看到答案。

![题图](question/145752260153647.bmp)

题面最下面有一张 bmp 图片，浏览器里显示不出来（本来如此）。图片地址是 /uploads/145752260153647.bmp，请下载下来处理。

## 题解与验证

[题面 BMP](question/145752260153647.bmp) 的宽高是 224×96，图像从偏移 1,078 开始。文件头写的是每像素 7 位。数据区恰有 18,816 字节，等于 `224 × 96 × 7 ÷ 8`。逐行从高位起每 7 位取一个调色板索引，扩展成一字节，沿用原有调色板，更新文件头的色深、数据长度和文件大小即可复原。

```sh
python3 app.py
```

这会生成可直接查看的 `repaired.bmp`（22,582 字节）。图上的答案是 `shortofasixpack`，新站已判定正确。目录根部的同名 BMP 和 `aaa.bmp` 是历史实验中已把色深改为 8 的副本，`out.bmp` 是当时的输出。
