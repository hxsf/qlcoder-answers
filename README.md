# 千里码题解

这里收录原千里码（`qlcoder.com`）的 44 道题及解题记录。其中 36 道有复活站题面，另外 8 道根据旧站快照、原题仓库和同期作答记录整理。目录名采用 `数字ID-hexid-题目名字/`。数字 ID 至少三位，hexid 对应题面网址的最后一段。[千里码复活站](https://qlcoder.app)

## 原有题解与判题进度

截至 2026-12-01，表中前四组的 31 道已通过新站判题。后两组分别列出新站未通过或暂停的 5 道、仅存旧站记录的 8 道。每题 README 记录了本地复现方法和已有判定。

| 类别 | 题目 |
| --- | --- |
| 数据统计与文本处理 | [005 访客统计](./005-752a-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A1/README.md) · [012 商品数量-1](./012-753f-%E5%95%86%E5%93%81%E6%95%B0%E9%87%8F-1/README.md) · [013 商品数量-2](./013-7542-%E5%95%86%E5%93%81%E6%95%B0%E9%87%8F-2/README.md) · [037 访客统计2](./037-758a-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A12/README.md) · [042 新词发现](./042-7599-%E6%96%B0%E8%AF%8D%E5%8F%91%E7%8E%B0/README.md) · [047 访客统计3](./047-75a8-%E8%AE%BF%E5%AE%A2%E7%BB%9F%E8%AE%A13/README.md) · [098 搜索提示-1](./098-7641-%E6%90%9C%E7%B4%A2%E6%8F%90%E7%A4%BA-1/README.md) · [105 类型系统-1](./105-7656-%E7%B1%BB%E5%9E%8B%E7%B3%BB%E7%BB%9F-1/README.md) · [128 IP库](./128-769b-IP%E5%BA%93/README.md) |
| 图像、文件与编码 | [016 断点续传](./016-754b-%E6%96%AD%E7%82%B9%E7%BB%AD%E4%BC%A0/README.md) · [020 字符识别](./020-7557-%E5%AD%97%E7%AC%A6%E8%AF%86%E5%88%AB/README.md) · [021 文件管理](./021-755a-%E6%96%87%E4%BB%B6%E7%AE%A1%E7%90%86/README.md) · [040 缺失的后缀](./040-7593-%E7%BC%BA%E5%A4%B1%E7%9A%84%E5%90%8E%E7%BC%80/README.md) · [043 拼图](./043-759c-%E6%8B%BC%E5%9B%BE/README.md) · [051 smaller than smaller](./051-75b4-smaller%20than%20smaller/README.md) · [056 smallest](./056-75c3-smallest/README.md) · [101 png-1](./101-764a-png-1/README.md) · [106 bmp](./106-7659-bmp/README.md) · [113 File in File](./113-766e-File%20in%20File/README.md) · [115 抓包-2](./115-7674-%E6%8A%93%E5%8C%85-2/README.md) · [138 NameEncoder](./138-76b9-NameEncoder/README.md) |
| 算法、调试与服务 | [038 java反编译](./038-758d-java%E5%8F%8D%E7%BC%96%E8%AF%91/README.md) · [061 历史密文-1](./061-75d2-%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-1/README.md) · [070 历史密文-2](./070-75ed-%E5%8E%86%E5%8F%B2%E5%AF%86%E6%96%87-2/README.md) · [086 循环&递归-1](./086-761d-%E5%BE%AA%E7%8E%AF%26%E9%80%92%E5%BD%92-1/README.md) · [094 GDB](./094-7635-GDB/README.md) · [096 拟合-1](./096-763b-%E6%8B%9F%E5%90%88-1/README.md) · [099 分布式-1](./099-7644-%E5%88%86%E5%B8%83%E5%BC%8F-1/README.md) · [120 RSA](./120-7683-RSA/README.md) |
| 前端代码评测 | [144 CSS图灵完备](./144-76cb-CSS%E5%9B%BE%E7%81%B5%E5%AE%8C%E5%A4%87/README.md) · [145 Sass](./145-76ce-Sass/README.md) |
| 新站未通过或暂停 | [017 我从哪里来](./017-754e-%E6%88%91%E4%BB%8E%E5%93%AA%E9%87%8C%E6%9D%A5/README.md) · [026 动态爬虫](./026-7569-%E5%8A%A8%E6%80%81%E7%88%AC%E8%99%AB/README.md) · [034 喜刷刷](./034-7581-%E5%96%9C%E5%88%B7%E5%88%B7/README.md) · [134 Headless爬虫](./134-76ad-Headless%E7%88%AC%E8%99%AB/README.md) · [135 XSS-1](./135-76b0-XSS-1/README.md) |
| 仅有旧站记录 | [093 Reconnaissance](./093-7632-Reconnaissance/README.md) · [124 Quick Start](./124-768f-Quick%20Start/README.md) · [125 CodeReview](./125-7692-CodeReview/README.md) · [127 RPC](./127-7698-RPC/README.md) · [129 ChineseTrie](./129-769e-ChineseTrie/README.md) · [131 git-bisect](./131-76a4-git-bisect/README.md) · [137 CodeReview-2](./137-76b6-CodeReview-2/README.md) · [140 持久化计数器](./140-76bf-%E6%8C%81%E4%B9%85%E5%8C%96%E8%AE%A1%E6%95%B0%E5%99%A8/README.md) |

旧站第 127 题与新站第 104 题都叫 RPC。前者使用 Thrift，后者使用 Protocol Buffers，两题接口不同。第 093 题保留了旧站题页的分值与作者信息，第 124 和第 131 题沿用历史目录名。[第 093 题的旧站快照](https://web.archive.org/web/20160531081625/http://www.qlcoder.com:80/task/7632)

## 技能树与题目元数据

每题 README 顶部的 YAML 记录数字题号、hexid、快照日期、题目开放状态、前置题、计分方式及已查到的作者信息。正文给出题面及附件，原有解题记录接在“题解与验证”一节。

前置题字段 `prerequisites` 列出技能树中指向该题的箭头起点。`[]` 表示图上可确认没有入边，`null` 表示缺少可核验的前置关系。箭头表示图中的关系，实际提交条件以题页为准。第 093 题的前置关系来自旧站截图。

普通题的 `points` 是采集时题页显示的分值。每道普通题有 1,000 分，由当时答对的人均分，站点每 5 分钟重算。用户总积分保留两位小数。旧站快照按其原日期记录。最优化题按本题成绩排名，榜首通常为 500 分，其余名次逐次减半。具体指标和并列规则见各题说明。[官方积分说明](https://qlcoder.app/help#collapseFive)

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
