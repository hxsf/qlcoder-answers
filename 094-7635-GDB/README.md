---
id: 94
hexid: '7635'
title: GDB
source: https://qlcoder.app/task/7635
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 21
points: 66.67
scoring: 题页显示积分
author:
  name: fengbohello
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 启明星辰 开发工程师
  location: 北京市|海淀
  note: 作者已失联,请作者看到此题联系qlcoder领取键盘!
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# GDB

## 题面

《程序员的自我修养》说：真正了不起的程序员对自己程序的每一个字节都了如指掌。对于这句话，我深以为然。对于一个程序员来说，调试程序那是永远逃不掉的。当你辛辛苦苦写完了一大坨代码，编译，运行，一气呵成，然后开始悠然的等待，等待结果的到来…之后你看到的是日志乱了，IO乱了，一切都乱了，程序跑飞了…你一遍一遍的检查代码，走遍每一个分支，看过每一个变量，怎么看都没有问题。更可气的是，经过多次的运行测试，你发现这程序有时候跑对了，但有时候却跑飞了。只剩下了最后一招，调试，扒开程序的层层外衣，找到出错的那行代码，然后干掉它。
很多时候,在测试环境下100%正确的程序扔到线上就莫名其妙的发生各种错误,并且你在测试环境里模拟不出来，怎么办，最后的救命稻草，就是线上现场debug。
说到调试程序，自然要提到大名鼎鼎的GDB了，在GDB的面前，你的程序的内存空间就赤裸裸的暴露在了你的面前，变量、堆栈、线程、执行指定的函数都清晰可见。
下面就是一个简单的多线程程序，答案就在某一个线程的堆栈里面，当你用gdb调试线程，你就可以看到答案啦~

- [windows版本](question/debug_win7_x86.exe)
- linux32版本
- [linux64版本](question/debug_linux_x86_x64.bin)
- [mac版本](question/debug_mac.bin)

debug_mac.bin、debug_win7_x86.exe 不是原站的原件（取自当年做题的人留下的副本），运行前请自己斟酌。题面里的“windows版本”其实是 64 位程序。“出题人说”里领键盘的事是原站当年的，早已结束。

## 题解与验证

一个多线程程序把答案藏在线程的调用栈中。[question](question/) 收录复活站提供的 Linux、Windows 和 macOS 版本。站点注明后两份来自当年解题者保存的副本。

Linux 版保留了符号信息。在对应线程的入口 `begin_work`，编号为 6 的分支调用 `_The_()`，再逐层调用 `_answer_()`、`_is_()`、`_orangutan_()`，最后进入 `sleep`。可以离线查看这些函数的反汇编。

```sh
objdump -d --demangle question/debug_linux_x86_x64.bin | less
```

从实际调用链读到的答案是 `orangutan`，新站已判定正确。
