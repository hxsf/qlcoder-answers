---
id: 50
hexid: 75b1
title: 以图搜图-2
source: https://qlcoder.app/task/75b1
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 32
points: 166.67
scoring: 题页显示积分
tree_snapshot_status: 只读
status_note: 存档技能树画作虚线。采集当天登录后的题页已提供提交入口。
author:
  name: 骆兆杰
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 美图秀秀 IOS Engineer
  location: null
  note: 我国有无数篇博士论文『一种关于sift算法的在xxx领域的改进/优化』....这些论文的所有影响因子的总和无限趋近于0.
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 以图搜图-2

## 题面

![题图](question/144898347791861.jpg)
大家可以想一下，以上左右两张图片，描述的本质是同一个商品，但是用[同图搜索-1](../032-757b-%E5%90%8C%E5%9B%BE%E6%90%9C%E7%B4%A2-1/README.md)的方法，是不会得到一个正确的结果的。因为两者的指纹会差得非常多。

[David Lowe](http://baike.baidu.com/view/8510039.htm)于1999年提出了sift，在deep learning出现前，sift 是最最最为有效的相似图片识别的方案。自1999年开始的10年间，由sift演化出来各种近似sift的asift，surf等等算法，均在学术界和工业界得到非常广泛的运用。

sift和以图搜图1的方法的本质不同在于，sift采用的是局部特征点检测比对的方式。因此，只要两张图片有部分内容一致，就可以识别出来啦~

目前关于sift的学习资料和demo，包括开源的源码都有很多。
在这里，我推荐几个比较精华的..相信以各位的聪明才智，看完之后就能做出了。

- [sift&asift演示demo,需翻墙](http://demo.ipol.im/demo/my_affine_sift/)
- [sift原理&教学](http://blog.csdn.net/zddblog/article/details/7521424)
- [sift wiki](https://en.wikipedia.org/wiki/Scale-invariant_feature_transform)
- [sift&opencv](http://docs.opencv.org/master/da/df5/tutorial_py_sift_intro.html)

这里有两个zip格式的压缩文件[sift1.zip](question/sift1.zip)和[sift2.zip](question/sift2.zip)，第2个压缩文件里含有30张图片，编号为1-30。 第1个压缩文件中含有5000张图片，编号为1-5000 。 [sift2.zip](question/sift2.zip)中的30张图片均有1张相似图藏在[sift1.zip](question/sift1.zip)中…请将这30张相似图找出来,本题答案为这30张相似图的编号的总和。

为了便于大家理解,请对应查看 两个压缩文件的第一张图1.jpg...
