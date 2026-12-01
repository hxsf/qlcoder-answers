---
id: 31
hexid: '7578'
title: 正则表达式
source: https://qlcoder.app/task/7578
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 5
points: 38.46
scoring: 题页显示积分
author:
  name: zzliux
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 我没有公司 我没有职位
  location: 湖南省|长沙
  note: 和字符串打交道就一定离不开正则表达式~
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 正则表达式

## 题面

各大电商&金融理财类公司,比如支付宝,往往会拥有用户的实名信息以及身份证信息。

这些真实的用户信息能产生巨大的商业价值。可进行定向的广告 or 商品 or 理财产品的个性化推送…
比如刚工作的年轻人可能大部分是月光族,因此比较合适推送 免息的月结的小额贷款。
但是对于大于35岁的用户来说,高利息的定期存款业务往往更适合。

现在某金融公司打造了1个比较适合年轻男性的理财产品:国庆无息贷款双人游,非常适合1985-1995年(包括1985,不包括1995)之间的年轻男性…

当然这是需要很多用户相关的数据,简单起见.我们只需要匹配出出生年份在1985-1995的男性用户的身份证号..

这里的身份证均为18位身份证号的新版身份证…关于如何根据身份证号识别性别和年龄,可以查看这个链接

举例:

- 220422197205148440这个身份证号(当然这个是假的),这代表一个出生年份是1972年的女性,不符合要求
- 654201199306252458这个身份证号(当然也是个假的),这代表一个出生年份是1993年的男性,符合要求

正则表达式经过多年的演化，现在最主要有三种标准:

1. 基本的正则表达式（Basic Regular Expression 又叫 Basic RegEx 简称 BREs）
2. 扩展的正则表达式（Extended Regular Expression 又叫 Extended RegEx 简称 EREs）
3. Perl 的正则表达式（Perl Regular Expression 又叫 Perl RegEx 简称 PREs）

目前比较通用的是Extended Regular Expression,其中

- shell的[grep](http://baike.baidu.com/view/1057278.htm)
- awk
- [sed](http://baike.baidu.com/subview/432091/13657254.htm)
- php中的[mb_ereg](http://php.net/manual/zh/function.mb-ereg.php)
- java的[java.util.regex.Pattern](http://docs.oracle.com/javase/6/docs/api/java/util/regex/Pattern.html)

均以EREs为标准。

现在你的task就是写一个正则表达式来匹配这些符合要求的身份证号（出生年份在1985-1995的男性用户）并提交这个正则表达式.

- 提交的正则不需要转义...举例如果需要匹配3个数字,提交 [\d]{3} 即可,不需要提交 [\\\d]{3}

## 题解与验证

18 位号码的第 7–10 位是出生年份。题目含 1985 年、排除 1995 年，因此年份匹配 `19(8[5-9]|9[0-4])`。紧跟年份的六个数字对应月、日和顺序码的前两位；第 17 位须为奇数。最后一位可为数字或 X。

提交的正则表达式为：

```text
^[0-9]{6}19(8[5-9]|9[0-4])[0-9]{6}[13579][0-9Xx]$
```

在本目录运行以下代码可复核年份边界及顺序码的奇偶。使用合成串覆盖 1900–1999 年、十种顺序码末位，以及数字和 X 两种校验位：

```sh
python3 - <<'PYTHON'
import re

pattern = re.compile(r'^[0-9]{6}19(8[5-9]|9[0-4])[0-9]{6}[13579][0-9Xx]$')
for year in range(1900, 2000):
    for digit in range(10):
        for check in '0X':
            sample = f'000000{year}010100{digit}{check}'
            expected = 1985 <= year < 1995 and digit % 2 == 1
            assert bool(pattern.fullmatch(sample)) == expected
PYTHON
```

2026-12-01，新站判题通过。
