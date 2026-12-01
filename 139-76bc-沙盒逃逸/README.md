---
id: 139
hexid: 76bc
title: 沙盒逃逸
source: https://qlcoder.app/task/76bc
archived_on: '2026-12-01'
availability: 暂停提交
solution_status: 未解决
prerequisites:
- 135
points: 1000
scoring: 题页显示积分
author_note_links:
- http://doc.pypy.org/en/latest/sandbox.html
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: 千里码用的是 PyPy的沙盒 ……。
statement_source: 现站题面
---

# 沙盒逃逸

## 题面

沙盒是在受限的安全环境中运行应用程序的一种做法，这种做法是要限制授予应用程序的代码访问权限。例如，下载到 Internet Explorer的控件使用Internet权限集运行。驻留在局域网共享上的应用程序在计算机上使用LocalIntranet 权限集运行。沙盒技术提供对资源的严格控制，沙盒通过限制对内存、系统文件和设置的访问，沙盒可以让企业可通过执行潜在恶意代码而发现其活动和意图，而不会影响主机设备。沙盒技术对进入企业网络的代码进行的这种分析意味着，即使是0Day漏洞利用都可以被发现——通过分析代码的恶意意图。

沙盒经常配合蜜罐一起出现防御黑客的攻击，“沙盒”技术与主动防御技术原理截然不同。主动防御是发现程序有可疑行为时立即拦截并终止运行。“沙盒”技术则是发现可疑行为后让程序继续运行，当发现的确是病毒时才会终止。“沙盒”技术的实践运用流程是：让疑似病毒文件的可疑行为在虚拟的“沙盒”里充分表演，“沙盒”会记下它的每一个动作；当疑似病毒充分暴露了其病毒属性后，“沙盒”就会执行“回滚”机制：将病毒的痕迹和动作抹去，恢复系统到正常状态。

[NameEncoder](../138-76b9-NameEncoder/README.md)就用到了沙盒技术，运行千里码用户提交的一段Python代码，并禁止了基本的文件读写权限。

然而百密一疏，[沙盒逃逸](http://www.freebuf.com/news/53866.html)是一种破坏性极高的攻击。\
逃逸后代码就在更高的权限下执行，甚至可能直接拿到服务器的Root权限。

由于千里码的用户都是开发者，千里码小组对于沙盒的使用一直是非常谨慎的。

因此，为了防止沙盒逃逸，奥利奥想了1个非常酷炫的方案，在沙盒里套了1个沙盒。

当你逃逸了里层的沙盒，执行`python /root/sandbox/auth.py <username>`后通过此题。`<username>`为你的用户名。

当你逃逸了外层的沙盒，拿到了服务器的Shell权限，请参考[大侠饶命](../036-7587-%E5%A4%A7%E4%BE%A0%E9%A5%B6%E5%91%BD/README.md)放过可怜的奥利奥吧，键盘什么的双手奉上。

<strong>本题暂不能提交。</strong>这道题要攻破的是原站那台服务器上的两层沙盒，过关要在那台机器上执行一个程序；那台机器已经不在。
