---
id: 121
hexid: '7686'
title: 多帧合成
source: https://qlcoder.app/task/7686
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 116
points: 100
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 多帧合成初窥门径管中窥豹题
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 多帧合成

## 题面

安防领域，摄像头监控的主要的高危场景发生在晚上，而晚上由于采光等原因，画面是相当模糊的。\
 摄像头拍摄的录像的单帧画面，犯罪嫌疑人在打架斗殴，但是很难拍摄到面部细节以及衣服图案。

为了更加突出主体部分，技术人员通过连续多帧的图片，进行多帧合成，从而提高画面的清晰度。

该技术也使用于拍摄照片的多帧防抖动。

多帧防抖是纯数字的防抖技术，它的基本原理是，单帧拆成多帧拍摄，然后对齐合成。苹果在早起便采用了该技术，苹果设定的多帧为4帧，举个栗子：假设测光得到了1/20秒，这个值对于一般人来说可能并不安全，会导致手抖，那么多帧防抖机制此时会启动，让摄像头连续拍摄4帧1/80秒的照片，当然，也可能拍摄成4张曝光时间并不等长的照片，然后对齐，多帧的交集可以合成一张不抖动的图像。

\------------------------------------------------

这里有个视频文件：[监控.mp4](question/jiankong.mp4)（55 MB，时长 4 小时）。

该视频文件将一个bmp格式的img以16进制的方式给出。（看了视频就懂了）

当你了解了多帧合成等相关技术，你就可以看到答案了。^_^
