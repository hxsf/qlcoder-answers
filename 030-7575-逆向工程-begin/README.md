---
id: 30
hexid: '7575'
title: 逆向工程-begin
source: https://qlcoder.app/task/7575
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 21
points: 55.56
scoring: 题页显示积分
author:
  name: 黄飞虎
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 我党 有关部门
  location: null
  note: 目前国内的互联网公司还没有非常的开发，开源，分享，因此有着非常多的『商业机密』,其实逆向工程远比你想像得运用面还要广很多。 PS:如果你徒手玩通关这个游戏...请联系我收下我的膝盖...
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 逆向工程-begin

## 题面

### 逆向工程专栏系列

大家好,我是飞虎,曾在我党体制的公安机关从事网络安全的工作。
在我的学习和工作过程中,经常会用到很多逆向工具…包括c++,jar包,flash,android等等…
目前逆向工程是国外基础教学的一个非常大的分支，包括逆向工程，反逆向工程，运用面非常之广。

- 曾经instagram推出滤镜大受欢迎后,国内的360包括美图秀秀均用类似基于去研究国外的竞争对手。
- 华为早期持续靠逆向思科的产品起家,才有了今天的华为帝国。

因此我在这里会以每周的频率定期更新逆向工程相关的技术和知识。前期以task的形式给出，后续会
补上学习资料…
另外欢迎大家加入我党，加入体制内,目前国内公安体系越来越重视互联网技术,想成为有关部门么？想查水表么？
可以联系我哦…
最后放一个大大的徽章,希望大家不要做坏事哦。
![题图](question/144344742453777.jpg)

这里是一个[swf格式的小游戏](question/maeda.swf)…非常的精美和优雅…
玩通关之后就能看到答案了…

现在的浏览器已经不能播放 Flash，这个 swf 要用独立的播放器打开，或者反编译。

## 题解与验证

小游戏把关卡和通关提示拼成字符串，显示在 `lvltext` 中。附件是未压缩的 Flash 5 文件，通关提示可以直接在字节码的常量池里找到。在本题目录核对其偏移并查看对应的 ActionScript 1 字节码。

```sh
python3 -c "from pathlib import Path; print(Path('question/maeda.swf').read_bytes().index(b'y o u r   a n s w e r'))"
xxd -g1 -s 0x23ce5 -l 362 question/maeda.swf
```

提示位于字节 146708。在这段字节码里，关卡号小于 15 时跳过答案计算；达到第 15 关后，程序将 `xx` 设为 18，`aa` 设为 17，依次执行下面的算术，然后将 `xx` 拼在答案提示后面。

```python
xx, aa = 18, 17
xx *= 29 * aa
xx += 5423 + aa
xx *= 11
xx -= 77 * aa
print(xx)
```

本地计算得到 **156145**。

2026-12-01，新站判题通过。
