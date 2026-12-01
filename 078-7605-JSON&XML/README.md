---
id: 78
hexid: '7605'
title: JSON&XML
source: https://qlcoder.app/task/7605
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 4
points: 32.26
scoring: 题页显示积分
author:
  name: 奥利奥
  avatar: ../assets/avatars/avatar-oreo.jpg
  avatar_url: https://qlcoder.app/uploads/avatar-oreo.jpg
  role: 千里码 程序员鼓励师
  location: 浙江省|杭州
  note: json和xml也可以作为通用的序列化的格式。但是由于其占用比较大的存储，因此主流的序列化还是protobuf。
statement_source: 现站题面
---

# JSON&XML

## 题面

json&xml

json和xml是目前最通用的数据格式。

在工作中用HTTP传输数据,往往就会用json和xml中的一种作为数据格式。

apache基金会下的主流项目,比如搜索框架solr,基本都会提供了wt=json和wt=xml两种数据格式。

你可以通过[w3cxml](http://www.w3school.com.cn/xml)来了解xml。

也可以通过[w3cjson](http://www.w3school.com.cn/json/)来了解json。

下面是一个用xml描述的数据。

```
<?xml version="1.0" encoding="UTF-8" ?>
<name>Sayalic</name>
<age>25</age>
<girlfriend>null</girlfriend>
<gayfriend>
<age>24.5</age>
<name>dploop</name>
<FavoriteFruits>pear</FavoriteFruits>
<FavoriteFruits>lemon</FavoriteFruits>
</gayfriend>
<FavoriteFruits>orange</FavoriteFruits>
<FavoriteFruits>banana</FavoriteFruits>
<FavoriteFruits>apple</FavoriteFruits>
```

请把它转成json格式,本题的答案是该json字符串。

## 题解与验证

XML 片段的顶层字段对应一个 JSON 对象，`gayfriend` 对应嵌套对象。每层重复的 `FavoriteFruits` 元素按出现顺序组成数组。两个年龄都是数值，`girlfriend` 的值是 JSON 的 `null`。

```json
{"name":"Sayalic","age":25,"girlfriend":null,"gayfriend":{"age":24.5,"name":"dploop","FavoriteFruits":["pear","lemon"]},"FavoriteFruits":["orange","banana","apple"]}
```

提交上面的一行 JSON。用 Python 标准库核对时，先移除 XML 声明并给片段加一个临时根元素，再逐层读取子节点；得到的字段、类型和数组顺序与该 JSON 一致。也可以在本题目录运行以下命令检查这段答案的 JSON 语法。

```sh
sed -n '/^```json$/,/^```$/p' README.md | sed '1d;$d' | python3 -m json.tool
```

2026-12-01，新站判题通过。
