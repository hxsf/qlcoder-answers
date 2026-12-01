---
id: 148
hexid: 76d7
title: Dockerfile
source: https://qlcoder.app/task/76d7
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites: null
points: 166.67
scoring: 题页显示积分
author:
  name: shinian
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 千里码 网站开发
  location: 浙江省|杭州
  note: 一个镜像仅仅由Dockerfile配置得到，然后上传镜像，大家就可以用这个镜像得到完全一致的系统环境，妈妈再也不用担心我的系统环境啦！
  avatar_type: 站点默认头像
statement_source: 现站题面
tree_position: 官方存档未收录位置
---

# Dockerfile

## 题面

相信通过上一道题的你已经知道怎么下载Docker镜像并运行啦，虽然这并没有什么卵用。

Docker的强大之处并不是直接下载镜像，而是在于能够很方便的自定义镜像，而自定义镜像最好用最靠谱的方法就是编写Dockerfile了。

比如上一道题你下载的`qlcoder`镜像，其Dockerfile为：

```
FROM busybox:latest

CMD echo "The answer is xxx"
```

其中`FROM`表示这个镜像的基础镜像是什么，也就是你自己的自定义镜像是基于哪个镜像来进一步编写开发。而我的这一个镜像是基于`busybox`的。`busybox`里面集成了一堆Linux常用命令，其中就有我们熟悉的`echo`命令。`busybox:latest`中`:latest`表示版本号，`latest`为最新的版本。

然后我通过`CMD`指定默认执行命令为`echo "The answer is xxx"`。也就是说当用户执行`docker run`的时候，这个镜像的默认执行`echo "The answer is xxx"`，所以你们也就看到了那一行输出。

虽然小明的困境是PHP环境的容器化，但由于PHP环境过于复杂，食小年觉得还是先用Docker搞一个SSH服务比较容易上手。食小年给你的任务是：

编写一个Dockerfile，生成一个容器使得：

1. 默认命令为启动`sshd`监听22端口
2. 将`root`用户的登录密码设为`docker`
3. 创建文件`/root/answer`,其中内容为`docker`

将该Dockerfile的内容提交即可。

提示：

1. 不熟悉Dockerfile的话，建议参考某Dockerfile中文教程，以及更为权威的[官方参考文档](https://docs.docker.com/engine/reference/builder/)。
2. 掌握Dockerfile基本用法以后，请务必参考Docker官方如何容器化SSH服务的教程，以此为基础进行改写。
3. 由于食小年上次因为安全问题被扣了三个月奖金，这次食小年限制从Dockerfile创建镜像的时限为1秒，也就是说，别指望从外部下载镜像咯！而本地缓存的镜像只有`ubuntu:16.04`和`busybox:latest`，所以你只能以这两个镜像为基础镜像。都怪黑产大亨太可怕呀！
4. 由于食小年的评测环境参考了几十篇国际论文，过度工程，PHP调REST调子进程调转沙盒调沙盒里面的binary……等等嵌套，终于实现了一个安全的Docker评测环境，但由于嵌套过多，而其中一个模块引用的内部转码程序年久失修，使得无法支持中文，所以提交的Dockerfile里面不要包含非ASCII字符（比如中文，包括注释）。

提交后排队评测，一般十秒左右出结果。评测时没有网络，也没有构建上下文：COPY 和 ADD 用不了，只能有一个 FROM；所有 RUN 加起来限 40 秒（题面说的 1 秒是原站的）。
