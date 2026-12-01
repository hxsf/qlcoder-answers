---
id: 98
hexid: '7641'
title: 搜索提示-1
source: https://qlcoder.app/task/7641
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 42
points: 50
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 技术部不仅要持续支持公司的新业务，『还』要『还』之前欠下的技术债。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 搜索提示-1

## 题面

目前各大网站都有搜索框，搜索框中一个比较重要的功能是搜索提示。
我国社会主义特色的搜索提示必须是支持拼音的。

![题图](question/145630624442592.jpg)

一般网站的做法是将每天的热搜语句生成拼音索引。
比如`爸爸去哪儿`转化成`babaqunaer`（拼音全写）和`bbqne`（拼音首字母简写）

当用户搜索`baba…`就能定位到热门搜索词`爸爸去哪儿`的拼音索引`babaqunaer`，然后就能生成友好的搜索提示啦。

这里有一个666行的[文本文件](question/145630854135681.txt)。文件的每行是一个用户经常搜索的词。
请生成这666个词的拼音全写索引。

比如第一行的`爸爸去哪儿`，拼音全写为`babaqunaer`。
第二行的`狮子王`，拼音全写为`shiziwang`。

将这666个拼音全写按顺序拼接成一个很长的字符串:`babaqunaer-shiziwang…`，这题的答案为该字符串,中间用\`-\`分隔,由于多音字干扰,666个中对645个以上设置为通过。

PS: ü用v代替。吕:lv

## 题解与验证

把 [666 条原始搜索词](question/145630854135681.txt) 逐行转成无声调全拼，ü 写成 v。按原序用减号连接所有词，保留重复项。题面允许少量多音字读音差异。

[main.py](main.py) 使用 pypinyin 的词组词典区分“银行”和“发行”等读音。“莫扎特传”和“女医明妃传”里的“传”都指传记，手工指定为 zhuan。

```sh
python3 -m venv .venv
.venv/bin/python -m pip --disable-pip-version-check --no-cache-dir install pypinyin==0.55.0
.venv/bin/python main.py
```

提交串共有 666 项、15,107 个字符，计数时扣除命令行输出末尾的换行。新站已判定正确。历史索引 [out2.txt](out2.txt) 含有“银行”等逐字读音偏差，按原序拼接后已实测未通过。原仓库保留的 [历史词表](question/legacy/145630854135681.txt) 与当前题库中的 666 行文字逐行相同，仅换行格式不同。

历史 JavaScript 草稿 `main.js` 在循环中反复查询示例词“中心”。上面的 Python 入口会读取实际词表。
