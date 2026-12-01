---
id: 124
hexid: 768f
title: Quick Start
source: https://qlcoder.app/task/768f
archived_on: '2026-12-01'
sources:
- https://qlcoder.app/task/76da
- https://github.com/hxsf/qlcoder-answers/tree/8f1fd88ee3c8b7b823fc17d272d1359a0e24e566/124_Quick_Start
availability: 历史题面
solution_status: 未解决
prerequisites: null
points: null
scoring: null
author:
  name: null
  avatar: null
  avatar_url: null
  role: null
  location: null
  note: null
statement_source: 原始题面缺失
---

# Quick Start

## 题面

旧站题面正文尚未找回。下节引文是站方在悬赏榜中留下的记录。[千里码悬赏榜](../149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md)

## 历史资料

> 答案是三段代码（Python、Scala、Java 各一段）在 ideone.com 上的编号

根据旧站时期留下的三份程序，需要构造一个跨语言的源码循环：运行 Java 程序输出 Python 源码，运行这段 Python 输出 Scala 源码，再运行 Scala 输出起初的 Java 源码。程序之间以标准输出传递源码。原题对文件名、结尾换行和提交顺序的具体规定未能确认。

## 题解与验证

旧站记录保存了一组三语言程序。Java 输出 Python，Python 输出 Scala，Scala 再输出最初的 Java 源码。新站没有恢复本题题面，原评测对空白的要求未知。

三份程序共用一张保存源码行的字符串表，各自输出下一种语言的外壳和这张表。Python 的输出语句已兼容 Python 3。`py2.py` 是仓库保留的另一份相同 Python 程序。

从本目录运行。需要 JDK 11+、Python 3 和 curl。首次运行时，从 Maven Central 下载 Scala 2.13.16 的编译器、标准库和反射库到本题的 `.cache/scala/`。已有缓存时可跳过此步。

```sh
mkdir -p .cache/scala
for lib in scala-compiler scala-reflect scala-library; do
  curl -fL --retry 2 "https://repo.maven.apache.org/maven2/org/scala-lang/$lib/2.13.16/$lib-2.13.16.jar" \
    -o ".cache/scala/$lib.jar"
done
```

用 Java 启动缓存里的 Scala 编译器，并逐字节比较每一份生成的源码。

```sh
mkdir -p .cache/classes
java Java.java > .cache/round.py
python3 .cache/round.py > .cache/Main.scala
java -Dscala.usejavacp=true -cp '.cache/scala/*' scala.tools.nsc.Main -d .cache/classes .cache/Main.scala
java -cp '.cache/classes:.cache/scala/*' Main > .cache/Main.java
cmp .cache/round.py py.py && cmp .cache/Main.scala Main.scala && cmp .cache/Main.java Java.java
```

使用 JDK 27、Python 3 和 Scala 2.13.16 编译器实测生成了三份源码。逐字节比较，分别与 `py.py`、`Main.scala`、`Java.java` 一致。
