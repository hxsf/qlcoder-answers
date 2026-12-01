---
id: 120
hexid: '7683'
title: RSA
source: https://qlcoder.app/task/7683
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 48
points: 50
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 据说在不久的将来，量子计算机能秒速破解rsa。不知道之后IT界的安全体系会变成什么样子呢
statement_source: 现站题面
---

# RSA

## 题面

RSA是非对称加密算法中运用最广泛的吧…没有之一了吧...

科普大师阮一峰有写过rsa的博客。

- [RSA算法原理（一）](http://www.ruanyifeng.com/blog/2013/06/rsa_algorithm_part_one.html)
- [RSA算法原理（二）](http://www.ruanyifeng.com/blog/2013/07/rsa_algorithm_part_two.html)

我仍然非常建议直接阅读[wiki](https://en.wikipedia.org/wiki/RSA_(cryptosystem))

---

奥利奥对外公布的公钥如下:

```
modulus=41031587223377599579245988781518671358060455361860183212406274189493280555347897

exponent=65537
```

当我想通过openssl发送给奥利奥一条短信`hello oreo`，整个消息的加密过程如下：

1. 将`hello oreo`转成ASCII 16进制`68656c6c6f206f72656f`。
2. 将16进制数`68656c6c6f206f72656f`转成10进制`492997048111526447310191`。
3. 根据rsa的公钥加密 `(492997048111526447310191^exponent)mod modulus`，得到加密后的10进制数据为`14265747587808699658879529236611779550783906062436115433371632983202493546823659`
4. 转为16进制`7b338eff988af0dc37655009c3d6793c12447f6d8dc8aa5826e46e9b86d3e2ffeb`

因此，奥利奥最终收到的信息为`7b338eff988af0dc37655009c3d6793c12447f6d8dc8aa5826e46e9b86d3e2ffeb`，奥利奥再用自己的私钥解密，便能看到`hello oreo`了。

---

米多一直暗恋着奥利奥，Ta希望自己的信息是私密的，因此也用了奥利奥的公钥进行了加密。

加密后的信息:\
`14a091645d307b8abd8632a1fb83f81e38c1b33d3286ca814a5742bec52c4b06d08`

本题的答案为 米多发给奥利奥的信息的明文（标准ASCII信息，无汉字）

## 题解与验证

奥利奥公布了 RSA 公钥和一段十六进制密文，求原来的 ASCII 短信。[新站题面](https://qlcoder.app/task/7683)

题给模数已有公开的两因子分解。`src/Z.java` 用两因子计算 φ(n)，求 65537 在模 φ(n) 下的逆元，再对密文做模幂并按 ASCII 解码。[模数的公开分解记录](https://factordb.com/index.php?id=1100000000853408318)

在题目目录执行 `java src/Z.java`（JDK 11+）。输出 `let's gaoji`，新站判定正确。
