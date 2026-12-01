---
id: 39
hexid: '7590'
title: vim
source: https://qlcoder.app/task/7590
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 2
points: 34.48
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: VIM is the God of editors, EMACS is God’s editor
statement_source: 现站题面
---

# vim

## 题面

[vim](http://www.vim.org/) 和 [emacs](https://www.gnu.org/software/emacs/) 被成为程序员的两大神器。
世界上只有三种编辑器，emacs、vim和其它。

目前 linux系统天然支持vim，vim已经成为了众多程序员的不二选择。
然而vim那陡峭的学习曲线却让许多coder望而生畏了。

在这里，我希望大家去了解&尝试使用vim，虽然你可能最终不能接受它。

try and fails，not fail to try！

请打开vim编辑器,依次输入

`it<Esc>$ae<Esc>ih<Esc>ea s<Esc>ii<Esc>bea na<Esc>hxpasr<Esc>iwe<Esc>A b<Esc>3aan<Esc>x`

在获得答案的同时感受vim带来的美（gui）妙（chu）= =！

## 题解与验证

从空缓冲区开始，按题目顺序执行普通模式和插入模式的按键。用 Vim 的 `normal!` 重放可以避开自定义键位映射：

```sh
vim -Nu NONE -i NONE -n -es \
  -c 'execute "normal! it\<Esc>$ae\<Esc>ih\<Esc>ea s\<Esc>ii\<Esc>bea na\<Esc>hxpasr\<Esc>iwe\<Esc>A b\<Esc>3aan\<Esc>x"' \
  -c '1print' -c 'qa!'
```

缓冲区最终只有一行 `the answer is banana`，答案为 **banana**。

2026-12-01，新站判题通过。
