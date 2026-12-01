---
id: 40
hexid: '7593'
title: 缺失的后缀
source: https://qlcoder.app/task/7593
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 21
points: 43.48
scoring: 题页显示积分
author:
  name: 朱丽霖
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 百度 人力资源-技术岗
  location: 北京市|朝阳
  note: 百度网盘为您提供文件的网络备份、同步和分享服务。空间大、速度快、安全稳固,支持教育网加速,支持手机端。欢迎各位使用百度网盘！！！
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 缺失的后缀

## 题面

在windows系统中，我们往往用文件扩展名来代表文件的类型。
比如.avi后缀的代表视频文件,.rar后缀的代表压缩文件，windows系统根据文件的扩展名来区分不同的文件类型并选择合适的应用程序打开。

用户的[百度网盘](http://yun.baidu.com/)中，往往存放着各式各样的类型的文件，由于用户上传不规范等各种原因很多文件的后缀已经缺失了。网盘的很多比如视频的播放功能，文档的预览功能都需要文件后缀的支持。

这里有一个[放着本题答案的文件](question/noname)，希望你可以找到正确的打开方式。

## 题解与验证

识别无扩展名附件各层的真实格式，找到答案。现站的 `/download/noname` 与仓库原先命名为 `noname.rar` 的文件逐字节相同，原件保存在 `question/noname`。

`file question/noname` 显示外层为 RAR。用 `bsdtar -tf question/noname` 查看成员，解开后得到 ZIP，再解开得到 600 × 600 像素的 BMP。本目录保留了这些已补后缀的中间结果。

在本目录运行 `tesseract 0b55b319ebc4b745d931e035cefc1e178a82156f.bmp stdout -l eng`，识别到 **metadata**。已通过网站判题。
