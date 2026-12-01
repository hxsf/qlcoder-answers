---
id: 10
hexid: '7539'
title: Basic CSS
source: https://qlcoder.app/task/7539
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 4
points: 43.48
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 不要以为ios和android火了css就没用了,html5会杀回来的呢！
statement_source: 现站题面
---

# Basic CSS

## 题面

CSS（Cascading Style Sheets）是网站开发必备技能之一，当前所有的主流浏览器均支持层叠样式表。

将[这个网页](question/46477.html)（如网页出现乱码，请将浏览器编码设置为UTF-8）中的大约一个汉字大小的黑框位置依次修改为`32px 161px`和`49px 40px`。

两个黑框内的文字就是答案啦。

点题面里的链接，网页会下载到本机，用浏览器打开它再改。

## 离线预览

打开[离线页面](question/offline.html)可查看题目素材。离线副本使用题面配套的本地图像，同一张 CSS 精灵图在两个方框中以不同偏移显示。 [原始 HTML](question/46477.html)

## 题解与验证

页面把 800 × 600 的精灵图缩放到 400 × 300，每个窗口只显示 24 × 24 像素。背景图默认平铺，正偏移 32、161 后，左框左上角对应原图缩放后的坐标 (368, 139)，即 (400 − 32, 300 − 161)。同理，右框从 (351, 260) 开始。

在本题目录运行 ImageMagick，将两个窗口从左到右拼在一起并放大。

```sh
magick question/46477.png -resize '400x300!' \
  \( -clone 0 -crop 24x24+368+139 +repage \) \
  \( -clone 0 -crop 24x24+351+260 +repage \) \
  -delete 0 +append -scale 800% /tmp/ql010.png
```

左框显示「哈」，右框显示「坤」，合起来是 **哈坤**。

2026-12-01，新站判题通过。
