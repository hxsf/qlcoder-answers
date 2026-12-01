---
id: 20
hexid: '7557'
title: 字符识别
source: https://qlcoder.app/task/7557
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 19
points: 55.56
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 如果你做出了这题，并且本身不是图形图像专业了,千里码团队非常欢迎你的加入
statement_source: 现站题面
---

# 字符识别

## 题面

- 现在中小学生群体中有一款很风靡的软件——[作业帮](http://www.zybang.com/)，app中有一个功能叫做拍照搜题，学生可以通过拍照的方式，将问题发到作业帮进行搜索，答案秒出。
- 拍照搜题中不可或缺的技术是光学字符识别。
- 这里有一个[压缩文件夹](question/cap1.7z)，里面有10000张含有英文单词的图片，其中一个英文单词出现了两遍，本题答案即为该英文字单词。

## 题解与验证

从一批印有英文单词的旋转图片中找出重复单词。`question/cap1.7z` 实际包含 10001 张 PNG，图片内容的字节摘要各不相同。

解题时按亮色文字像素的主轴旋转图像，裁剪出文字区域，再分批用 Tesseract 识别并汇总重复候选。逐张对照原图，`im1721.png` 和 `im5344.png` 均写着 **passbook**。不同图片中的文字倾角略有不同。已通过网站判题。

在本目录可用以下命令单独取出这两张原图，核对两处拼写。

```sh
dest=$(mktemp -d)
7z x -o"$dest" question/cap1.7z cap1/im1721.png cap1/im5344.png
```
