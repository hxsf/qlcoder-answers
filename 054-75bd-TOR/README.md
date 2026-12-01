---
id: 54
hexid: 75bd
title: TOR
source: https://qlcoder.app/task/75bd
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 46
points: 125
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 当然TOR也不是绝对安全的，切记不要干坏事哦，丝绸之路的老大正在蹲大牢呢。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# TOR

## 题面

网络隐私和网络安全会越来越重要。
从笔者自身角度出发:

- 笔者不希望自己在网络上的行为被监视。
  - 曾经由于工作原因，笔者所在team要做一个关于商品的需求分析，其中笔者负责爬取淘宝成人用品销量top的店铺和商品。因为爬取量不大，我就没有挂在服务器上，直接用自己的电脑跑了。结果，之后笔者访问各种网站，周围的广告不是充气娃娃就是震动棒= =！无意被同事和朋友看到，都要解释一番。『你不用解释了！』
- 笔者不希望被查水表&被人肉被网络暴力。
  - qlcoder目前rank top10的某个神犇因为被查水表…而…
- 作为一个民主自由的国家，笔者有权保护的隐私。

如何使自己的行为在网络上完全匿名化呢？
找代理ip是不够的。我们需要的是[TOR](https://www.torproject.org/index.html.en)！

TOR是一个完全匿名的网络。如果有兴趣的话可以查阅[TOR官网](https://www.torproject.org/about/overview.html.en)的介绍。

1995年， 美国海军研究实验室的科学家开始开发一种匿名技术， 可以避免人们的行迹在Internet上被追踪到。 他们把这个技术叫做“洋葱路由”。 “洋葱路由”利用P2P网络， 把网络流量随机的通过P2P的节点进行转发， 这样可以掩盖源地址与目标地址的路径， 使得在Internet上难以确定使用者的身份和地址。 这就好像你送一封匿名信， 不是自己送或者通过邮差送， 而是大街上随便找一个不认识的人让他帮你送。 这样收信方就很难往回找到你。

这里我简单的介绍下TOR是如何保护用户的隐私的。

支持TOR的用户会变成一个非常庞大的匿名集群，
当Alice想要和bob的服务器发生网络交互，TOR会随机的选择集群中的三个节点进行中间跳转。（如下图）

![题图](question/144965441742982.png)

当Alice想要和Jane交互时，TOR又会随机的选取3个节点进行中间跳转。

![题图](question/144965453686475.png)

同时，这些跳转（图片中的绿色连线）都是加密的，因此，整个访问链路是非常难以反向追溯的。

eff曾发[文章](https://www.eff.org/deeplinks/2014/06/why-you-should-use-tor)呼吁每个人都应该使用TOR。这里，笔者推荐大家使用[torBrowser](https://www.google.co.id/url?sa=t&rct=j&q=&esrc=s&source=web&cd=1&cad=rja&uact=8&ved=0ahUKEwi43bz5wc7JAhUUkY4KHStmABAQFggaMAA&url=https%3A%2F%2Fwww.torproject.org%2Fprojects%2Ftorbrowser.html.en&usg=AFQjCNE2peoTRVhWzhSyDE84lPxexPimOg&bvm=bv.109332125,d.c2E)浏览器。

千里码在 TOR 网络里也开了一个站点：<http://xmmpsdbj5csjj3ge4rg5su5o2gyc3jl6ayao4ahfkw374varvgs2lfqd.onion/>（只有Tor才能正常访问该链接），这题的答案就写在那个页面上。
