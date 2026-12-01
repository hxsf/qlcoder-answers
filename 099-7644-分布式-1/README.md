---
id: 99
hexid: '7644'
title: 分布式-1
source: https://qlcoder.app/task/7644
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 21
points: 111.11
scoring: 题页显示积分
author:
  name: mickeyandkaka
  avatar: ../assets/avatars/avatar-mickeyandkaka.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-mickeyandkaka.jpg
  role: 今日头条
  location: null
  note: 我们公司最近刚搬到高大上的中航广场，有三餐，健身，住房补贴等等实用福利；我们正处于高速发展期，缺大量有实力的有志之士加入，有了你的加入，下一个BAT或许就是我们。还在等什么呢？希望内推的各位，请把你们的邮件发送给 〔邮箱已隐去〕 请在标题注明内推+姓名并附上您的简历。
statement_source: 现站题面
---

# 分布式-1

## 题面

大型网站的负荷往往超过单机的瓶颈，需要多台机器分担压力。

广告一波:

"今日头条"是一款基于数据挖掘的推荐引擎产品，是国内移动互联网领域成长最快的产品服务之一。“今日头条”第一个版本于2012年8月上线，截至2016年2月，“今日头条”已经在为超过4亿的忠诚用户服务，每天有超过4000万的用户在头条上找到让他们了解世界、启发思考、开怀一笑的信息，并活跃地参与互动。

“今日头条”的团队是一支拥有丰富创业及成熟公司经验的靠谱团队，聚集了来自一流学校和一流公司的顶尖人才，在推荐引擎、机器学习等技术领域拥有与世界级公司接轨的能力。公司正处于高速发展期，2014年6月，今日头条获得C轮1亿美元的融资。

具体详见: <http://toutiao.com/about/>

---

每晚下班高峰同时有3000w用户在使用今日头条的app。

平均每秒100w用户的请求。

由于单机只能承受3000用户/秒的访问，今日头条至少需要300台机器才能让每个用户都能看到他们想要获取的资讯。

今天的问题:

`如何把每秒100w用户的请求均分到300台机器呢？`

ok，我们采用经典的lvs负载均衡架构:

![题图](question/145641011469014.jpg)

1. 用户访问server0索要服务器列表。
2. 由server0上维护着300台服务器的ip。
3. 当一个用户请求过来，server0从300台机器的列表中随机一台机器，由该机器去执行该用户的阅读请求，根据高大上的个性化推荐算法算出用户想看的文章列表。再把运算完的列表结果返回给server0。
4. server0返回给用户。

server0不消耗cpu，只作为任务分发和结果页面取回。300台机器满负荷不偷懒的运算工作。

食年:『ok！完美解决问题！当当当！！lvs叼炸天！！lvs是阿里巴巴的章文嵩教授写的，仰慕一波。』

小白鼠:『但是，你以为图片上的server0是兄贵机么，假设每个用户拿到的html页面是500KB，100w个用户在同一秒请求的话，总的html页面的大小是500kb\*100w=500000000KB=500GB！！！

server0:『老子确实不怎么用cpu，但是带宽吃不消啊。。现在虽然流行千兆网卡。。。但是。。500GB/s你在逗我么？！』

小白鼠:『你以为server0是兄贵机器么！能同时传递100w用户的数据，带宽早被占满啦！！！』

ok，我们换1个架构:

![题图](question/145641014088178.jpg)

把ip列表写死在用户的app里，当用户打开今日头条的app，随机这300个ip中的1个，然后不就ok了，连lvs都节约了。。。

但是，运维组的那帮实在太可恶了。

今日头条路人工程师A：『喂喂，你赶紧更新个ios版本，我们加了2台机器，300台变成302台啦。。』

今日头条路人工程师B：『那个。。有台机器坏掉了，你把那个ip下掉，赶紧发给苹果公司审核』

今日头条路人工程师C：『有台机器我更新了下cpu，他现在的负载1台顶2台，你改下随机的逻辑，让它被用户选中的概率从1/300变成1/150！』

要死要死。。ip列表写死在用户的app里简直是作死。

于是我们这么闹:

![题图](question/145641016015761.jpg)

独立出1台机器（server0），作为配置中心（config server），存储着ip列表和机器的权重等内容，当用户打开今日头条的app：

1. 用户向server0要1个可用的服务器ip。
2. server0从配置列表中返回某个可用的服务器的ip。
3. 用户直接把请求发送到该服务器。
4. 该服务器经过运算直接把推荐列表返回给用户。

运维工程师维护机器:

1. 当上线机器的时候向config server发起请求告知上线新机器。
2. config server不断向每台服务器发起心跳请求，当服务器没响应自动从列表中删除并报警。

ok，你看到了，configserver还是需要很多功能的。

- 当新加了机器，能告知并投入生产坏境响应用户的请求。
- 当机器故障能检测并及时下线。
- 更改机器的配置信息等等。

小白鼠：『咦，乍看之下感觉是个分布式系统都需要用到啊。。』

食年：『对对对没错没错configserver是每个分布式系统所必须的。』

小白鼠：『等等。。。但是configserver挂了岂不都挂了。。如果server0一不小心cpu烧了，今日头条岂不就挂了？』

食年：『对啊对啊，所以configserver本身也是分布式的集群。』

好好好，来看看现在的架构，架构4:

![题图](question/145641080130757.jpg)

食年：『你看，config-server也被集群化了。。。』

小白鼠：『但是一旦被集群化了，就会有很多问题啊，master-slave数据怎么同步呢？config-server中某台机器挂掉了怎么办呢？』

食年：『对嘛对嘛，所以写个config-server也是很麻烦的嘛！！！你以为配置中心这么好写的啊』

小白鼠：『好好好，让我看看hadoop的配置中心怎么写的？』

食年：『hadoop啊，它们用的是zookeeper』

小白鼠：『好好好，我再看看spark的配置中心怎么写的？』

食年：『spark啊，它们项目组太烂了。。也直接用了zookeeper』

小白鼠：『那solr项目组和kafka项目组，还有hbase项目组呢，不会也用zookeeper吧』

食年：『是啊是啊都是一帮不愿意自己造轮子的，用的都是zookeeper！』

小白鼠：『妈蛋，那我们还用考虑么，也用zookeeper啊』

今日头条工程师：『对啊对啊，今日头条用的就是zookeeper啊！』

---

话锋一转。。。ZooKeeper是一个分布式的，开放源码的分布式应用程序协调服务，是Google的Chubby一个开源的实现，是Hadoop和Hbase的重要组件。它是一个为分布式应用提供一致性服务的软件，提供的功能包括：配置维护、域名服务、分布式同步、组服务等。

zookeeper是目前全世界最最最流行的分布式协调组件，没有之一。

目前千里码数千万（虚词，其实是3台）服务器的协同工作，用的也是zookeeper。

okok，这里是[zookeeper的官网](https://zookeeper.apache.org/)，里面有zookeeper的教程，目前qlcoder在服务器168.144.250.19上部署了zookeeper，版本号：3.9，对外的端口是2181。当你用zookeeper的client连上之后，查看/qlcoder/zookeeper节点，就能看到本题的答案了。

## 题解与验证

题面用配置中心说明服务发现，要求连接其公开的 ZooKeeper 实例，读取指定节点 `/qlcoder/zookeeper` 的内容。[question](question/) 保存题面配图。

用只读的 `get` 操作复现，查询地址与端口来自当前题面。

```sh
python3 -m venv .venv
.venv/bin/python -m pip --disable-pip-version-check --no-cache-dir install kazoo==2.10.0
.venv/bin/python - <<'PYTHON'
from kazoo.client import KazooClient

zk = KazooClient(hosts="168.144.250.19:2181", read_only=True)
try:
    zk.start(timeout=8)
    data, _ = zk.get("/qlcoder/zookeeper")
    print(data.decode())
finally:
    zk.stop()
    zk.close()
PYTHON
```

实测节点返回 `toutiao.com`，已在新站账户的通关记录中确认。[index.js](index.js) 是历史的本地 ZooKeeper 示例，会向 `localhost:2181` 创建临时顺序节点。
