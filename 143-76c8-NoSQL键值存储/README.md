---
id: 143
hexid: 76c8
title: NoSQL键值存储
source: https://qlcoder.app/task/76c8
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites: null
points: null
scoring: 最优化问题
ranking_metric: 先比通过的系列得分，再比 QPS 与 TPS 之和，两者均越高越好
acceptance: small 的三组均 Accepted 即通过此题。small、medium、large 完整通过各得 2、3、4 个测试分，最高 9 个测试分。
scoring_note: 测试分用于决定名次，个人获得的站点积分按名次另行计算。题面未明示吞吐量也完全相同时如何分配。
leaderboard: 键值存储排行榜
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

# NoSQL键值存储

## 题面

### 赛码会简介

赛码会是由千里码主办，网银互联赞助的面向国内程序员的工程竞赛。比赛选用题目脱胎于业界经典工程问题，旨在考察参赛者的综合工程实力。比赛方会对提交的方案在程序运行时间、使用的内存、磁盘读写等维度进行全面客观的排名。排名依据不包含任何主观打分或者专家评审，保证比赛结果的公平公正。比赛后会公布优秀解决方案的思路供业界参考，并给予比赛优胜者相应的物质和积分奖励。

### 赛题介绍

NoSQL，泛指非关系型的数据库，其中最典型的类型就是键值（Key-Value）存储数据库。

这里是一个[Redis](http://redis.io/)的KV存储的`GET`和`SET`具体介绍：

- [GET](http://redis.io/commands/get)
- [SET](http://redis.io/commands/set)

---

在这里你需要写一个相对精简的的持久化的KV存储，实现KV存储的2个基本函数`get`,`put`。

为了简化问题的复杂性：

- Key和Value都是字符串类型。
- 无须考虑多线程，保证单线程调用，因此在整个函数中你不需要使用锁，也不需要使用一些更适合并行计算的存储结构。

在整个用户请求的过程中，我们会模拟服务器断电将你的服务Kill并重启数次，重启后进程中原有的内存数据会丢失，因此使用文件系统作为数据存储是必需的。

#### 代码规范和注意事项

- 你需要实现一个名为`Answer`的类，提供两个public的方法`put`，`get`。
- `put`函数的入参包括Key和Value，如果一个Key被多次put，新Value值覆盖老的value值。（不存在多版本问题）。
- `get`函数的入参是Key，如果Key不存在，返回"NULL"。
- 由于整个评测过程中，我们会模拟服务器断电数次，因此你需要一些代码逻辑来处理异常断电和服务重启。这些代码你可以写在`Answer`类的构造函数里。
- 你无法使用语言自带的标准库之外的第三方库。
- 如果你需要创建新的文件作为存储，可以直接使用相对路径存储（参考示例代码），也可以创建文件夹。
- 你的代码无法超过10000个字符。
- 每个Key被get的概率是均等的，在目前的测试数据中不存在冷热数据之分。这样设计的原因是避免在有限的内存中再开1块`LRU Cache`。
- 模拟断电的方式是`kill -9`，因此在任意时间你的程序都有可能被kill，比如`put`到一半的时候。如果原来`key1`的值为`aaa`，如果接下来在执行`put(key1,bbb)`的过程中断电，下次`get(key1)`返回`aaa`或者`bbb`都视为正确，但是返回`bb`或者`b`等其他结果均视为错误。
- 你可以开多线程，但是实际上只给你提交的程序了分配了1个核，因此不建议开多线程。
- 程序运行时间上限为20S。

#### 评测环境

| 资源 | 数值 | |
| --- | --- | --- |
| 内存 | 1600MHz主频 |
| CPU | 2.6GHz |
| 硬盘 | 36MB/s随机读，16MB/s随机写，40MB/s顺序读写 |

运行环境：

- JDK版本：1.7.0_101，编译命令为`/usr/bin/javac Foo.java`, 执行命令为`java -Xms100m -Xmx100m Foo`。
- C++版本：G++ 4.8.2，编译命令为`g++ foo.cpp -std=c++11 -o Foo`，执行命令为`./Foo`。
- Python版本：2.7.11，编译命令为`python2.7 -m py_compile foo.py`，执行命令为`python foo.pyc`。
- 操作系统：CentOS 6.6
- Linux内核：2.6.32-573.26.1.el6.x86_64

接下来是3个语言的示例代码，你可以直接提交示例代码来体验整个评测流程。

#### 示例代码

##### Java

```
//不能加package，使用默认package
import java.io.*;
import java.nio.file.*;


//对于一组KV，以K作为文件名，V作为文件内容来存储
//这是一个性能相对较差的实现，瓶颈在于当Key的个数大于100万之后，Linux的文件索引就会特别慢。并且对于每个Key而言都需要打开1个文件句柄，然后写完Value之后再关掉。
public class Answer {

    public Answer() {
        //可以在构造函数中放入初始化内容，但这个方案不需要初始化
        //当由于断电等原因造成的程序重启，该构造函数会被执行，因此关于异常恢复的逻辑可以放在这里。
    }

    public String get(String key) throws IOException { //读取KV
        Path path = Paths.get(key);
        if (path.toFile().exists()) { //如果文件存在，则读取内容
            return new String(Files.readAllBytes(path)); //返回文件内容
        } else {
            return "NULL"; //文件不存在，说明该Key不存在，返回NULL
        }
    }

    public void put(String key, String value) throws IOException { //存储KV
        Path path = Paths.get(key);
        Files.write(path, value.getBytes(), StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING); //创建一个文件，文件名为Key，文件内容为Value
    }
}
```

##### C++

```
#include <string>
#include <iostream>
#include <fstream>

using namespace std;

//对于一组KV，以K作为文件名，V作为文件内容来存储
//这是一个性能相对较差的实现，瓶颈在于当Key的个数大于100万之后，Linux的文件索引就会特别慢。并且对于每个Key而言都需要打开1个文件句柄，然后写完Value之后再关掉。
class Answer {
public: //put和get方法要求public
    Answer() {
        //可以在构造函数中放入初始化内容，但这个方案不需要初始化
        //当由于断电等原因造成的程序重启，该构造函数会被执行，因此关于异常恢复的逻辑可以放在这里。    
    }

    string get(string key) { //读取KV
        ifstream is(key);
        if (is.good()) { //如果文件存在
            string value;
            is >> value; //读取文件内容
            is.close();
            return value; //返回
        } else {
            return "NULL"; //文件不存在，说明该Key不存在，返回NULL
        }
    }

    void put(string key, string value) { //存储KV
        ofstream os(key);
        os << value; //创建一个文件，文件名为Key，文件内容为Value
        os.close();
    }
};
```

##### Python

```
import os
# 对于一组KV，以K作为文件名，V作为文件内容来存储
# 这是一个性能相对较差的实现，瓶颈在于当Key的个数大于100万之后，Linux的文件索引就会特别慢。并且对于每个Key而言都需要打开1个文件句柄，然后写完Value之后再关掉。

class Answer:

    def __init__(self):
        # 可以在构造函数中放入初始化内容，但这个方案不需要初始化
        # 当由于断电等原因造成的程序重启，该构造函数会被执行，因此关于异常恢复的逻辑可以放在这里。
        pass


    def get(self, key): # 读取KV
        if os.path.exists(key): # 如果文件存在，则读取内容
            with open(key, "r") as file:
                data = file.read()
                return data # 返回文件内容
        else:
            return 'NULL' # 文件不存在，说明该Key不存在，返回NULL

    def put(self, key, value): # 存储KV
        with open(key, "w+") as file:
            file.write(value)  # 创建一个文件，文件名为Key，文件内容为Value
```

#### 测试数据

Key和Value的字符集为Base64的字符集:`[a-zA-Z0-9+/]`。

| 测试数据 | Key | Value | put数 | get数 | 开放期限 | CPU限制 | 硬盘限制 | 内存限制 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small-1 | 10~70 char | 80~160 char | 50,000 | 50,000 | 8月1号~31号 | 1核 | 1G | 100MB |
| small-2 | 10~70 char | 80~160 char | 10,000 | 90,000 | 8月1号~31号 | 1核 | 1G | 100MB |
| small-3 | 10~70 char | 80~160 char | 90,000 | 10,000 | 8月1号~31号 | 1核 | 1G | 100MB |
| medium-1 | 10~300 char | 1k~3k char | 500,000 | 500,000 | 8月10号~31号 | 1核 | 10G | 300MB |
| medium-2 | 10~300 char | 1k~3k char | 900,000 | 100,000 | 8月10号~31号 | 1核 | 10G | 300MB |
| medium-3 | 10~300 char | 1k~3k char | 100,000 | 900,000 | 8月10号~31号 | 1核 | 10G | 300MB |
| large-1 | 1k~3k char | 10k~30k char | 50,000 | 50,000 | 8月21号~31号 | 1核 | 10G | 300MB |
| large-2 | 1k~3k char | 10k~30k char | 90,000 | 10,000 | 8月21号~31号 | 1核 | 10G | 300MB |
| large-3 | 1k~3k char | 10k~30k char | 10,000 | 90,000 | 8月21号~31号 | 1核 | 10G | 300MB |

#### 测试结果

- Compile Error: 提交的代码无法通过编译
- Wrong Answer(WA Accuracy:X%): 提交的代码的输出和期望输出不一致，其中X%的输出和期望输出一致
- Runtime Error: 提交的代码在运行过程中报错退出
- Time Limit Exceeded: 提交的代码运行时间过长，超过时间限制
- InitTime Limit Exceeded: 提交的代码初始化时间过长，超过时间限制
- Disk Space Limit Exceeded: 提交的代码使用了过多的磁盘空间
- Memory Limit Exceeded: 提交的代码使用了过多的内存
- Accepted: 恭喜，提交的代码通过了测试

#### 评测指标

我们会在服务端执行你提交的代码，当你的代码超过了基本的服务器资源限制的时候，为了保护服务器，会将你的程序kill掉。

如果你的程序在规定的资源内得到正确的结果，我们会考核以下指标：

- QPS ：每秒执行的`get`请求数。
- TPS ：每秒执行的`put`请求数。
- Init Time：当程序启动时，从程序启动到可以响应用户请求间的时间消耗。这个消耗往往发生在构造函数内。我们规定Init Time不能超过5s。目前对运维的可用性要求是5个9，就是99.999%的时间服务可用。如果服务1天更新迭代1次，每次启动需要5s，意味着可用性=(86400-5)/(86400)=99.994%，也就是说，仅仅启动时间就让可用性只有4个9了。

#### 最终排名方案

- 总共3个系列Small,Medium,Large。通过Small的选手得2分，通过Medium的得3分，通过Large的得4分。
- 分数高的选手排在分数低的前面。
- 分数一致的选手比较总的QPS和TPS的得分。 QPS+TPS高的靠前。

  - QPS计算方式:Get请求总操作数/Get总耗时
  - TPS计算方式:Put请求总操作数/Put总耗时

举例：

比如你过了Small和Medium，Large没过：

- 你的得分是2+3=5
- Small系列Get请求总共耗时1秒，共执行了100k次Get，Small系列的QSP=100k
- Medium系列Get请求总共耗时20秒，共执行了1000k次Get，Medium系列的QPS=50k
- 那么你总的QPS是(100+1000+0)k/(1+20+0)s=52.3k/s

提交后排队评测：只评 small 大约半分钟，三个系列全评至少要五六分钟；small 三组都 Accepted 就算通过这道题。现在的评测环境是 Python 3、g++（-std=c++11）、OpenJDK 17，跑在沙盒里，每秒读写次数和题面写的那台机器不可比；一组数据 put、get 的总耗时上限是 3 分钟（题面写的 20 秒是原站的）。Key 里会出现“/”（题面给的字符集里有它），直接拿 Key 当文件名的示例代码会 Runtime Error。这道题按最优化问题计分：取每人最好的一次，先比得分（small 2 分、medium 3 分、large 4 分），同分比 QPS 加 TPS，第一名 500 分，往后每名减半。赛码会的比赛在 2016 年 8 月已经结束，题面里的开放期限和奖励是当时的。
