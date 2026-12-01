---
id: 114
hexid: '7671'
title: MySQL-分表分页
source: https://qlcoder.app/task/7671
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 99
points: 125
scoring: 题页显示积分
tree_snapshot_status: 只读
status_note: 存档技能树画作虚线。采集当天登录后的题页已提供提交入口。
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 一步一步走向分布式的mysql...
statement_source: 现站题面
---

# MySQL-分表分页

## 题面

### mysql-分表分页

mysql是目前用得比较广泛的数据库，广泛到我不想做过多的介绍。

一个电商网站往往也会用mysql作为数据库存储。

当插入的数据量大到一定程度，mysql的查询就会变得非常慢，还有一个更严重的问题是，当需要添加一列的时候，mysql会锁表，期间所有的读写操作只能等待。

因此一个比较常规的解决方案是mysql水平分表。

考虑以下这张最基本的商品表，仅有2个字段，商品id(id)和商品收藏数(favs)。

![题图](question/145925347429059.jpg)

当电商网站上的商品数量越来越多，一个比较简单的分表策略就是把items拆分成10张表，\
分别为items0~items9。

id%10=0的商品放在items0这张表。\
id%10=1的商品放在items1这张表。\
…\
id%10=9的商品放在items9这张表。

这样可以解决数据量不断增大的问题，但是随之带来的插入和查询方面的编程复杂度也会上升很多呢。

#### 查询1

分表前的查询语句:

```
//查询id=5的商品
select * from items where id=5;
```

这条由于where条件的限定，所以可以直接定位到该数据在第6张表item5。

分表后的查询语句:

```
select * from items5 where id=5;
```

#### 查询2

分表前的查询语句:

```
//查询收藏数小于10000的商品
select * from items where favs<10000;
```

由于分表字段是id，因此当where条件和id无关，必须同时遍历10张表。

分表后的查询语句

```
select count(*) from items0 where favs<10000;
select count(*) from items1 where favs<10000;
...
select count(*) from items9 where favs<10000;

//接下来代码聚合这10条查询结果。。
```

由此可知，当分表之后，mysql查询重写是个非常艰难和复杂的工作。

#### 分页

电商网站往往有一个商品列表页，并按某种排序逻辑排序。

假设每页陈列20个商品，按人气排序，人气最高的商品放在最前面。

那么第1页的20个商品的查询语句如下:

```
select * from items order by favs desc limit 0,20;
```

第2页的查询语句如下:

```
select * from items order by favs desc limit 20,20;
```

目前共有100w个items，由于预测到未来商品数据会非常巨大，架构师早早的分成了10张表。\
分别为item0~item9。

这题的答案是第23333页的20个商品的收藏数总和。

为了便于简单实现分页分表查表逻辑,提供1个mysql的[查询接口](https://qlcoder.app/train/mysql?table=5&a=100&b=30)。有三个参数，返回数据是标准的json格式。

```
https://qlcoder.app/train/mysql?table=5&a=100&b=30

代表sql语句 select * from items5 order by favs desc limit 100,30
```

查询接口要登录后才能用（写脚本的话带上浏览器里的 cookie），每人每天能查 1000 次，北京时间 0 点恢复。
