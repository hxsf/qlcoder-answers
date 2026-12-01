---
id: 147
hexid: 76d4
title: Docker
source: https://qlcoder.app/task/76d4
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites: null
points: 125
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: null
  avatar_type: 站点默认头像
statement_source: 现站题面
tree_position: 官方存档未收录位置
---

# Docker

## 题面

小明想把他的 PHP 环境装进容器里，于是来找食小年。食小年说：别急，先学会用别人做好的镜像。

Docker 的镜像可以理解成一个打包好的系统环境，下载下来就能直接运行，在谁的机器上都一样。

食小年在 Docker Hub 上放了一个镜像 `qlcoder/qlcoder`。你的任务是：

1. 在自己的电脑上装好 Docker。
2. 把这个镜像下载下来并运行。
3. 它会输出一行 `The answer is xxx`，把其中的 `xxx` 提交即可。

提示：不知道怎么下载和运行镜像的话，可以看 Docker 的[官方入门文档](https://docs.docker.com/get-started/)。

这个镜像是 2016 年做的，只有 linux/amd64 一种平台。在 Apple 芯片的 Mac 上运行时可能要加 --platform linux/amd64 参数。
