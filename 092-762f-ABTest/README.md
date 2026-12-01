---
id: 92
hexid: 762f
title: ABTest
source: https://qlcoder.app/task/762f
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 7
points: 50
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 一个健全的实时的abtest体系能在1天内解决产品经理之间的碰撞,能快速的衡量运营和推广的工作效果。也能更好提高算法优化团队的迭代速度。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# ABTest

## 题面

在一个网站或者app的迭代过程中,经常会出现以下问题:

- 按钮到底是黄色好还是红色好?(什么颜色的按钮点击率更高)?
- 按钮上的文案是『去看看』还是『我要购买』更能吸引用户?
- angelababy和杨幂哪位出现在首焦广告上能达到最高的转化?

种种问题,都可以用ABTest解决！

举个例子:

![题图](question/145432551838636.png)

贝贝网目前每天有100w用户访问。
让50%的用户看到A方案的页面。
让剩下的50%的用户看到B方案的页面。

然后分别统计两边的流量和成交额，最终通过对比统计数据，就能得出哪边的方案更优秀啦！

一般而言，对于pc端，我们会在每个用户的cookie中种入一个uuid。
由于uuid是纯随机的16进制，
最简单的方式，就可以根据uuid的第一位，将所有用户分为16份。如果总共有160w用户，那么每份流量下就有10w用户。这样，就可以同时测试16种方案，最终统计这16份流量下的核心数据，便可以从中选出最优的方案了。

对于移动端，情况也是类似，不过移动端我们往往不需要为每个用户生成一个uuid，直接根据用户的手机设备号分组即可。

对于这道题考什么，qlcoder官方审题小组非常之纠结，于是决定根据用户的cookie中的uuid的第1位分成16个问题...
好啦，这里有一个[页面](https://qlcoder.app/train/abtest),您的问题就在里面。

## 实际展示的分组题面

2026-12-01，通过题面链接访问时，页面展示了以下题目。其他分组可能看到不同内容。[练习入口](https://qlcoder.app/train/abtest)

> 请证明庞加莱猜想并将证明的论文发给管理员,等官方审核证明正确后此题设置通过
