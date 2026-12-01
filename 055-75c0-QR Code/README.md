---
id: 55
hexid: 75c0
title: QR Code
source: https://qlcoder.app/task/75c0
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 21
points: 45.45
scoring: 题页显示积分
author:
  name: saltless
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 腾讯 微信事业部 交易型业务后台开发工程师
  location: null
  note: '早期微信用户体验两大杀招: 扫一扫和摇一摇。'
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# QR Code

## 题面

QR Code就是大家所熟悉的二维码，现在可以说在生活中随处可见了。
随着智能手机的普及，QR Code由于容错性好（不同角度拍摄识别度均很高），识别速度快等优点，被运用在各个生活场景中。
2010年铁道部也引进了QR Code.

---

微信，是一个生活方式，是一款超过五亿人使用的手机应用。

自5.4版本开始，微信加入了识别图中二维码功能，即在好友聊天记录或者在微信朋友圈见到有“二维码”图片相关内容，用户都可以通过长按图片，然后就可以直接选择识别图中二维码了。

很多不法份子将一些非法的钓鱼网站的url编入二维码中，误导很多微信用户点击打开，使一些用户遭受的损失。

因此微信的反作弊部门会在用户传图片的过程中自动的识别图片中的二维码，如果发现二维码中所含的信息涉及到非法的钓鱼网站，会立即屏蔽并对传播危险信息的用户做权限限制。

下图是一个比较大的QR Code的image，这题的答案就在里面^_^。

![题图](question/144974949555397.png)

## 题解与验证

用 ZBar 解码原图。二维码正文有 22 行，末行直接给出答案。在本目录运行：

```sh
zbarimg -q --raw question/144974949555397.png | tail -n 1
```

输出 `The answer is E921775`，提交内容为 **E921775**。

2026-12-01 已在新站账号的通关记录中核实。
