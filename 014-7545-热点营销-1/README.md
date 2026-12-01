---
id: 14
hexid: '7545'
title: 热点营销-1
source: https://qlcoder.app/task/7545
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 5
points: 35.71
scoring: 题页显示积分
author:
  name: 李凌
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 腾讯 社交网络事业群招聘经理
  location: 广东省|深圳
  note: 各大互联网公司的品牌宣传部,流量推广部每年的预算基本都是员工工资开销的数倍甚至数十倍。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 热点营销-1

## 题面

在当前的IT环境中，引流成本是非常昂贵的，一个电商网站获取一个用户的成本一般大约在¥0.7到¥1.0，如果是游戏的话就更高啦~因此，如何以最低的消耗获得流量是每个互联网公司都会面临的问题。

其中有一种非常低廉的营销手段就是通过微信的朋友圈，制造热点话题，疯狂转发。比如前阵子大名鼎鼎的爆红小游戏神经猫，创下了在3天内被访问了1亿次的记录。

对于营销来说，选取合适的种子用户传播是非常关键的。比如对于微博的大V营销。如果公司的预算只够请得起2个大V传播广告，那么请姚晨加姚明的组合选择明显好于请姚晨加范冰冰组合。因为姚晨和范冰冰的粉丝基本一致，而姚明和姚晨是跨界的，粉丝交集没那么多。

现在的问题来了，这是100个微信用户的[关系列表](question/144047638844506.txt)。为了方便表达，把名字变成一个整数，这100个用户的名字分别为1-100。每行有两个名字，代表这两人互为微信好友。

你需要使一个广告让这100个微信用户都看到，请问初始至少将这条广告传播给几个人？假设这条广告编写得很精美，因此用户们看到一定会转发在他的朋友圈让他的朋友看到的。

## 题解与验证

把每个用户视为无向图中的顶点。在一个连通分量里选一个人，消息就能沿好友关系传遍整个分量；分量之间没有好友边，各自至少需要一个种子用户。

从本题目录运行下面的广度优先搜索。它从用户 1 出发，数出一条或多条好友关系能到达多少人。

```sh
python3 - <<'PYTHON'
from collections import deque
from pathlib import Path

friends = [[] for _ in range(101)]
for line in Path("question/144047638844506.txt").read_text().splitlines():
    a, b = map(int, line.split())
    friends[a].append(b)
    friends[b].append(a)

seen = {1}
queue = deque([1])
while queue:
    for user in friends[queue.popleft()]:
        if user not in seen:
            seen.add(user)
            queue.append(user)
print(len(seen))
PYTHON
```

输出为 100，说明从一个用户出发已覆盖全体。用并查集复核 987 条好友关系，同样得到 1 个连通分量。提交整数 **1**。

2026-12-01，新站判题通过。
