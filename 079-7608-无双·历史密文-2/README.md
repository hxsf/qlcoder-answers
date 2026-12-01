---
id: 79
hexid: '7608'
title: 无双·历史密文-2
source: https://qlcoder.app/task/7608
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 71
points: 1000
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 此题为mac题
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 无双·历史密文-2

## 题面

本题和上题[真历史密文2](../071-75f0-%E7%9C%9F%C2%B7%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-2/README.md)的唯一区别在于

```
for(int j=0;j<3;j++)
{
temp^=(keys[temp&15]<<8);
temp=(temp<<7)|(temp>>17);
temp&= ((1<<24)-1);
}
```

中的循环3次，改为循环10次。其余所有条件保持不变。

```
for(int j=0;j<10;j++)
{
temp^=(keys[temp&15]<<8);
temp=(temp<<7)|(temp>>17);
temp&= ((1<<24)-1);
}
```

下面这段是用该算法加密后的密文，key什么的我肯定不会告诉你的。这题的答案就在明文里。 密文的长度为144。

```
74ddb6e31a6ff4d49b36cab50175f8afed0b36cab50175f805cf5b8deff4f3c5b6d599e2153e804b515722f87d4602a7dc2233f3c14fec4c1587c4fea9647440859cd402e03718a3
```

#### 奖励规则:

首个通关的coder奖励顶配mac一台。(mac官网macbook系列任选)

〔这是原站 2015–2016 年的活动，早已结束，复活版没有奖品。〕
