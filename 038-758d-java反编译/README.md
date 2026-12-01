---
id: 38
hexid: 758d
title: java反编译
source: https://qlcoder.app/task/758d
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 30
points: 55.56
scoring: 题页显示积分
author:
  name: 黄飞虎
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 我党 有关部门
  location: null
  note: 反编译出来的类，往往会比较凌乱，整理代码什么的是必须的！
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# java反编译

## 题面

***如果你还没有接触 java，可以暂时把这个task先放一放***

在工作中，我们往往会用到java。java是目前拥有最多的第三方库的语言，java也是开源社区氛围最浓厚的语言。
apache基金会下的[lucene](http://lucene.apache.org/)、[solr](http://lucene.apache.org/solr/)、[hadoop](http://hadoop.apache.org/docs/current/hadoop-project-dist/hadoop-hdfs/HdfsDesign.html)、[spark](http://spark.apache.org/)等等明星产品均有java编写。

在我的工作中，经常会用到第三方的java库来快速满足业务开发的需要,由于并不是每个jar包都会提供相应的源码让我更好的学习，往往会用到一些反编译工具。比较有名的java反编译工具比如[jd-gui](http://jd.benow.ca/)已经可以满足我大部分java方面反编译的诉求了。

这里有一个编译后的[java的class文件](question/Branches.class)，你也可以直接运行这个class类，本题的答案就是该文件运行的结果。
这段代码跑得实在太慢了，我真的没有耐心等到它跑完呢！！！

## 题解与验证

求编译后的 Java 类 [Branches.class](./question/Branches.class) 运行时打印的整数。该类从 `vq(390)` 开始，大量重复调用相同方法并传入相同参数。

在本目录安装有 Python 3 和 JDK 17 或更新版本的环境中运行 `python3 solve.py`。脚本用 `javap` 列出方法，再生成一个子类缓存每个「方法、参数」对应的结果。原始字节码仍负责计算每个首次出现的调用；Java 关键字形式的方法名沿用父类实现。

实测输出 **424293775424**，已通过网站判题。仓库还保留了当时反编译出的 `code/src/Branches.java`。
