---
id: 66
hexid: 75e1
title: base64
source: https://qlcoder.app/task/75e1
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 55
points: 41.67
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 由于历史原因，Email只被允许传送ASCII字符，即一个8位字节的低7位。因此，如果您发送了一封带有非ASCII字符（即字节的最高位是1）的Email通过有“历史问题”的网关时就可能会出现问题。网关可能会把最高位置为0...关于这个大家可以参考RFC2046。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# base64

## 题面

很多时候，我们需要把二进制文件的内容放在url或者作为get和post的参数传递。

用记事本打开exe、jpg、pdf这些文件时，我们都会看到一大堆乱码，因为二进制文件包含很多无法显示和打印的字符，所以，如果要让记事本这样的文本处理软件能处理二进制数据，就需要一个二进制到字符串的转换方法。Base64是一种最常见的二进制编码方法。

Base64是一种用64个字符来表示任意二进制数据的方法。

阮一峰老师有一篇关于base64讲解得比较详细的文章。在这里我附带上[传送门](http://www.ruanyifeng.com/blog/2008/06/base64.html)。

目前base64的运用十分广泛。

迅雷，qq旋风等下载链接，均用的是base64编码。

下面是一段内容由base编码，解码后能看到本题的答案。

```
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
```

## 题解与验证

题面的字符串以 `/9j/` 开头，Base64 解码后是 100 × 100 像素的 JPEG。在本目录运行以下命令，用 ImageMagick 就近取样放大，便于辨认文字：

```sh
awk '/^\/9j\// {print; exit}' README.md | openssl base64 -d -A |
  magick jpeg:- -filter point -resize 500% /tmp/qlcoder-066.png
```

查看生成的 `/tmp/qlcoder-066.png`，白底中央的文字为 **RFC2049**。

2026-12-01，新站判题通过。
