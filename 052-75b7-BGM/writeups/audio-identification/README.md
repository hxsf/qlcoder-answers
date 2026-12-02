# 从串烧录音查到 20 张原始专辑

附件 [mix.mp3](../../question/mix.mp3) 是连续剪辑的串烧，时长 68.575 秒。ID3 标签将歌手写作 `Duke Box`，年份只写了 `Many`。用 FFmpeg 逐段解码为 44.1 kHz 单声道 PCM，将几秒长的片段循环到约 10 秒。用 ShazamIO 在本机生成声学指纹，只将指纹交给曲库匹配，再按曲名、表演者查证专辑发行资料。个别取样窗口会跨越剪辑点。[原千里码解题者的循环识曲记录](https://github.com/L1nwatch/qlcoder/blob/d80ab003c09b1a52fd1ae17dbfd37bbfb02410e7/README.md#L56)

在题目根目录运行以下命令即可复听第二段。截取结果写入临时目录，原附件保留不动。

```sh
ffmpeg -v error -y -ss 2.66 -t 3.48 -i question/mix.mp3 /tmp/ql052-freddies-dead.wav
ffplay -nodisp -autoexit /tmp/ql052-freddies-dead.wav
```

[查看 20 段录音的取样窗口、曲名与年份来源](track-list.md)

识曲平台可能给出精选集或再版的年份。例如《Freddie’s Dead》的结果显示 2007 年，厂牌记录确认《Super Fly》原声专辑发行于 1972 年。《Good Vibrations》于 1966 年作为单曲发行，次年收入《Smiley Smile》。Madonna 的片段匹配到《The Immaculate Collection》中的混音版本，原专辑《True Blue》的官方试听与题内 18.6–20.2 秒有多个连续片段对齐，表中据此取 1986 年。[《True Blue》录音试听](https://music.apple.com/us/song/80815277) · [混音版本](https://www.shazam.com/track/223527/la-isla-bonita-remix) · [Madonna 官方精选集曲目](https://www.madonna.com/products/the-immaculate-collection)

末段的指纹返回 The Missionarie 的《Wifey》。另取 Bill Withers 的《Ain’t No Sunshine》官方试听，将题内 65.3–68 秒与试听约 18.4 秒处作连续短窗比较，低频相关系数约 0.52–0.70，时间位置一致。该录音对应的《Just As I Am》首发于 1971 年。[官方试听](https://music.apple.com/us/song/685716373) · [歌手官网的原版唱片记录](https://billwithers.com/discography/albums/just-as-i-am/)

按表中 20 张原始专辑的年份相加，合计 **39487**。

2026-12-01，在新站提交 `39487`，收到「恭喜你,答案正确」。
