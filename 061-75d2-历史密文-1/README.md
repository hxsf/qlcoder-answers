---
id: 61
hexid: 75d2
title: 历史密文-1
source: https://qlcoder.app/task/75d2
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 48
points: 45.45
scoring: 题页显示积分
author:
  name: 阿炳
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 东方通信 无线通信工程师
  location: null
  note: 凯撒密文还有一个升级版叫做维吉尼亚密码。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 历史密文-1

## 题面

大家好，我是物联网方向的无线通讯工程师，目前主要负责基于zigbee协议的通信模块开发。
在我的整个工作中，编解码以及加解密都是很重要的。计算机发展了几十年，加密算法已经经过了非常多轮的迭代。

为了给后续的rsa,sha,des等等现代加密算法做一个铺垫。
今天我主要介绍下最最古老的两个加密算法。

#### 凯撒密码

[凯撒密码](https://zh.wikipedia.org/wiki/%E5%87%B1%E6%92%92%E5%AF%86%E7%A2%BC)又称之为替换加密。在密码学中，恺撒密码（或称恺撒加密、恺撒变换、变换加密）是一种最简单且最广为人知的加密技术。它是一种替换加密的技术，明文中的所有字母都在字母表上向后（或向前）按照一个固定数目进行偏移后被替换成密文。例如，当偏移量是3的时候，所有的字母A将被替换成D，B变成E，以此类推。这个加密方法是以恺撒的名字命名的，当年恺撒曾用此方法与其将军们进行联系。

##### 凯撒密码应用举例

- 明文字母表：ABCDEFGHIJKLMNOPQRSTUVWXYZ
- 密文字母表：DEFGHIJKLMNOPQRSTUVWXYZABC
- 明文：THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG
- 密文：WKH TXLFN EURZQ IRA MXPSV RYHU WKH ODCB GRJ

#### 栅栏密码

尽管名字看上去挺酷，不过很遗憾让大家失望了，栅栏密码也是很脆弱的。
所谓栅栏密码，就是把要加密的明文分成N个一组，然后把每组的第一个字母连起来，形成一段无规律的密文。

##### 栅栏密码应用举例

- 明文: "0123456789" 栅栏的长度设为4。

  - 那么把整个明文每4个一组: "0123","4567","89"
  - 取出每组的第1个字符 048
  - 取出每组的第2个字符 159
  - 取出每组的第3个字符 26
  - 取出每组的第4个字符 37
  - 最终的密文就是 0481592637。

下面有一段经过 凯撒密码和栅栏密码 双重加密的密文。
这题的答案藏在明文里。

```
Gnykuto gc kl gxhaugyunkyzv, z srxtvg ggvozuvzcyooe ng, sv  ytk y kvkgvzrxtkrzejcykngb.e gzugz oyognuxrkvrltkrckvStkaukxkm tejxuzjkgrioykjcxivki akggunk x knczvga  kgkxyzoxjkj yok gg r yy gxzIoxmeggn u kr kzeg z  utjl ky mri a e z vorioy  tst rungvstygkmgk k glitsmnrx smkyzxtkxkz,zg yolgky zvgyrnyelnngkyi tgr zugojk xioixk tn kyj kk  oo gro  vhnyyeuv,ijkzeo,krzkiugbku sysx xozu, gty ytggv   kkzk,nPyytvtugz ixoknuxySixjoo nre   zvtismsvkzgoZt  riex.yrkglyvkix  iyokcaum yska ynlkgyYomkzggv sgikouk grngkay si.ixgt kmkkkkyzkk zk yj xz kogusutz.iun y k v kgyjzghuyrlnyxto.mgrioyxu guz, osjnuzsst iZgxrkzovln nks  g iekcnmykjjykkvyu zkr uz  h.eyrncahryku  a gju, znuoyixkvrkgoy xmoko calxumxkkuk nsjnyshggvg y sxzaz ozugqusbozckze ryz  xttousxjnyrngujkiixist kiyi Kgno  yig y,xz ny yojzv u krxxtskxez xmeioixgkixz  urac kukzzzy krggv gtghlz gsk gxnvkojknxue  ik kc   bxhko x te r.kiy a zjgiugvkhge  y kkyervjvygrIx r ikkcv nktaejtv z ot zgkyugx kyytuukkkkcakyrzvIoykkkyozvktzyskkz r nyolouygkigysku  y kxxbjng zkoixn,nzt ovos urgy kzukygaz xulzrxk yjky  kOex,rio   o  anxrz ltx  ,uaOt,yrnuz rk kgxvtht  riikykkh sh yixnsztkkrygg zu ju xn izunornmtk otzSioixxk  k rayog Tkcxjotnc   r .ennnut sgtxkxtzyzy mvt  . ky yIunriiy tihundrz,kytnqkukzz,tuaywer.kyacioixkkg grkxiio o  nost
```

注意:这段密文总长度1277

## 题解与验证

对 1,277 个字符先还原栅栏换位，再撤销凯撒位移，从英文原文中找出答案。密文已按题面抄入 [question/cipher.txt](question/cipher.txt)，其中的空格也参与换位。

将原文按 5 列排列时，前两列各有 256 个字符，后三列各有 255 个。把密文依次填进这些列，逐行读出，再把英文字母向前移 6 位即可。枚举列宽和位移时，可以用英文常见词筛选候选明文。

```sh
python3 main.py
```

输出中给出的答案是 `ClassicalCryptography`，新站已判定正确。
