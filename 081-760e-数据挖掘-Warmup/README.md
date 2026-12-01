---
id: 81
hexid: 760e
title: 数据挖掘-Warmup
source: https://qlcoder.app/task/760e
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 5
points: 47.62
scoring: 题页显示积分
author:
  name: julytail
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 蘑菇街 打杂
  location: null
  note: 各位接下来的题目我会向国内的公司索要真实的，最好是非脱敏的数据帮助大家更好的提升数据挖掘的技能。真实的数据真的是太重要了。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 数据挖掘-Warmup

## 题面

目前国内每家公司对外都声称自己是一家大数据公司，自己有多少多少用户的行为数据。
然并卵，没有专业的数据挖掘工程师发掘数据的潜力，转化成生产力，这些数据只是躺在硬盘里的死灰。

数据挖掘工程师对于公司的价值输出非常非常巨大。
拿阿里说…
天猫今年双十一成交额912亿，若有某coder能通过数据分析在此基础上提升1%的成交转化率。
那么将多成交9亿，阿里的利润大约在成交额的5%，那么公司将在双11当天多赚4500w！！！
如果你能做到，我觉得阿里花这4500w中的2000w招聘你，也不是没有可能 = =！

大数据挖掘商业价值的方法主要分为四种：

- 客户群体细分，然后为每个群体量定制特别的服务；(个性化推荐，天猫淘宝的首焦的个性化轮播，百度联盟的精准广告营销)
- 模拟现实环境，发掘新的需求同时提高投资的回报率；（股票量化交易等）
- 加强部门联系，提高整条管理链条和产业链条的效率；
- 降低服务成本，发现隐藏线索进行产品和服务的创新；

如果你对数据挖掘尚未入门，推荐3个知乎的回答。

- [在数据分析、挖掘方面，有哪些好书值得推荐?](http://www.zhihu.com/question/20757000)
- [大数据的核心价值是什么](http://www.zhihu.com/question/23273263/answer/24978305)
- [如何快速成为数据分析师](http://www.zhihu.com/question/29265587)

分类是数据挖掘工程师的一个基本技能。

在分类问题中比较简单的一种是二分类问题。

比较通用的分类器有:

- svm
- 决策树
- knn
- [kmeans](http://baike.baidu.com/view/3447609.htm)
- 朴素贝叶斯

接下来介绍一个非常有名的数据集:
BarryBecker从『1994年美帝人口普查』中抽取的比较干净的上万条数据。

该数据集有33561行，每一行代表一个美国公民的样本，每行有13个特征，用逗号隔开。
最后1个特征为题目中需要预测的值，既年收入是否超过50k。

这13个特征依次是:

- 年龄 : 一个整数。
- 工作类型: Private（个体）, Self-emp-not-inc（非有限责任公司自由职业）, Self-emp-inc（有限责任公司自由职业）, Federal-gov（联邦政府）, Local-gov（地方政府）, State-gov（州政府）, Without-pay（无收入）, Never-worked（从未工作）.
- 教育程度: Bachelors（学士）, Some-college（大学未毕业）, 11th（高二）, HS-grad（高中毕业）, Prof-school（职业学校）, Assoc-acdm（大学专科）, Assoc-voc（准职业学位）, 9th（初三）, 7th-8th（初中一、二年级）, 12th（高三）, Masters（硕士）, 1st-4th（小学1-4年级）, 10th（高一）, Doctorate（博士）, 5th-6th（小学5、6年级）, Preschool（幼儿园）.
- 婚姻状态: Married-civ-spouse（已婚平民配偶）, Divorced（离婚）, Never-married（未婚）, Separated（分居）, Widowed（丧偶）, Married-spouse-absent（已婚配偶异地）, Married-AF-spouse（已婚军属）
- 职业: Tech-support（技术支持）, Craft-repair（手工艺维修）, Other-service（其他职业）, Sales（销售）, Exec-managerial（执行主管）, Prof-specialty（专业技术）, Handlers-cleaners（劳工保洁）, Machine-op-inspct（机械操作）, Adm-clerical（管理文书）, Farming-fishing（农业捕捞）, Transport-moving（运输）, Priv-house-serv（家政服务）, Protective-serv（保安）, Armed-Forces（军人）
- 家庭角色: Wife（妻子）, Own-child（孩子）, Husband（丈夫）, Not-in-family（离家）, Other-relative（其他关系）, Unmarried（未婚）
- 种族: White（白人）, Asian-Pac-Islander（亚裔、太平洋岛裔）, Amer-Indian-Eskimo（美洲印第安裔、爱斯基摩裔）, Other（其他）, Black（非遗）
- 性别: Female（女）, Male（男）
- 资本收益（股票，房产等）: 一个整数。
- 资本损失(房产税，股票等): 一个整数。
- 每周工作时长: 一个整数。
- 原国籍:United-States（美国）, Cambodia（柬埔寨）, England（英国）, Puerto-Rico（波多黎各）, Canada（加拿大）, Germany（德国）, Outlying-US(Guam-USVI-etc) （美国海外属地）, India（印度）, Japan（日本）, Greece（希腊）, South（南美）, China（中国）, Cuba（古巴）, Iran（伊朗）, Honduras（洪都拉斯）, Philippines（菲律宾）, Italy（意大利）, Poland（波兰）, Jamaica（牙买加）, Vietnam（越南）, Mexico（墨西哥）, Portugal（葡萄牙）, Ireland（爱尔兰）, France（法国）, Dominican-Republic（多米尼加共和国）, Laos（老挝）, Ecuador（厄瓜多尔）, Taiwan（台湾）, Haiti（海地）, Columbia（哥伦比亚）, Hungary（匈牙利）, Guatemala（危地马拉）, Nicaragua（尼加拉瓜）, Scotland（苏格兰）, Thailand（泰国）, Yugoslavia（南斯拉夫）, El-Salvador（萨尔瓦多）, Trinadad&Tobago（特立尼达和多巴哥）, Peru（秘鲁）, Hong（香港）, Holand-Netherlands（荷兰）
- 年收入: 0 or 1，0代表小于等于50k，1代表大于50k。

---

这个文件[adult.txt](question/adult.txt)里含有32561个样本，作为你的训练集。

接下去这个文件[adult.txt_test](question/adult_test.txt)含有1000个样本,
请预测该1000个样本的年收入是否大于50k。
0代表否，1代表是。你的答案是一个长度为1000的由01组成的字符串。
正确率在80%以上的答案通过该题。
当你通过该题后,你可以看到完整的测试数据和答案以方便你调优代码。

题面里说的“通过后可以看到完整的测试数据和答案”是原站的说法，复活版没有这个功能。
