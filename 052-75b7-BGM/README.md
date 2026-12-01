---
id: 52
hexid: 75b7
title: BGM
source: https://qlcoder.app/task/75b7
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 2
points: 100
scoring: 题页显示积分
author:
  name: 苏捷
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 优酷 flash开发工程师
  location: 北京市|海淀
  note: 这题的bgm听着好熟悉，就是想不起来出自哪里呢...
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# BGM

## 题面

优酷以 "快者为王"为产品理念，凭借"快速播放，快速发布，快速搜索"的产品特性，充分满足用户日益增长的互动需求及多元化视频体验，现已成为中国互联网领域最具影响力、最受用户喜爱的视频媒体之一。

优酷评论中最多最多的，就是 求背景音乐！！！
很多时候，在各种宣传片，小视频中经常听到自己喜欢的歌曲。但是呢，不知道这首歌叫什么…

这里有[一段mp3](question/mix.mp3)，我想知道里面所有的歌曲名，作者以及专辑&发行年份。
这题的答案是这些歌曲所在的专辑的发行年份之和。
例:如果mp3只包含1990年发行的两首歌，那么答案就是3980。

[题页配音](https://qlcoder.app/uploads/hot.mp3)

### 资源存档说明

- hot.mp3 · 原地址返回 HTTP 404

## 题解与验证

附件 `question/mix.mp3` 是连续剪辑的串烧，时长 68.575 秒。ID3 标签将歌手写作 `Duke Box`，年份只写了 `Many`。用 FFmpeg 逐段解码为 44.1 kHz 单声道 PCM，将几秒长的片段循环到约 10 秒。用 ShazamIO 在本机生成声学指纹，只将指纹交给曲库匹配，再按曲名、表演者查证专辑发行资料。下表第一列是实际识别所取的时间窗口，个别窗口会跨越剪辑点。[原千里码解题者的循环识曲记录](https://github.com/L1nwatch/qlcoder/blob/d80ab003c09b1a52fd1ae17dbfd37bbfb02410e7/README.md#L56)

在本题目录运行以下命令即可复听第二段。截取结果写入临时目录，原附件保留不动。

```sh
ffmpeg -v error -y -ss 2.66 -t 3.48 -i question/mix.mp3 /tmp/ql052-freddies-dead.wav
ffplay -nodisp -autoexit /tmp/ql052-freddies-dead.wav
```

| 取样时间（秒） | 曲名 | 演唱或演奏者 | 原始专辑 | 年份及来源 |
| --- | --- | --- | --- | --- |
| 0–2.66 | When Doves Cry | Prince & The Revolution | Purple Rain | [1984](https://discography.prince.com/albums/purple-rain) |
| 2.66–6.14 | Freddie's Dead | Curtis Mayfield | Super Fly | [1972](https://media.rhino.com/press-release/super-fly) |
| 6.2–9.3 | Sugar, Sugar | The Archies | Everything's Archie | [1969](https://music.apple.com/us/album/everythings-archie/1412838346) |
| 9.4–12.6 | Help! | The Beatles | Help! | [1965](https://www.thebeatles.com/help-0) |
| 12.6–16 | Disco Inferno | The Trammps | Disco Inferno | [1976](https://www.rhino.com/article/december-1976-the-trammps-ignite-disco-inferno) |
| 15.3–17.6 | Come On Eileen | Dexys Midnight Runners | Too-Rye-Ay | [1982](https://music.apple.com/us/album/too-rye-ay/1490913660) |
| 17.7–20.9 | La Isla Bonita | Madonna | True Blue | [1986](https://www.madonna.com/products/true-blue) |
| 22.7–24.9 | Time of the Season | The Zombies | Odessey and Oracle | [1968](https://www.thezombiesmusic.com/albums) |
| 24.95–28.4 | Hard to Say I'm Sorry | Chicago | Chicago 16 | [1982](https://chicagotheband.com/js_albums/chicago-16/) |
| 28.43–31.7 | Good Vibrations | The Beach Boys | Smiley Smile | [1967](https://thebeachboys.com/blogs/news/good-vibrations-turns-60) |
| 31.8–35.1 | Crimson and Clover | Tommy James & The Shondells | Crimson & Clover | [1968](https://music.apple.com/us/album/crimson-clover/59412520) |
| 35.2–38.45 | My Sweet Lord | George Harrison | All Things Must Pass | [1970](https://www.georgeharrison.com/releases/all-things-must-pass/) |
| 38.5–42 | Copacabana (At the Copa) | Barry Manilow | Even Now | [1978](https://music.apple.com/us/song/177408447) |
| 42–45.5 | He's the Greatest Dancer | Sister Sledge | We Are Family | [1979](https://music.apple.com/us/album/we-are-family/1691509912) |
| 45.5–49.64 | Livin' Thing | Electric Light Orchestra | A New World Record | [1976](https://www.jefflynneselo.com/music) |
| 49.7–52.95 | Love Theme from "Romeo and Juliet" | Henry Mancini | A Warm Shade of Ivory | [1969](https://classical.music.apple.com/us/album/1483125186) |
| 53.3–56.5 | Fame | David Bowie | Young Americans | [1975](https://www.davidbowie.com/young-americans) |
| 56.6–60.95 | Killing Me Softly With His Song | Roberta Flack | Killing Me Softly | [1973](https://media.rhino.com/press-release/her-songs-atlantic-albums-1969-1978) |
| 61.15–64.85 | Take a Chance on Me | ABBA | ABBA: The Album | [1977](https://abbasite.com/articles/40th-anniversary-of-abba-the-album/) |
| 65.3–68 | Ain't No Sunshine | Bill Withers | Just As I Am | [1971](https://billwithers.com/discography/albums/just-as-i-am/) |

识曲平台可能给出精选集或再版的年份。例如《Freddie’s Dead》的结果显示 2007 年，厂牌记录确认《Super Fly》原声专辑发行于 1972 年。《Good Vibrations》于 1966 年作为单曲发行，次年收入《Smiley Smile》。Madonna 的片段匹配到《The Immaculate Collection》中的混音版本，原专辑《True Blue》的官方试听与题内 18.6–20.2 秒有多个连续片段对齐，表中据此取 1986 年。[《True Blue》录音试听](https://music.apple.com/us/song/80815277) · [混音版本](https://www.shazam.com/track/223527/la-isla-bonita-remix) · [Madonna 官方精选集曲目](https://www.madonna.com/products/the-immaculate-collection)

末段的指纹返回 The Missionarie 的《Wifey》。另取 Bill Withers 的《Ain’t No Sunshine》官方试听，将题内 65.3–68 秒与试听约 18.4 秒处作连续短窗比较，低频相关系数约 0.52–0.70，时间位置一致。该录音对应的《Just As I Am》首发于 1971 年。[官方试听](https://music.apple.com/us/song/685716373) · [歌手官网的原版唱片记录](https://billwithers.com/discography/albums/just-as-i-am/)

按表中 20 张原始专辑的年份相加，合计 **39487**。

2026-12-01，在新站提交 `39487`，收到「恭喜你,答案正确」。
