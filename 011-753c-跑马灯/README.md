---
id: 11
hexid: 753c
title: 跑马灯
source: https://qlcoder.app/task/753c
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 10
points: 47.62
scoring: 题页显示积分
author:
  name: Evan
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 美团 android技术经理
  location: 北京市|朝阳
  note: node.js已经把js提升到了一个新的高度了
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 跑马灯

## 题面

在各个电商网站（淘宝、京东、唯品会、蘑菇街等）的大促期间，经常会搞各种抽奖活动来刺激用户消费。

而这些花花绿绿的抽奖活动（抽奖大转盘，跑马灯等）主要基本是由JavaScript编写的。下面是一个JavaScript写的[跑马灯](question/63343.html)。

看看各位的运气如何，能不能抽到大奖通过此题呢？

点题面里的链接，网页会下载到本机，用浏览器打开它。

## 离线预览

打开[离线页面](question/offline.html)可查看题目素材。离线副本使用本地样式、图片、jQuery 和跑马灯脚本。原版 CSS 同样保留，离线样式将其中的图片地址指向本地。 [原始 HTML](question/63343.html)

## 题解与验证

在本题目录查看 `question/63343.html` 和 `question/lottery.marquee.js`。页面传给插件的 `Math.floor(Math.random() * 11) + 1` 仅产生 1 到 11，显示大奖提示的分支要求 `winId == 12`。插件同时保存了提示密文和用来读取它的口令。使用附件原有的 CryptoJS 实现，可离线还原提示：

```sh
node - <<'JS'
const fs = require('node:fs');
const vm = require('node:vm');
const context = vm.createContext({});
vm.runInContext(fs.readFileSync('question/aes.js', 'utf8'), context);
const plugin = fs.readFileSync('question/lottery.marquee.js', 'utf8');
const [, encrypted, passphrase] = plugin.match(/CryptoJS\.AES\.decrypt\("([^"]+)", "([^"]+)"\)/);
const { AES, enc } = context.CryptoJS;
console.log(AES.decrypt(encrypted, passphrase).toString(enc.Utf8));
JS
```

提示给出 `Brendan Eich`，保留中间的空格。

2026-12-01 已在新站账号的通关记录中核实。
