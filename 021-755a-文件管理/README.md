---
id: 21
hexid: 755a
title: 文件管理
source: https://qlcoder.app/task/755a
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 3
points: 35.71
scoring: 题页显示积分
author:
  name: 谢印超
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 360 安全卫士研发工程师
  location: 北京市|朝阳
  note: 依稀记得大学时候的各种放小片片的文件夹,都叫做“党的先进性教育” “中日友好关系发展”。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 文件管理

## 题面

文件管理是操作系统中一项重要的功能。其重要性在于，在现代计算机系统中，用户的程序和数据，操作系统自身的程序和数据，甚至各种输出输入设备，都是以文件形式出现的。

而在日常使用计算机时，会产生很多垃圾文件，导致计算机运行速度降低。之后就出现了很多诸如电脑管家，360卫士之类的软件出现，清理这些垃圾文件。

这里需要将这些垃圾归类，并计算其大小，之后根据用户需求删除或继续保留。

这里有一个[文件夹](question/root.rar)，答案就在里面最大的text文档里面。

## 题解与验证

在多层目录中寻找字节数最大的文本文件，读取其中给出的答案。原始附件为 `question/root.rar`。

在本目录运行下列命令解压到临时目录，再让脚本遍历所有 `.txt` 文件。

```sh
dest=$(mktemp -d)
bsdtar -xf question/root.rar -C "$dest"
python3 walk.py "$dest/root"
```

最大文件为 `root/13/26/16.txt`，共 49 字节。用 GBK 解码可读到 **Total Commander**。已通过网站判题。
