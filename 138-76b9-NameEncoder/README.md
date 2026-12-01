---
id: 138
hexid: 76b9
title: NameEncoder
source: https://qlcoder.app/task/76b9
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 66
points: null
scoring: 最优化问题
ranking_metric: 四组测试中最高的膨胀率越低越好
acceptance: 编码可逆、可按数值顺序排序，膨胀率小于 1.3。
leaderboard: 膨胀率排行榜
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 斟酌了很久，考虑到便携性和通用性，选择了python作为qlcoder的通用语言。(恭喜python pk掉了qll和elambda
statement_source: 现站题面
---

# NameEncoder

## 题面

在数据挖掘的非常多场景中，往往一个文件夹下包含数万个需要处理的文件。

这些文件的一般用整数序列命名。比如 `0.jpg~10000.jpg` ，又或者 `weather1.csv~weather99999.csv`。

然而当数据挖掘工程师进入这些文件夹，输入 `ls`又或者想写个batch shell 按文件顺序批处理1下。蛋疼的事情发生了:

![题图](question/146537563591245.png)

没错，linux的文件系统是以字典序来排序的。

非常聪明的统计学家往往会受到这些问题的困扰。

作为一个完美主义的数据抽取业务工程师，眼里是容不下沙子的。

怎么办呢?

一种比较容易想到的方式就是在给文件命名的时候增加前缀0.

`0.jpg~10000.jpg` 变成了 `00000.jpg,00001.jpg~10000.jpg`,这样就不会有问题了呢。

but~！

在很多场景中，数据是抽样提取的，这意味着数据文件的编码并不是连续的。\
可能一个文件夹下只有1000个文件，但是最大编号的csv文件是 `987654321.csv`\
这意味着对于 `1.csv`需要变成`000000001.csv`。你会发现，文件名的长度以非常夸张的比率在膨胀。\
而这些文件名本身也消耗着巨大的存储。

另外，在很多流式计算的场景中，文件随着时间流逝抽样增量，你无法预测最大编码的文件的文件名长度。\
因此补前缀0到x位的编码方式就不是非常的适用了。

ok，你需要实现一种把整数序列转化成字符串序列的编码方式。\
使原文件名序列按照整数大小排列得到的序列，和编码后文件名按照字典序得到的序列，两个序列顺序一致。

为了增加文件的可读性，以及减少base64以及进制转换等黑科技。\
在编码过程中，仅仅可以使用数字作为编码后的文件名的字符集（不包括后缀）：`[0-9]`。

举个例子:

我们可以通过增加前缀0补到10位进行编码。\
也可以通过去除前缀0进行解码。

```
def encode(n):
    return "0"*(10-len(str(n))) + str(n)

def decode(s):
    return int(s)
```

对于1个文件夹下的4个文件如下。

```
1.jpg
2.jpg
10.jpg
123456789.jpg
```

在不考虑后缀的情况下，文件名字符串总长度为 1+1+2+9=13.

前缀0的编码后变成

```
0000000001.jpg
0000000002.jpg
0000000010.jpg
0123456789.jpg
```

文件名字符串总长度为 10+10+10+10=40.

因此该种编码的膨胀率 为 40/13。

在这里你需要通过Python代码实现2个函数，分别是`encode`和`decode`。

```
def encode(num):
    #todo
    return str


def decode(str):
    #todo
    return num
```

本题只接受膨胀率小于1.3的方案。\
本题有多组数据，每组数据的数据范围均在 0~10^40之间，由python的random生成。

提交后排队评测，一般十几秒出结果。评测用 Python 3（原站是 Python 2.7）。数据有四组，长短分布不同，成绩取膨胀率最高的那一组；encode 和 decode 分开在两个进程里运行，不能靠内存里记下的东西互相对上。这道题按最优化问题计分：取每人最好的一次，膨胀率最低的第一名 500 分，往后每名减半，并列的平分。想在本机跑：下载 [check138.py](question/check138.py)，和写着 `encode`、`decode` 的 `solution.py` 放在一起，运行 `python3 check138.py`。

## 题解与验证

实现 `encode` 和 `decode`，把 0 至 10⁴⁰ 的整数编码为十进制数字字符串，要求可逆、字典序与数值序一致，并通过膨胀率小于 1.3 的约束。[新站题面](https://qlcoder.app/task/76b9)

`solution.py` 在数字前放两位十进制的位数。不同位数由前缀排序，位数相同时字典序就是数值序。解码时去掉前两位，编码和解码都不需要共享状态。新站判定正确，膨胀率为 `1.17`。

在本目录执行 `PYTHONPATH=. python3 question/check138.py`。新站提供的四组自测均通过，均匀随机大数、不同位数的两组混合样本及边界组，膨胀率依次为 `1.0501`、`1.0928`、`1.1721`、`1.0975`。直接执行 `python3 solution.py` 会打印一个往返示例。
