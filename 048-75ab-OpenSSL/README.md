---
id: 48
hexid: 75ab
title: OpenSSL
source: https://qlcoder.app/task/75ab
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 8
points: 40
scoring: 题页显示积分
author:
  name: 阿润
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蘑菇街 安全团队负责人 李润哲
  location: 浙江省|杭州
  note: 虽然openssl频繁爆出漏洞，代码实现很糟糕，甚至OpenBSD发起一个清理OpenSSL代码的项目。。。但是世界还是离不开它！
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# OpenSSL

## 题面

ssl&openssl

如果大家现在再访问 [淘宝](https://www.taobao.com),细心的朋友会发现，整个淘宝网已经从 http协议转变成了https协议。（**https**://www.taobao.com）

http一直是明文传输了，对于淘宝这样体量的网站，会遇到哪些问题呢？
为什么淘宝需要从http协议更改成https呢？

举一个例子：

##### 运营商劫持

用户在淘宝网搜索羽绒服，向淘宝网发起请求之后，淘宝网根据内部核心的算法和数据推算，向用户返回返回淘宝网认为现在最好的top40个羽绒服的时候，一些地方的运营商，可以截获淘宝的http包，然后篡改其内容。比如：插入4件质量低下的羽绒服置顶。
这是一个很恐怖的事情，相当于直接改变了淘宝的排序规则，很多不法商家在退货率极高，次品率极高的情况下，能直接联系运营商，强行展示在用户面前。这不仅伤害了阿里巴巴，也直接伤害了用户的购买体验。

如果切换成https协议，那么这类事件将不会发生。

https协议是在http协议的基础上增加了[ssl](http://baike.baidu.com/view/16147.htm)层。

而openssl，是目前被广泛应用的ssl的一个开源实现。
apache基金会的很多开源项目也都直接间接的引用openssl的实现。

在整个互联网发展史上，密码学一直起到至关重要的作用。

- md5
- rsa
- sha系列
- aes
- blowfish系列
- des系列

以上加密算法被广泛运用于各大领域。广泛到完全不需要我来枚举。
openssl对以上算法都有实现。

为了使大家对openssl能有一个更加深入的了解，
下面有一个[使用openssl blowfish加密方式加密的文件](question/blowfish.data)，
使用openssl解密之后就能看到答案了哦。
blowfish的解密密码是[qlcoder]。

## 题解与验证

附件带有 OpenSSL `enc` 格式的盐值。题面给出了口令 `qlcoder`。用 Blowfish-CBC 解密，并显式指定制作这份旧附件时使用的 MD5 密钥派生摘要。在本题目录使用 OpenSSL 3 运行以下命令，Blowfish 由 legacy provider 提供。

```sh
openssl enc -d -bf-cbc -provider default -provider legacy -md md5 \
  -pass pass:qlcoder -in question/blowfish.data
```

实测明文第二行是 `the answer is [fugu]`，答案为 **fugu**。

2026-12-01，新站判题通过。
