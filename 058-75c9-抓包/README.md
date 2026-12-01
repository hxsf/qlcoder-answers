---
id: 58
hexid: 75c9
title: 抓包
source: https://qlcoder.app/task/75c9
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 4
points: 58.82
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 第一次接触抓包还是15年前的黑基论坛呢
statement_source: 现站题面
---

# 抓包

## 题面

最近国民老公[王思聪的一条微博](http://weibo.com/1826792401/D3bUt5eqa)把[蜻蜓fm](http://www.qingting.fm/)推上了风口浪尖。文章讲述国内某coder通过抓包工具发现蜻蜓fm的app在后台不断的向google ads发送http请求，继而反编译蜻蜓fm的app，发现了模拟用户打开app以及模拟用户点击广告的两个系统，代号普罗米修斯和宙斯。
想了解整个事件的可自行搜索。在这里着重介绍下整个事情的导火线工具:抓包工具。

如果你是一名网络管理员，可能有过这样的经历：在某一天的早上你突然发现网络性能急剧下降，网络服务不能正常提供，服务器访问速度极慢甚至不能访问，网络交换机端口指示灯疯狂地闪烁、网络出口处的路由器已经处于满负荷的工作状态、路由器CPU已经到了百分之百的负荷……重启动后没有几分钟现象又重新出现了。
这是什么问题？设备坏了吗？不可能几台设备同时出问题。一定是有什么大流量的数据文件，耗尽了网络设备的资源，它们是什么？怎么看到它们？这时有经验的网管人员会想到用局域网抓包工具来分析一下。
你一定听说过红色代码、(尼姆达)Nimda、冲击波以及震荡波这些臭名昭著的网络杀手。就是它们制造了上述种种恶行。它们来势汹汹，阻塞网络、感染主机，让网络管理员苦不堪言。当网络病毒出现时，如何才能及时发现染毒主机？

这里有一个可执行的文件。分别提供3个平台的版本，由于发现windows兼容性的问题，windows版本之后给出。

- [linux bin](question/75c9linux.bin)
- [mac bin](question/75c9mac.bin)
- [win.exe](question/75c9win.exe)

执行这个file，会向一个网站发一个http请求，你可以用抓包工具去查看网络数据。

推荐几个比较有名的抓包工具: [wireshark](https://www.wireshark.org/)以及 tcpdump。

这题的答案是该网站的host的域名。 格式:xxx.yyy.zzz。（举例: www.baidu.com）

三个程序都在命令行里运行，Linux 版是 64 位的；Linux 和 Mac 版下载后先 chmod +x。macOS 把它拦下来（弹窗说无法验证，或者终端里只显示 killed）时，运行 xattr -d com.apple.quarantine 75c9mac.bin 再试。

## 题解与验证

HTTP 请求里的 `Host` 字段直接给出了目标域名。题目程序将请求头保存在明文字符串中，可从本题目录静态读取：

```sh
strings question/75c9linux.bin | grep '^Host: '
```

输出 `Host: gold.xitu.io`，答案是 `gold.xitu.io`。逐字节检查另外两个平台的附件，也找到了同一个请求头。

2026-12-01，新站判题通过。
