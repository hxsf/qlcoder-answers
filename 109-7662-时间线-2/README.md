---
id: 109
hexid: '7662'
title: 时间线-2
source: https://qlcoder.app/task/7662
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 110
points: 111.11
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 时间线是一个社交网站最重要的组件，维护好时间线的难度是非常高的，新浪微博发展的这几年，对于时间线模块重构了4次。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 时间线-2

## 题面

### 时间线

[300字新浪微博的介绍.txt，等待作者上传]

---

在新浪微博的社交网络中，关注是主要的功能。关注是单向的，当你关注了某人，你可以第一时间收到他微博。

新浪第一大v姚晨甚至有7900w的粉丝。意味着当她发表了1条微博之后，接着这7900w用户登陆的时候都需要收到该条内容。是一个非常具有挑战性的工作。

每个用户的动态，由他关注的所有的人产生的微博按时间的倒序组合而成。我们称这个页面为：时间线（timeline），内容以时间为顺序聚合。

维护每个用户的时间线是一项非常有挑战的工作。

当一个大v发表了一条微博，可能影响了上千万个用户的时间线内容。

ok，这里让我们来模拟一下新浪微博的社交网络。

---

在数字王国中，共有1000w个居民，他们的编号分别为1-1000w。数字王国也有一个新浪微博，数字之间的粉丝关系如下 :

- 1是国王，他关注所有数字，也被所有数字关注。
- 每个数字关注它自己的因数。（举例：12关注2,3,4,6）
- **素数作为一种很神圣的数字，被所有小于他的数关注。（举例：7被1，2，3，4，5，6关注）,这是和上一题唯一的区别**

接下来有一个文件，总共1000w行，是数字王国的新浪微博的操作的历史记录。这里提供该文件的python2.7版本的[gen.py](question/145813004658861.py)
每行代表一个数字在微博上的行为，行为分2种，发微博和浏览自己时间线，具体格式如下：

- p 33 hello //代表数字33发表了1条微博，内容为hello
- v 44 //代表数字44看了自己的时间线

对于每个v行为，你需要返回该数字所看到的内容。

举例

```
p 2 hello     //素数2发表了1条内容为hello的微博
p 2 iloveyou
p 2 heyjuice
v 10          //数字10查看了自己的时间线，由于10关注了2，因此他看到了这3条微博 heyjuice-iloveyou-hello,按时间的倒序陈列
p 2 yoyoyo   
p 5 checknow
v 10          //数字10再次查看了自己的时间线，看到了 checknow-yoyoyo
v 6           //数字6查看了自己的时间线，由于6关注了2，看到了 yoyoyo-heyjuice-iloveyou-hello
```

对于每个v，你需要记录它的md5值。

因此最终的output是`md5("heyjuice-iloveyou-hello")-md5("checknow-yoyoyo")-md5("yoyoyo-heyjuice-iloveyou-hello")="565ba1cd2fc85e4bcbaa7259d2ac677a-4b5408642c9fe94eb110dc93ae1a7278-bd9240c114284ac3510774f042094ce6"`

本题的答案为output的md5（小写32位）。
