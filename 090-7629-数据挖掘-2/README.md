---
id: 90
hexid: '7629'
title: 数据挖掘-2
source: https://qlcoder.app/task/7629
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 81
points: 55.56
scoring: 题页显示积分
ranking_metric: 准确率越高越好
acceptance: 对 30,000 项输出二元分类结果，准确率严格超过 88% 即通过。
scoring_note: 正文称按最优化问题结算，但缓存页首为 55.56 积分，等于 1000/18 四舍五入；榜单恰有 18 项，只显示准确率，未显示个人积分。逐人结算方式未核实。
author:
  name: 萧骁
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 淘世界 CTO
  location: 北京市|朝阳
  note: 想在北京工作的同学可以简历我一波...公司已完成B轮融资在和小红书刚正面。我的邮箱是:〔邮箱已隐去〕。入职通过试用期的小伙伴直接发顶配的mac和6s。
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 数据挖掘-2

## 题面

淘世界，世界买手正在淘，8000买手帮你找到海外同款，零时差享受海外商场限时折扣，让您身临其境享受购物乐趣。

淘世界，成立于2014年8月，致力于为更多中国消费者提供一个安心放心的海外购物平台，享受购物原本的乐趣，其业务范围覆盖北美、澳洲、欧洲、日韩等58个热门国家与地区的企业。

---

感谢淘世界提供的真实的数据。虽然是脱敏过的= =!。

淘世界的买手以及运营将全世界的好东西根据价格带,款式,时尚度,品牌知名度,风格,色系等等等等共10个feature,来判断该不该将某商品推送给用户。

下面有一个[zip格式的压缩文件夹](question/task7629.zip)。内含2个文件。
train.txt共570000行,每行由1个商品id（int）,10个脱敏后的feature(float),以及1个result(0 or 1)组成。 1代表该推荐,0代表不该推荐。

check.txt 共30000行。每行由1个商品id（int）,10个脱敏后的feature(float)组成。
本题的答案和上题类似,由30000个01组成。准确率超过88%的用户通过此题。
由于本题数据量巨大，并且均为真实数据，不存在过拟合的问题，因此会有排行榜，以最优化问题的形式结算分数。
