---
id: 116
hexid: '7677'
title: 帧间压缩-1
source: https://qlcoder.app/task/7677
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 51
points: 200
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 如果没有帧间压缩技术，1部标清电影的大小大约在40G。
statement_source: 现站题面
---

# 帧间压缩-1

## 题面

帧间（Interframe）压缩是基于许多视频或动画的连续前后两帧具有很大的相关性，或者说前后两帧信息变化很小的特点。也即连续的视频其相邻帧之间具有冗余信息，根据这一特性，压缩相邻帧之间的冗余量就可以进一步提高压缩量，减小压缩比。帧间压缩也称为时间压缩（Temporal compression）。

帧间压缩之所以有很好的压缩比，是因为一个视频中往往前后两帧大体相似。

这里有一个[压缩后的文件夹](question/cat.zip)，共140张jpg图片。这140张图片来自1段140帧的视频。该视频的帧间压缩效果非常的出色。请按帧的先后顺序还原该视频。\
第一帧是 `D19B.jpg`。

每个文件名有4位的16进制数组成。\
当你还原了该视频后，请提交1个长度为560的16进制字符串。\
本题的答案为该字符串。
