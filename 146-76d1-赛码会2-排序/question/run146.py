# -*- coding: utf-8 -*-
# 146 号题本地自测（按题面规则重写，数据的分法和线上评测一样：10 组，长度 100、200……1000）
# 用法：python run146.py [seed]   （同目录放 Base.py 和你的 Answer.py）
import random, sys, time
from Base import Item, Base
from Answer import Answer

random.seed(int(sys.argv[1]) if len(sys.argv) > 1 else 146)
total = 0
for n in range(100, 1001, 100):
    ids = random.sample(range(1, 1000001), n)          # 编号 1~100w，不重复
    pos = list(range(1, n + 1)); random.shuffle(pos)   # 栈上的位置 1..n
    order = list(range(n)); random.shuffle(order)      # 藏起来的真实名次
    rank = dict(zip(ids, order))
    items = [Item(i, p) for i, p in zip(ids, pos)]
    ans = Answer(items, rank)
    t = time.time()
    out = ans.solve(list(items))
    ok = len(out) == n and [rank[it.id] for it in out] == list(range(n))
    print("n=%-5d %s  pop=%d  time=%.2fs" % (n, "Accepted" if ok else "WA", ans.total_cost, time.time() - t))
    if not ok:
        sys.exit(1)
    total += ans.total_cost
print("10 组都对，一共 pop %d 次" % total)
