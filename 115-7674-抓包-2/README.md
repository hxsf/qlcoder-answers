---
id: 115
hexid: '7674'
title: 抓包-2
source: https://qlcoder.app/task/7674
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 58
points: 43.48
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 抓包只是开始，分析才是王道。。
statement_source: 现站题面
---

# 抓包-2

## 题面

最近又被运营商劫持了，打电话投诉让我保留证据，于是乎我傻傻的截了几个小广告的图作为证据。\
最后运营商的coder来帮我排查。。『给我看看你的证据。。』 『截图。。？截图能作为证据么？大哥你是不是搞it的？我要的是你抓下来的包。。』

抓包只是开始，分析才是王道。。

答案就是这些[证据](question/catch.data)里。

## 题解与验证

题面给出一份抓包，要求通过网络数据还原网页上的文字。可离线用 Wireshark 的“导出对象 → HTTP”打开 [catch.data](question/catch.data)，或用命令行从现有抓包中导出文件。

```sh
tshark -nr question/catch.data --export-objects http,/tmp/qlcoder-115-http > /dev/null
```

抓包中有 10 个 HTTP 200 响应。重新导出的 HTML 与 [pages/page.html](pages/page.html) 按行相同，8 个 PNG 与 [pages](pages/) 内的文件逐字节一致。网页把 `1.png` 至 `7.png` 按编号从上向下排列，每张高 2 像素。用 ImageMagick 离线拼合即可读出文字。

```sh
magick pages/[1-7].png -append -background white -alpha remove -resize 300% /tmp/qlcoder-115.png
```

答案为 `blowin' in the wind`，新站已判定正确。
