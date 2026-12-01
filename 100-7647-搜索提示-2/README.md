---
id: 100
hexid: '7647'
title: 搜索提示-2
source: https://qlcoder.app/task/7647
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 42
points: 83.33
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 由于我常年在tmall写mr，python不是写得很好，求大家谅解。另外其实在tmall每个商品有上百个feature，由于这些涉及到公司核心的排序体系，题目中的feature以及数据都是random gen的。
statement_source: 现站题面
---

# 搜索提示-2

## 题面

为了支持用户更精准的查询，在天猫的搜索框下面，往往会有很多的筛选条件。
我们称之为条件查询。

当用户在前端选择好各种条件之后，我们将用户的选择转化成标准的布尔查询。

这个过程称之为: query-rewrite。

### query rewrite

query-rewrite模块主要负责对用户的查询做预处理。

举个例子，当一个资深用户的搜索语句为 "我想要一件黑色的羽<strong>容</strong>服"。注意这里的[羽容服]为错别字。

1. 先通过分词模块筛选掉无意义的量词，查询语句简化成`黑色 羽容服`。
2. 再通过别字纠正模块更正为羽绒服，查询语句更正为`黑色 羽绒服`。
3. 由于用户没有主动选择价格区间，根据用户之前的购买记录和购买力，发现该用户为土豪用户。而羽绒服的价格区间是300rmb-5000rmb，土豪用户就看到稍微偏贵的3000rmb-5000rmb。
4. 根据用户的购买记录，该用户的尺寸是大码，所以尺码是6。（XXL）
5. 根据用户往常的搜索记录，该用户喜欢店铺动态评分大于4.8的商家。

最终最终落到搜索服务器的时候，用户的条件已经变成了非常规范化的查询语句:

```
商品名称: *羽绒服*   //这里的*是通配符，代表商品名称中包含羽绒服的
颜色: black
price: [300000 TO 500000]//单位:分
size: 6
dsr: [4.8 TO *]     //店铺动态评分大于等于4.8的商户
```

### 搜索

商家上传的上亿商品，会预存在搜索服务器中。

搜索服务器会根据规范化的查询语句，返回该搜索条件命中的结果个数: 共xxx件相关商品。

搜索服务的主体单位是一个doc。在天猫的场景中，就是一个商品。

为了简化问题，对于一个商品来说，限定有如下一些feature：

- id: 商品id long
- price: 价格 int
- saleNum: 销量 int
- favNum: 收藏点赞数 int
- color: 主要颜色 text {红橙黄绿青蓝紫等等}
- size: 尺寸 1-7 分别代表{XS,S,M,L,XL,XXL,XXXL}
- itemNum: 库存 int
- created_at: 创建时间 long 时间戳表示
- dsr: 店铺动态评分 float 范围 2.0-5.0
- tag: 标签 text

一个规范化的查询条件，可以对于这些feature做一些限定。为了简化问题，本题中的查询条件只会用AND连接各个feature限定，不会出现OR或者NOT等复杂的带有优先级的查询。

举例（该例子为原生的solr语法，详细可以看query_gen产生的output）：

`(tag:*情侣* OR *双层领*) AND dsr:[3.0 TO 5.0] AND itemNum:[1000 TO *] AND saleNum:[5000 TO *] AND size:1`

代表标签中含有情侣或者双层领的，店铺动态评分在3.0到5.0的（包括3.0和5.0），库存数量大于等于1000，销量大于等于5000，并且size尺寸为XS的商品。

这里有一个python2.7版本的[item_gen.py](question/item_gen.py)，该文件会生成300w商品的数据文件，以csv的格式给出。

这里有一个python2.7版本的[query_gen.py](question/query_gen.py)，该文件会生成300w查询的条件。

对于每个查询条件，你需要知道它命中了多少个商品。

本题的答案为所有查询的结果的和。

---

这题可以自己写代码解决，但是代码中会有非常多的技巧性的东西，比如倒排索引，正排索引以及布尔查询的范围查询优化等等。

而搜索问题，真实场景其实比本题提供的query更复杂很多。

目前[apache solr](https://lucene.apache.org/solr/)作为世界上最好用最通用的企业级搜索应用，已经经过了数年的磨练和验证，在中国各大公司都有非常广泛的应用。你可以去solr官网仔细阅读教程，把solr搭建起来，然后把300w商品数据导入，根据solr的规范调通查询接口，然后泡杯咖啡，就可以坐等答案了。

为了便于大家check和查错，提供前5条查询条件和对应的结果数。

```
(tag:*拉链* OR tag:*其他*) AND created_at:[1400703171 TO 1442106921] AND dsr:[3.7 TO 4.6] AND saleNum:[8468 TO 20576]
12964

(tag:*纽扣* OR tag:*套头*) AND favNum:[20865 TO 31690] AND created_at:[1354541271 TO 1442674521] AND dsr:[3.2 TO 3.8]
4477

(tag:*其他* OR tag:*森系*) AND price:[9543 TO 19114] AND size:[2 TO 5] AND dsr:[2.4 TO 4.0]
13787

(tag:*宽松* OR tag:*新款*) AND itemNum:[649 TO 11879] AND created_at:[1349185821 TO 1402107621] AND saleNum:[6843 TO 32343]
12183

(tag:*聚酯纤维* OR tag:*OL*) AND saleNum:[8233 TO 21645] AND size:[6 TO 7] AND color:purple
2665
```
