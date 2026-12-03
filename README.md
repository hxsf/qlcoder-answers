# 千里码题解

这里收录千里码（原 `qlcoder.com`）的 145 道题。原仓库有 44 道解题记录，另补录了 101 道题。在全部 145 道中，137 道来自复活站，8 道来自旧站存档。目录名采用 `数字ID-hexid-题目名字/`。数字 ID 至少三位，hexid 对应题面网址的最后一段。[千里码复活站](https://qlcoder.app)

**✅ 已解决 68 题 · ⬜ 未解决 77 题**（截至 2026-12-03）。每道题的 README 用 `solution_status` 记录状态。仓库有新站判题通过记录时标为已解决。只有本地解法、旧站资料或尚无通过记录的题目标为未解决。分关题在目录中标明已通过关数，全部关卡通过后计入已解决。第 017 题已提交，因来源校验未通过。

## 技能树

箭头从前置题指向后续题。节点标出解题状态，分关题另外显示已通过的关数。

[![千里码技能树，包含每道题的题号、题名、解题状态及前置关系](./assets/skill-tree.svg)](./assets/skill-tree.svg)

克隆仓库后，用浏览器打开 `assets/skill-tree.html`。输入题号或题名可以定位节点，查看它的直接前置题和后续题，并跳转到本地题解。[离线交互版](./assets/skill-tree.html) · [站点原图](./assets/skill-tree.png)

## 原有题解与判题进度

这 44 道题有原仓库的解题记录。每题 README 记载了已有的本地复现结果和网站判定。

| 类别 | 题目 |
| --- | --- |
| 数据统计与文本处理 | ✅ [005 访客统计](./005-752a-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A1/README.md) · ✅ [012 商品数量-1](./012-753f-%E5%95%86%E5%93%81%E6%95%B0%E9%87%8F-1/README.md) · ✅ [013 商品数量-2](./013-7542-%E5%95%86%E5%93%81%E6%95%B0%E9%87%8F-2/README.md) · ✅ [037 访客统计2](./037-758a-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A12/README.md) · ✅ [042 新词发现](./042-7599-%E6%96%B0%E8%AF%8D%E5%8F%91%E7%8E%B0/README.md) · ✅ [047 访客统计3](./047-75a8-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A13/README.md) · ✅ [098 搜索提示-1](./098-7641-%E6%90%9C%E7%B4%A2%E6%8F%90%E7%A4%BA-1/README.md) · ✅ [105 类型系统-1](./105-7656-%E7%B1%BB%E5%9E%8B%E7%B3%BB%E7%BB%9F-1/README.md) · ✅ [128 IP库](./128-769b-IP%E5%BA%93/README.md) |
| 图像、文件与编码 | ✅ [016 断点续传](./016-754b-%E6%96%AD%E7%82%B9%E7%BB%AD%E4%BC%A0/README.md) · ✅ [020 字符识别](./020-7557-%E5%AD%97%E7%AC%A6%E8%AF%86%E5%88%AB/README.md) · ✅ [021 文件管理](./021-755a-%E6%96%87%E4%BB%B6%E7%AE%A1%E7%90%86/README.md) · ✅ [040 缺失的后缀](./040-7593-%E7%BC%BA%E5%A4%B1%E7%9A%84%E5%90%8E%E7%BC%80/README.md) · ✅ [043 拼图](./043-759c-%E6%8B%BC%E5%9B%BE/README.md) · ✅ [051 smaller than smaller](./051-75b4-smaller%20than%20smaller/README.md) · ✅ [056 smallest](./056-75c3-smallest/README.md) · ✅ [101 png-1](./101-764a-png-1/README.md) · ✅ [106 bmp](./106-7659-bmp/README.md) · ✅ [113 File in File](./113-766e-File%20in%20File/README.md) · ✅ [115 抓包-2](./115-7674-%E6%8A%93%E5%8C%85-2/README.md) · ✅ [138 NameEncoder](./138-76b9-NameEncoder/README.md) |
| 算法、调试与服务 | ✅ [038 java反编译](./038-758d-java%E5%8F%8D%E7%BC%96%E8%AF%91/README.md) · ✅ [061 历史密文-1](./061-75d2-%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-1/README.md) · ✅ [070 历史密文-2](./070-75ed-%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-2/README.md) · ✅ [086 循环&递归-1](./086-761d-%E5%BE%AA%E7%8E%AF%26%E9%80%92%E5%BD%92-1/README.md) · ✅ [094 GDB](./094-7635-GDB/README.md) · ✅ [096 拟合-1](./096-763b-%E6%8B%9F%E5%90%88-1/README.md) · ✅ [099 分布式-1](./099-7644-%E5%88%86%E5%B8%83%E5%BC%8F-1/README.md) · ✅ [120 RSA](./120-7683-RSA/README.md) |
| 前端代码评测 | ✅ [144 CSS图灵完备](./144-76cb-CSS%E5%9B%BE%E7%81%B5%E5%AE%8C%E5%A4%87/README.md) · ✅ [145 Sass](./145-76ce-Sass/README.md) |
| 新站未通过或暂停 | ⬜ [017 我从哪里来](./017-754e-%E6%88%91%E4%BB%8E%E5%93%AA%E9%87%8C%E6%9D%A5/README.md) · ⬜ [026 动态爬虫](./026-7569-%E5%8A%A8%E6%80%81%E7%88%AC%E8%99%AB/README.md) · ⬜ [034 喜刷刷](./034-7581-%E5%96%9C%E5%88%B7%E5%88%B7/README.md) · ⬜ [134 Headless爬虫](./134-76ad-Headless%E7%88%AC%E8%99%AB/README.md) · ⬜ [135 XSS-1](./135-76b0-XSS-1/README.md) |
| 仅有旧站记录 | ⬜ [093 Reconnaissance](./093-7632-Reconnaissance/README.md) · ⬜ [124 Quick Start](./124-768f-Quick%20Start/README.md) · ⬜ [125 CodeReview](./125-7692-CodeReview/README.md) · ⬜ [127 RPC](./127-7698-RPC/README.md) · ⬜ [129 ChineseTrie](./129-769e-ChineseTrie/README.md) · ⬜ [131 git-2](./131-76a4-git-2/README.md) · ⬜ [137 CodeReview-2](./137-76b6-CodeReview-2/README.md) · ⬜ [140 持久化计数器](./140-76bf-%E6%8C%81%E4%B9%85%E5%8C%96%E8%AE%A1%E6%95%B0%E5%99%A8/README.md) |

旧站第 127 题与新站第 104 题都叫 RPC。前者使用 Thrift，后者使用 Protocol Buffers，两题接口不同。第 093 题从旧站快照恢复了原文，首段插图尚未找回。第 124、125、127、129、131、137、140 题的正文仍缺失，各题的「历史资料」保留站方留下的线索和仓库原有记录。[千里码悬赏榜](./149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md) · [第 093 题的旧站快照](https://web.archive.org/web/20160531081625/http://www.qlcoder.com:80/task/7632)

## 后续补录的题目

按题号查找这 101 道题。每个链接通向该题的离线题面和已有题解。已收存的题目附件放在对应目录的 `question/`，仍需在线获取的资源见题内说明。

| 题号范围 | 题目 |
| --- | --- |
| 001–010 | ✅ [001 码之初](./001-751e-%E7%A0%81%E4%B9%8B%E5%88%9D/README.md) · ✅ [002 自由之门](./002-7521-%E8%87%AA%E7%94%B1%E4%B9%8B%E9%97%A8/README.md) · ✅ [003 English](./003-7524-English/README.md) · ✅ [004 Get&Post](./004-7527-Get%26Post/README.md) · ✅ [006 IP](./006-752d-IP/README.md) · ✅ [007 Cookie](./007-7530-Cookie/README.md) · ✅ [008 数据脱敏](./008-7533-%E6%95%B0%E6%8D%AE%E8%84%B1%E6%95%8F/README.md) · ⬜ [009 SQL注入-1](./009-7536-SQL%E6%B3%A8%E5%85%A5-1/README.md) · ✅ [010 Basic CSS](./010-7539-Basic%20CSS/README.md) |
| 011–020 | ✅ [011 跑马灯](./011-753c-%E8%B7%91%E9%A9%AC%E7%81%AF/README.md) · ✅ [014 热点营销-1](./014-7545-%E7%83%AD%E7%82%B9%E8%90%A5%E9%94%80-1/README.md) · ✅ [015 热点营销-2](./015-7548-%E7%83%AD%E7%82%B9%E8%90%A5%E9%94%80-2/README.md) · ✅ [018 彩虹](./018-7551-%E5%BD%A9%E8%99%B9/README.md) · ✅ [019 以图搜图-1](./019-7554-%E4%BB%A5%E5%9B%BE%E6%90%9C%E5%9B%BE-1/README.md) |
| 021–030 | ⬜ [022 Git](./022-755d-Git/README.md) · ✅ [023 豆瓣评分爬取](./023-7560-%E8%B1%86%E7%93%A3%E8%AF%84%E5%88%86%E7%88%AC%E5%8F%96/README.md) · ⬜ [024 爬虫-2](./024-7563-%E7%88%AC%E8%99%AB-2/README.md) · ✅ [025 老王装货](./025-7566-%E8%80%81%E7%8E%8B%E8%A3%85%E8%B4%A7/README.md) · ⬜ [027 我要建站-1](./027-756c-%E6%88%91%E8%A6%81%E5%BB%BA%E7%AB%99-1/README.md) · ⬜ [028 我要建站-2](./028-756f-%E6%88%91%E8%A6%81%E5%BB%BA%E7%AB%99-2/README.md) · ⬜ [029 SQL注入-2](./029-7572-SQL%E6%B3%A8%E5%85%A5-2/README.md) · ✅ [030 逆向工程-begin](./030-7575-%E9%80%86%E5%90%91%E5%B7%A5%E7%A8%8B-begin/README.md) |
| 031–040 | ✅ [031 正则表达式](./031-7578-%E6%AD%A3%E5%88%99%E8%A1%A8%E8%BE%BE%E5%BC%8F/README.md) · ⬜ [032 同图搜索-1](./032-757b-%E5%90%8C%E5%9B%BE%E6%90%9C%E7%B4%A2-1/README.md) · ⬜ [033 历史网页爬取](./033-757e-%E5%8E%86%E5%8F%B2%E7%BD%91%E9%A1%B5%E7%88%AC%E5%8F%96/README.md) · ⬜ [035 Markdown](./035-7584-Markdown/README.md) · ⬜ [036 大侠饶命](./036-7587-%E5%A4%A7%E4%BE%A0%E9%A5%B6%E5%91%BD/README.md) · ✅ [039 vim](./039-7590-vim/README.md) |
| 041–050 | ⬜ [041 打车匹配](./041-7596-%E6%89%93%E8%BD%A6%E5%8C%B9%E9%85%8D/README.md) · ✅ [044 扫地机器人（1000/1000 关）](./044-759f-%E6%89%AB%E5%9C%B0%E6%9C%BA%E5%99%A8%E4%BA%BA/README.md) · ⬜ [045 HTML5](./045-75a2-HTML5/README.md) · ✅ [046 代理IP](./046-75a5-%E4%BB%A3%E7%90%86IP/README.md) · ✅ [048 OpenSSL](./048-75ab-OpenSSL/README.md) · ⬜ [049 同图搜索-2](./049-75ae-%E5%90%8C%E5%9B%BE%E6%90%9C%E7%B4%A2-2/README.md) · ⬜ [050 以图搜图-2](./050-75b1-%E4%BB%A5%E5%9B%BE%E6%90%9C%E5%9B%BE-2/README.md) |
| 051–060 | ✅ [052 BGM](./052-75b7-BGM/README.md) · ⬜ [053 bigger than bigger](./053-75ba-bigger%20than%20bigger/README.md) · ⬜ [054 TOR](./054-75bd-TOR/README.md) · ✅ [055 QR Code](./055-75c0-QR%20Code/README.md) · ⬜ [057 语音识别-2](./057-75c6-%E8%AF%AD%E9%9F%B3%E8%AF%86%E5%88%AB-2/README.md) · ✅ [058 抓包](./058-75c9-%E6%8A%93%E5%8C%85/README.md) · ⬜ [059 我要建站-3](./059-75cc-%E6%88%91%E8%A6%81%E5%BB%BA%E7%AB%99-3/README.md) · ⬜ [060 圆周率压缩法](./060-75cf-%E5%9C%86%E5%91%A8%E7%8E%87%E5%8E%8B%E7%BC%A9%E6%B3%95/README.md) |
| 061–070 | ⬜ [062 模仿游戏](./062-75d5-%E6%A8%A1%E4%BB%BF%E6%B8%B8%E6%88%8F/README.md) · ✅ [063 无边界地图](./063-75d8-%E6%97%A0%E8%BE%B9%E7%95%8C%E5%9C%B0%E5%9B%BE/README.md) · ✅ [064 3维地图-1](./064-75db-3%E7%BB%B4%E5%9C%B0%E5%9B%BE-1/README.md) · ✅ [065 可视化-1](./065-75de-%E5%8F%AF%E8%A7%86%E5%8C%96-1/README.md) · ✅ [066 base64](./066-75e1-base64/README.md) · ✅ [067 碰撞检测-1](./067-75e4-%E7%A2%B0%E6%92%9E%E6%A3%80%E6%B5%8B-1/README.md) · ⬜ [068 拼图-2](./068-75e7-%E6%8B%BC%E5%9B%BE-2/README.md) · ⬜ [069 Share](./069-75ea-Share/README.md) |
| 071–080 | ⬜ [071 真·历史密文-2](./071-75f0-%E7%9C%9F%C2%B7%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-2/README.md) · ⬜ [072 Hello, World!](./072-75f3-Hello%2C%20World%21/README.md) · ⬜ [073 斐波那契](./073-75f6-%E6%96%90%E6%B3%A2%E9%82%A3%E5%A5%91/README.md) · ✅ [074 函数式编程-1](./074-75f9-%E5%87%BD%E6%95%B0%E5%BC%8F%E7%BC%96%E7%A8%8B-1/README.md) · ⬜ [075 人生赢家](./075-75fc-%E4%BA%BA%E7%94%9F%E8%B5%A2%E5%AE%B6/README.md) · ⬜ [076 高阶函数](./076-75ff-%E9%AB%98%E9%98%B6%E5%87%BD%E6%95%B0/README.md) · ⬜ [077 碰撞检测-2](./077-7602-%E7%A2%B0%E6%92%9E%E6%A3%80%E6%B5%8B-2/README.md) · ✅ [078 JSON&XML](./078-7605-JSON%26XML/README.md) · ⬜ [079 无双·历史密文-2](./079-7608-%E6%97%A0%E5%8F%8C%C2%B7%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-2/README.md) · ⬜ [080 Modulo（1/61 关）](./080-760b-Modulo/README.md) |
| 081–090 | ⬜ [081 数据挖掘-Warmup](./081-760e-%E6%95%B0%E6%8D%AE%E6%8C%96%E6%8E%98-Warmup/README.md) · ✅ [082 floodfill-1](./082-7611-floodfill-1/README.md) · ⬜ [083 FloodFill-2](./083-7614-FloodFill-2/README.md) · ✅ [084 隐写术-1](./084-7617-%E9%9A%90%E5%86%99%E6%9C%AF-1/README.md) · ⬜ [085 隐写术-2](./085-761a-%E9%9A%90%E5%86%99%E6%9C%AF-2/README.md) · ⬜ [087 循环&递归-2](./087-7620-%E5%BE%AA%E7%8E%AF%26%E9%80%92%E5%BD%92-2/README.md) · ⬜ [088 贝塞尔曲线-1](./088-7623-%E8%B4%9D%E5%A1%9E%E5%B0%94%E6%9B%B2%E7%BA%BF-1/README.md) · ⬜ [089 贝塞尔曲线-2](./089-7626-%E8%B4%9D%E5%A1%9E%E5%B0%94%E6%9B%B2%E7%BA%BF-2/README.md) · ⬜ [090 数据挖掘-2](./090-7629-%E6%95%B0%E6%8D%AE%E6%8C%96%E6%8E%98-2/README.md) |
| 091–100 | ✅ [091 语音识别-1](./091-762c-%E8%AF%AD%E9%9F%B3%E8%AF%86%E5%88%AB-1/README.md) · ⬜ [092 ABTest](./092-762f-ABTest/README.md) · ⬜ [095 春节福利-遗传算法](./095-7638-%E6%98%A5%E8%8A%82%E7%A6%8F%E5%88%A9-%E9%81%97%E4%BC%A0%E7%AE%97%E6%B3%95/README.md) · ✅ [097 拟合-2](./097-763e-%E6%8B%9F%E5%90%88-2/README.md) · ⬜ [100 搜索提示-2](./100-7647-%E6%90%9C%E7%B4%A2%E6%8F%90%E7%A4%BA-2/README.md) |
| 101–110 | ⬜ [102 序列化](./102-764d-%E5%BA%8F%E5%88%97%E5%8C%96/README.md) · ⬜ [103 协同过滤](./103-7650-%E5%8D%8F%E5%90%8C%E8%BF%87%E6%BB%A4/README.md) · ⬜ [104 RPC](./104-7653-RPC/README.md) · ⬜ [107 类型识别-2](./107-765c-%E7%B1%BB%E5%9E%8B%E8%AF%86%E5%88%AB-2/README.md) · ⬜ [108 Markov-1](./108-765f-Markov-1/README.md) · ⬜ [109 时间线-2](./109-7662-%E6%97%B6%E9%97%B4%E7%BA%BF-2/README.md) · ⬜ [110 时间线-1](./110-7665-%E6%97%B6%E9%97%B4%E7%BA%BF-1/README.md) |
| 111–120 | ⬜ [111 千里语输入法](./111-7668-%E5%8D%83%E9%87%8C%E8%AF%AD%E8%BE%93%E5%85%A5%E6%B3%95/README.md) · ⬜ [112 千里码手机](./112-766b-%E5%8D%83%E9%87%8C%E7%A0%81%E6%89%8B%E6%9C%BA/README.md) · ⬜ [114 MySQL-分表分页](./114-7671-MySQL-%E5%88%86%E8%A1%A8%E5%88%86%E9%A1%B5/README.md) · ⬜ [116 帧间压缩-1](./116-7677-%E5%B8%A7%E9%97%B4%E5%8E%8B%E7%BC%A9-1/README.md) · ⬜ [117 帧间压缩-2](./117-767a-%E5%B8%A7%E9%97%B4%E5%8E%8B%E7%BC%A9-2/README.md) · ⬜ [118 topic model](./118-767d-topic%20model/README.md) · ⬜ [119 霍夫曼编码](./119-7680-%E9%9C%8D%E5%A4%AB%E6%9B%BC%E7%BC%96%E7%A0%81/README.md) |
| 121–130 | ⬜ [121 多帧合成](./121-7686-%E5%A4%9A%E5%B8%A7%E5%90%88%E6%88%90/README.md) · ⬜ [122 千里基](./122-7689-%E5%8D%83%E9%87%8C%E5%9F%BA/README.md) |
| 131–140 | ⬜ [136 XSS-2](./136-76b3-XSS-2/README.md) · ⬜ [139 沙盒逃逸](./139-76bc-%E6%B2%99%E7%9B%92%E9%80%83%E9%80%B8/README.md) |
| 141–150 | ✅ [141 Domain](./141-76c2-Domain/README.md) · ⬜ [142 数组压缩](./142-76c5-%E6%95%B0%E7%BB%84%E5%8E%8B%E7%BC%A9/README.md) · ⬜ [143 NoSQL键值存储](./143-76c8-NoSQL%E9%94%AE%E5%80%BC%E5%AD%98%E5%82%A8/README.md) · ⬜ [146 赛码会2-排序](./146-76d1-%E8%B5%9B%E7%A0%81%E4%BC%9A2-%E6%8E%92%E5%BA%8F/README.md) · ⬜ [147 Docker](./147-76d4-Docker/README.md) · ⬜ [148 Dockerfile](./148-76d7-Dockerfile/README.md) · ⬜ [149 悬赏榜](./149-76da-%E6%82%AC%E8%B5%8F%E6%A6%9C/README.md) · ✅ [150 扫地机器人-2（200/200 关）](./150-76dd-%E6%89%AB%E5%9C%B0%E6%9C%BA%E5%99%A8%E4%BA%BA-2/README.md) |

## 技能树与题目元数据

每题 README 顶部的 YAML 记录数字题号、hexid、快照日期、题目开放状态、前置题、计分方式及已查到的作者信息。正文给出完整题面及附件。「题解与验证」收录运行入口、判题记录和本题的题解链接。

「题面」直接取自网页，保留故事、示例、表格和站方勘误。「题解与验证」及存档说明另列。同步脚本通过 `curl` 读取公开题页。用 Python 3 在仓库内建立虚拟环境后，可逐题对照原文。省略题号会核对全部现站题目。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install beautifulsoup4 'markdownify==1.2.4' 'PyYAML>=6,<7'
.venv/bin/python tools/sync_statements.py 8 29 134
.venv/bin/python tools/sync_statements.py --write 29
```

已有题页 HTML 快照时，加 `--cache-dir 目录` 可离线核对或写入，文件按三位题号命名，如 `029.html`。

附件原网址、对应的本地路径、字节数和 SHA-256 收录在[资源清单](./assets/resources.json)。分段响应注明请求的字节范围，失效的原站文件保留采集时的 HTTP 状态。

前置题字段 `prerequisites` 列出技能树中指向该题的箭头起点。`[]` 表示图上可确认没有入边，`null` 表示缺少可核验的前置关系。箭头表示图中的关系，实际提交条件以题页为准。第 093 题的前置关系来自旧站截图。

修改题目元数据后，从仓库根目录运行以下命令重建 SVG 和 HTML。生成器使用 Python 3、PyYAML 及 Graphviz 的 `twopi`，浏览成品可直接离线进行。

```sh
python3 -m venv .venv
.venv/bin/python -m pip install 'PyYAML>=6,<7'
.venv/bin/python tools/build_skill_tree.py
```

普通题的 `points` 是采集时题页显示的分值。每道普通题有 1,000 分，由当时答对的人均分，站点每 5 分钟重算。用户总积分保留两位小数。旧站快照按其原日期记录。最优化题按本题成绩排名，榜首通常为 500 分，其余名次逐次减半。具体指标和并列规则见各题说明。[官方积分说明](https://qlcoder.app/help#collapseFive)

第 044 题现有 1,000 关，每关 1 分，前 50 关提供演示。第 080 题现有 61 关，第 x 关得 x/2 分。第 150 题现有 200 关，每关 5 分。第 050、114 题在技能树截图中标为只读，采集当天登录后的题页均已提供提交入口。

第 090 题按准确率列榜，题面称按最优化计分，本次页首同时显示 55.56 积分，现有资料不足以确认个人分值的结算方式。第 095 题按十组布局总分排名，春节活动已暂停，采集时榜单为空。

## 题解目录

每道题的 `question/` 保存原题附件，新写的可运行解法放在 `solution/`。已有解法的代码位置和运行命令见各题 README。需要展开推导、对比多种解法或记录实验时，在题目下建 `writeups/`，从 README 的「题解与验证」链接到具体文章。

单篇题解按思路命名，例如 [025 的位集动态规划](./025-7566-老王装货/writeups/bitset-dp.md)。同一题可并列收录多篇。某种思路有配图、示例代码或数据表时，可以放进 `writeups/<approach>/`，让该目录的 `README.md` 串起相关材料。例如 [052 的分段识曲记录](./052-75b7-BGM/writeups/audio-identification/README.md) 附有[逐段核对表](./052-75b7-BGM/writeups/audio-identification/track-list.md)。

## 运行题解

优先进入题目目录，按它的 README 运行。原始输入一般放在 `question/`，不同题目可使用不同语言。例如在仓库根目录执行以下命令，第 5 题会读取 `question/uv.txt`，输出 `57856`。

```sh
(cd '005-752a-访客统计' && node uv.js)
```

Rust 题解采用根 Cargo workspace，每题一个 crate，共用 `Cargo.lock` 和 `target/`。第 56 题只依赖 Rust 标准库，下面的命令将 BWT 输出直接交给 OpenSSL 计算 MD5。

```sh
cargo run --offline --release --quiet -p ql056 | openssl dgst -md5
```

Python、Node.js 等题目按需在本题安装额外依赖。需要编译的题目会在各自的 README 中给出命令。编译产物和本地依赖目录已加入 Git 忽略规则，原题提供的字节码、可执行文件和压缩包保留在 `question/`。
