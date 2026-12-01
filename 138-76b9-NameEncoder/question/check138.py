# -*- coding: utf-8 -*-
# 138 号题本地自测（按题面规则重写，不是原站的评测程序）
# 用法：python check138.py   （同目录放 solution.py，里面有 encode 和 decode）
import random
from solution import encode, decode

def one_group(name, nums):
    nums = sorted(set(nums))
    codes = [encode(n) for n in nums]
    assert all(c.isdigit() for c in codes), "编码里只能有数字 0-9"
    assert all(decode(c) == n for c, n in zip(codes, nums)), "decode(encode(n)) 要等于 n"
    assert codes == sorted(codes), "编码按字典序排，要和原来的数按大小排一致"
    rate = sum(map(len, codes)) / float(sum(len(str(n)) for n in nums))
    print("%-22s 膨胀率 %.4f  %s" % (name, rate, "通过" if rate < 1.3 else "不通过（要小于 1.3）"))

random.seed(138)
R = random.randint
one_group("0~10^40 均匀", [R(0, 10**40) for _ in range(20000)])
one_group("位数 1~41 均匀", [R(0, 10**R(0, 40)) for _ in range(20000)])
one_group("位数 1~21 均匀", [R(0, 10**R(0, 20)) for _ in range(20000)])
one_group("边界值", [0, 1, 9, 10, 10**40] + [10**k + d for k in range(1, 40) for d in (-1, 0, 1)])
