---
id: 74
hexid: 75f9
title: 函数式编程-1
source: https://qlcoder.app/task/75f9
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 1
points: 29.41
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 图片中的人物，是写lisp的大神，田春冰河，人称伞哥。对国内lisp社区做出了巨大的贡献。因此千里码找了伞哥最帅的照片一张，希望帮伞哥求得一段新的姻(ji)缘(qing)。
statement_source: 现站题面
---

# 函数式编程-1

## 题面

### 函数式编程

诞生50多年之后，函数式编程（functional programming）开始获得越来越多的关注。

不仅最古老的函数式语言Lisp重获青春，而且新的函数式语言层出不穷，比如Erlang、clojure、Scala、F#等等。目前最当红的Python、Ruby、Javascript，对函数式编程的支持都很强，就连老牌的面向对象的Java、面向过程的PHP，都忙不迭地加入对匿名函数的支持。越来越多的迹象表明，函数式编程已经不再是学术界的最爱，开始大踏步地在业界投入实用。

- 目前国内主流大公司均引入了函数式编程语言作为重要环节的开发语言。
- java8也开始支持匿名函数和Lambda表达式。
- java虚拟机下的函数式语言clojure写的实时计算框架[storm](http://storm.apache.org/)被apache收编，是实时计算方面的明星项目。
- 轻量级的分布式框架[akka](http://akka.io/)由scala编写。
- 大名鼎鼎的[spark](http://spark.apache.org)！！！也是由scala编写。

随着大数据时代以及多核时代的到来，函数式语言的无副作用和优雅的编程范式必然会越来越受到重视。

这里有一篇比较好的阮一峰老师介绍[函数式编程的入门文章](http://www.ruanyifeng.com/blog/2012/04/functional_programming.html)。

大名鼎鼎的[SICP](http://book.douban.com/subject/1148282/?from=tag_all),采用了scheme作为其示例代码。

下面是一段lisp系的代码，这题的答案是这段代码的结果。

```
(define (gao n)
(do ((d (do ((i (- n 1) (- i 1))
(d '() (cons i d)))
((< i 0) d))
(append (cddr d) (list (car d)))))
((null? (cdr d)) (car d))))
(display (gao 987654321))
```
