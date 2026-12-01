---
id: 84
hexid: '7617'
title: 隐写术-1
source: https://qlcoder.app/task/7617
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 18
points: 45.45
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 目前我国的法律体系非常难以保护互联网方面的创作创新，大众点评合理利用技术手段维权的案例非常有借鉴的意义。
statement_source: 现站题面
---

# 隐写术-1

## 题面

隐写术

2012年 [大众点评](http://www.dianping.com/citylist)和食神摇摇是美食类点评的两家相互竞争的公司。

当时两家的同质化竞争达到了非常严峻的地步，食神摇摇开始大规模爬取大众点评的数据（主要是图片）。

具体的新闻可以看这里:
[食神vs大众](http://www.techweb.com.cn/internet/2012-09-07/1234573.shtml)。

当时大众点评并没有选择走中国的司法流程。（因为实在是太慢了，因为实在是太不专业了，因为实在很难有个实质性的结果。具体可参考快播的庭审）。

而是选择了向苹果公司提交相关抄袭证据，要求苹果公司下架食神的app。
其中至关重要的证据，就是[隐写术](https://zh.wikipedia.org/wiki/%E9%9A%90%E5%86%99%E6%9C%AF)，大众点评通过隐写术内嵌了公司的版权信息。
进而食神团队在爬虫爬取过程中没有发现，因此食神的app中的图片也大量的含有了大众点评的版权信息。进而被苹果公司下架2次。

隐写术，英文名:“Steganography”,相关科普知识可查阅[wiki](https://zh.wikipedia.org/wiki/%E9%9A%90%E5%86%99%E6%9C%AF)。

在这里我介绍1种最简单的隐写术:基于rgb分量的最低位的隐写术。

下面有一张lenna的图片:

![题图](question/145303100168558.png)

提取该图片的绿色分量

![题图](question/145303108817315.png)

取绿色分量的最低位，如果是1就设置图片为绿,是0设为黑。

![题图](question/145303123317121.png)

ok,你将看到隐藏的信息:"Steganography"。
大众点评正是利用了这些信息向苹果公司证明了图片的来源，最终保护了公司的利益。

这题的答案在该lenna图片的红色分量上。

## 题解与验证

最初的 Lenna 彩图同时保留了三个颜色分量。把红色分量取成 0 至 255 的整数，对 2 取余，用黑色表示 0、白色表示 1，就能显出文字。

在本题目录运行 ImageMagick。

```sh
magick question/145303100168558.png -channel R -separate +channel -depth 8 \
  -fx 'mod(round(u*255),2)' /tmp/ql084.png
```

从生成的黑白图中央读出 **Trithemius**，首字母为大写 T。

2026-12-01，新站判题通过。
