---
id: 91
hexid: 762c
title: 语音识别-1
source: https://qlcoder.app/task/762c
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 52
points: 100
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 哪怕是音盲，也是可以通过专业的工具和频谱分析胜任音频处理方面的工程师的！
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 语音识别-1

## 题面

![题图](question/145424670019774.jpg)
音频是个专业术语，人类能够听到的所有声音都称之为音频，它可能包括噪音等。声音被录制下来以后，无论是说话声、歌声、乐器都可以通过数字音乐软件处理，或是把它制作成CD，这时候所有的声音没有改变，因为CD本来就是音频文件的一种类型。而音频只是储存在计算机里的声音。如果有计算机再加上相应的音频卡——就是我们经常说的声卡，我们可以把所有的声音录制下来，声音的声学特性如音的高低等都可以用计算机硬盘文件的方式储存下来。反过来，我们也可以把储存下来的音频文件用一定的音频程序播放，还原以前录下的声音。

声音的本质是物体不同频率的震动,以波的形式在介质中传播。

根据震动频率的不同,分了很多声高。
比如中央C(钢琴中间的do)的频率约为262Hz，每高一个八度，频率翻倍。一般用cdefgab来表示do re mi fa sol la si。

[这个mp3文件](question/145425353234642.mp3),由钢琴依次弹奏了12个音高。当你能清晰的分辨它所用到的音高,你就能知道这题的答案了。
答案是由12个小写字母组成(cdefgab中的一个)。

## 题解与验证

用 FFmpeg 将音频解码为 8 kHz 单声道采样。12 个音的起音间隔约 0.8 秒，从每次起音后 0.22 秒处取 0.25 秒，避开起音瞬态。钢琴的泛音有时比基频更响，用自相关找重复周期可以减少把泛音误判成另一个音名的情况。

在每段的周期候选中取接近最大相关值的第一个局部峰，换算频率后以 A4 = 440 Hz 映射到最近半音，并忽略八度。在本目录运行：

```sh
python3 solve.py
```

输出为 **feedabadbeef**，对应 `f e e d a b a d b e e f`。

2026-12-01，新站判题通过。
