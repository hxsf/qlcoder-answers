---
id: 93
hexid: '7632'
title: Reconnaissance
source: https://qlcoder.app/task/7632
archived_on: '2026-12-01'
sources:
- https://web.archive.org/web/20160531081625/http://www.qlcoder.com:80/task/7632
- https://github.com/StdioA/qlcoder/blob/master/skill-tree.jpg
availability: 历史题面
solution_status: 未解决
prerequisites:
- 46
points: 12.5
scoring: 旧站快照
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://web.archive.org/web/20160614100235id_/http://www.qlcoder.com/system/App/User/avatars/000/000/055/thumb/neworeo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 老司机Sayalic的成长历程清晰可见...
statement_source: 旧站题面快照
points_as_of: '2016-05-31'
---

# Reconnaissance

## 题面

最近[e租宝](http://baike.baidu.com/link?url=i9ab2doG7U1ZYxI_2OcoJ3Xt-htyUFkkbF3dgXPp7cz6iHKXxkk3W_hWzFdRu3D6ckYVc9OAdAcMMb8VXAUlBWpEDh5zpnOQnarScfkuDDW)爆出非法集资500多亿,待收总额703亿…受害的投资人总数90.95万.

[原题插图](http://121.201.63.168/uploads/145441161159153.png)

笔者身边也有几个可怜的被e租宝坑害的coder。然而笔者却没有上当。

事情是这样的，笔者去年下半年有点闲钱，准备买车。苦于杭州一直摇号摇不到。
就准备把钱买理财产品啦~
网上的各种p2p平台上的投资回报率比银行高不知道哪里去了。
比如e租宝，号称年化收益14.6%…要知道余额宝只要3%啊…!

于是笔者开始人肉了e租宝是否靠谱。
大约总共花了1个小时...
只需要通过简单的搜索…
就能知道e租宝所属钰诚集团。

然后可以查到所有在e租宝上出租和承租的公司的信息。
具体详见[钰诚集团怎么样](https://www.zhihu.com/question/29921698)。

跟知乎上的搜索过程非常类似。

<font color="red">只需要1个小时的时间，就可以判断出e租宝是个不靠谱的公司了。1个小时，避免了几十万的损失..
笔者人肉了上面的6家招标的公司，基本都是皮包公司，于是决定继续把钱放余额宝。。。</font>

ok，介绍到这里。

---

Reconnaissance，就是通过某实体在网上暴露出来的各种信息，来分析和判断该实体在现实世界中的情况。
好好的利用搜索引擎，你能得到非常多有用的信息避免错误的决策。

好了，我有个漂亮的女同事，自从在qlcoder上看到了[Sayalic写的学习资料](http://www.qlcoder.com/q/764d#a881)就喜欢得不行。想找你帮忙分析分析，Sayalic是不是一个值得托付终身的人。这题的答案是Sayalic的个人资料,包括姓名、手机号、qq号、以及是否值得托付终身("yes" or "no"),以json的形式提交。格式举例:{"name":"xxxx","tel":"xxxx","qq":"xxxx","marry him":"xxxx"}

## 存档说明

正文及作者注取自 2016-05-31 的旧站快照。首段后的原图未能取得，上方保留了快照中的图片地址。

## 题解与验证

此题在旧站技能树中的名称是 **Reconnaissance**。复活站当前题面返回 404。据本仓库维护者说明，这些线索是主办方特意留给这道题的数据。目录保留原始笔记和脚本，历史答案未验证。

[旧站技能树截图](https://github.com/StdioA/qlcoder/blob/master/skill-tree.jpg)
