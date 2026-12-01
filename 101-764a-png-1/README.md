---
id: 101
hexid: 764a
title: png-1
source: https://qlcoder.app/task/764a
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 84
points: 55.56
scoring: 题页显示积分
author_note_links:
- http://weibo.com/jiuyantechnology
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 公司目前正在上市路演中，有兴趣的coder欢迎砸简历过来。爱图购 & IN招聘： http://weibo.com/jiuyantechnology
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# png-1

## 题面

作为一个图片分享网站，in的90%以上的流量消耗来自于图片，如何在不降低清晰度的情况下尽可能压缩图片的大小，是一个图片分享网站永恒的话题。**如果把1张1m的图片压缩至500k，那么in每年的服务器流量费用将只有原来的50%，同时还能节约广大用户的移动流量。**

png全称Portable Network Graphics。是目前非常优秀的图片存储方式，相比于jpeg，其实际占用的存储空间约为jpeg的70%。具体的介绍大家可查阅维基百科：<https://zh.wikipedia.org/wiki/PNG>。

关于png格式的压缩，有非常多很有技术含量的工作。在这里先不一一展开。

[tinypng](https://tinypng.com/)是一个专业的png图片压缩网站。

一张208.9kb的图片在不降低主体清晰度的情况下被压缩成63.9kb。

想要了解这方面的技术细节，首先你需要很清晰的了解[png格式](https://dev.gameres.com/Program/Visual/Other/PNGFormat.htm)。

---

下面有一张标准的png图片，因为被我改动了1个byte，他就不能正常显示了。
复原该png图片你就能看到本题的答案了。
![题图](question/145682845224096.png)

题面最下面那张显示不全的 PNG 就是题目文件（本来就是坏的），请另存下来处理。

## 题解与验证

题面修改了 PNG 的一个字节，需要修复图片后读出答案。PNG 的每一块以 4 字节大端长度开头，紧接着是块类型、数据和 CRC。[原图](question/145682845224096.png) 在偏移 8,333 处的 IDAT 块记录长度为 4,096，导致解析器在错误的位置读 CRC 和下一块长度。将其恢复为 8,192 后，全部 100 个块的 CRC 均通过。

```sh
python3 - <<'PYTHON'
import struct
import zlib
from pathlib import Path

data = bytearray(Path("question/145682845224096.png").read_bytes())
assert data[8335] == 0x10
data[8335] = 0x20
offset = 8
while offset < len(data):
    size, = struct.unpack_from(">I", data, offset)
    end = offset + 8 + size
    expected, = struct.unpack_from(">I", data, end)
    assert zlib.crc32(data[offset + 4:end]) == expected
    offset = end + 4
assert data == Path("145682845224096_corr.png").read_bytes()
PYTHON
```

[修复图](145682845224096_corr.png) 上的答案是 `cutandpaste`，已在新站账户的通关记录中确认。
