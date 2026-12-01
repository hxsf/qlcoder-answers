# -*- coding: utf-8 -*-
# 142 号题本地自测（按题面规则重写，不是原站的评测程序）
# 用法：python check142.py task_142_test1.txt   （同目录放 solution.py）
import sys, time
from solution import write_to_buffer, read_from_buffer

total_bytes = total_ints = 0
t = time.time()
for line in open(sys.argv[1]):
    nums = [int(x) for x in line.split()]
    if not nums:
        continue
    buf = write_to_buffer(list(nums))
    assert isinstance(buf, (bytearray, bytes)), "write_to_buffer 要返回 bytearray"
    assert list(read_from_buffer(buf)) == nums, "read_from_buffer 还原出来的数组和原来不一样"
    print("%7d 个数 -> %8d 字节，压缩比 %.4f" % (len(nums), len(buf), len(buf) / (4.0 * len(nums))))
    total_bytes += len(buf); total_ints += len(nums)
ratio = total_bytes / (4.0 * total_ints)
print("合计压缩比 %.4f，用时 %.1f 秒：%s" % (ratio, time.time() - t, "通过" if ratio <= 0.8 else "不通过（要不超过 0.8）"))
