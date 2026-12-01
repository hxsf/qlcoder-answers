from collections import Counter
from pathlib import Path
from struct import Struct

# 每条记录保存一个 /24 地址段，第三、四字节是大端城市编号。
record = Struct(">2xHx")
data = (Path(__file__).resolve().parents[1] / "question/ip.data").read_bytes()
counts = Counter(city for (city,) in record.iter_unpack(data))
print(",".join(str(counts[city] * 256) for city in (242, 29, 133, 75)))
