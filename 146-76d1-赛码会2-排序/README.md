---
id: 146
hexid: 76d1
title: 赛码会2-排序
source: https://qlcoder.app/task/76d1
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites: null
points: null
scoring: 最优化问题
ranking_metric: 10 组数据的 pop 次数之和越少越好
acceptance: 排序结果正确；复活站数据长度为 100、200、…、1000。
leaderboard: pop 次数排行榜
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: null
  avatar_type: 站点默认头像
statement_source: 现站题面
tree_position: 官方存档未收录位置
---

# 赛码会2-排序

## 题面

### 赛码会简介

赛码会是由千里码主办，网银互联赞助的面向国内程序员的工程竞赛。比赛选用题目脱胎于业界经典工程问题，旨在考察参赛者的综合工程实力。比赛方会对提交的方案在程序运行时间、使用的内存、磁盘读写等维度进行全面客观的排名。排名依据不包含任何主观打分或者专家评审，保证比赛结果的公平公正。比赛后会公布优秀解决方案的思路供业界参考，并给予比赛优胜者相应的物质和积分奖励。

### 赛题介绍

相信大家对排序算法肯定都是了如指掌了，比如冒泡排序、插入排序、选择排序、堆排序、快速排序等等，大家都看到过很多很多了。

#### 冒泡排序

```
int main()
{
    for (i = 0; i < 100; i++)
    {
        for (j = i + 1; j < 100; j++)
        {
            if (compare(items[i],items[j]))
            {
                swap(&items[i], &items[j]);
            }
        }
    }
}
```

以上排序算法中都会有一个`compare`函数，用以比较两个item的顺序。对于一般的内存结构来说，这个compare函数每次的时间消耗是一致的。这意味着调用`compare(item[1], item[2])`和调用`compare(item[3], item[4])`的消耗一致。

但是，凡事都有但是，由于QLCoder网站本身是用[QLL](../072-75f3-Hello%2C%20World%21/README.md)编写的，大家知道QLL是堆栈式语言，用的是栈式存储。

![题图](question/147791841381150.jpg)

考虑上图的栈，栈顶是8，栈底是2。 如果你想取出8和1进行比较，需要2次pop(第一次pop 8,第二次pop 1)，这里的比较时间消耗可以理解成2次pop的时间。

如果你想取出1和2进行比较，需要4次pop(pop 8,pop 1,pop 7,pop 2)。这里的比较的时间消耗你可以理解成4次pop的时间。

由于QLCoder的服务器架构采用的是`小霸王其乐无穷架构`，导致pop的时间消耗特别巨大，因此整个排序过程中的瓶颈就在pop上。

在这里，你需要实现一个`Answer`类，完善其中的`solve`函数，这个函数的入参是1个item数组，每个item包含2个信息，id(item标识)，position(item在栈上的位置)，position为1代表item正好在栈的顶部，为2表示该item是栈顶元素下面的元素，以此类推。

`Answer`类是`Base`的子类。\
`Base`拥有`items`成员变量，并且拥有function `compare`。

你可以调用`boolean compare(a.id, b.id)`函数,每次调用会返回item a和b的顺序，如果返回true代表`a<b`，否则代表`b<a`。（PS：为了简化问题不存在两个item相等的情况，要么a<b，要么b<a);

该函数返回的是一个已经排好序的item数组。为了便于大家的理解，这里提供一个冒泡排序的demo。\
你需要提交1个`Answer`类，实现其中的`solve`函数。

```
from Base import *
class Answer(Base):
    def solve(self, items):
        return self.bubblesort(items)
    def bubblesort(self, items):
        size = len(items)
        for i in range(size):
            for j in range(i+1, size):
                if not self.compare(items[i].id, items[j].id):
                    temp = items[i]
                    items[i] = items[j]
                    items[j] = temp
        return items     
```

##### item class 说明

```
class Item:
    def __init__(self, id, position):
        self.id = id
        self.position = position
```

#### 评测

本题首先会要求参赛选手给出正确的排序方案，这意味着你返回的item数组本身是有序的。\
在正确的前提下，我们会统计compare函数在执行过程中需要的pop次数。\
使用pop次数最少的选手排名靠前。

- 为了保护评测服务器本身，你的代码执行时间不能超过5分钟。
- 你最多可使用300MB的内存。

#### 数据

测试数据共10组。\
数据的长度在100~100w之间。

- item数组长度最大不超过100w。
- position数据范围是1~100w。
- item的编号数据范围是1~100w。

提交后排队评测，快的几秒，题面里的冒泡排序要一两分钟。评测用 Python 3。现在的评测数据是 10 组，长度是 100、200……1000，每组的 position 是 1 到 n 的一个排列；一次 compare 的开销照题面的例子算，是两个 item 里位置更深的那个的 position；成绩是 10 组 pop 次数的合计。这道题按最优化问题计分：取每人最好的一次，pop 次数最少的第一名 500 分，往后每名减半，并列的平分。赛码会的比赛在 2016 年已经结束，题面里说的奖励是当时的。想在本机跑：下载 [Base.py](question/Base.py) 和 [run146.py](question/run146.py)，和你的 `Answer.py` 放在一起，运行 `python3 run146.py`。
