---
id: 2
hexid: '7521'
title: 自由之门
source: https://qlcoder.app/task/7521
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 1
points: 27.03
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 生命诚可贵,爱情价更高,若为自由故,两者皆可抛。让我们像电影勇敢的心的主角一样高喊:freedom!!!
statement_source: 现站题面
---

# 自由之门

## 题面

从学习的角度来说，翻墙主要是为了更方便地访问国外站点，这里列举若干程序员相关的国外站点：

- [StackOverflow](http://stackoverflow.com/)：现在国内程序员遇到的编程问题，大多在中文社区是没有办法找到关于这个问题的解决方案。然而在StackOverflow，却往往能够找到非常详细的讨论和方案。经常Google搜索一个问题，排名第一的就是StackOverflow上的讨论，然后把里面的代码一贴，问题就解决了。这种开发方法简单粗暴，以至于被戏称为**面向StackOverflow开发**。
- [维基百科](https://en.wikipedia.org/)：搜索国外网站当然要用英文呀。正则表达式的英文不知道怎么办？先上中文维基百科的正则表达式词条，然后跳转到对应的英文维基百科页面就知道啦。大多数技术词汇对应的英文单词都可以如法炮制。当然，作为一个百科类产品，维基百科本身也是值得经常查阅的。
- [GitHub](https://github.com/)：想看开源项目的代码？想和别人讨论开源项目？想关注开源项目的开发进度？这里有你要的一切。

还有非常多优秀英文技术站点，你们自己去发现吧。当然，首先需要能够自由地访问互联网。

这是一个需要翻墙的[Google链接](https://www.google.com.hk/search?hl=en&safe=strict&q=great+wall+of+china)，里面的第一条搜索结果最终指向的链接，就是这道题的答案。

## 题解与验证

题面指定的英语搜索词为 `great wall of china`，要取搜索结果跳转后的完整网址。原站时期的解题记录给出的答案是英文维基百科的长城词条，地址中的三个下划线也属于答案。搜索结果的排序可能随时间和地区变化。[当年的作答笔记，第 15 行](https://github.com/L1nwatch/qlcoder/blob/d80ab003c09b1a52fd1ae17dbfd37bbfb02410e7/README.md#L15)

```sh
curl -fsSL -o /dev/null -w '%{http_code} %{url_effective}\n' https://en.wikipedia.org/wiki/Great_Wall_of_China
```

实测返回 `200 https://en.wikipedia.org/wiki/Great_Wall_of_China`。新站技能树已有该账号的通关记录，本次未重复提交。
