# -*- coding: utf-8 -*-
# 146 号题本地练习用的 Base（按题面规则重写，不是原站的评测程序）
# 规则依据：题面“取出 8 和 1 比较要 2 次 pop，取出 1 和 2 比较要 4 次 pop”
#           => 一次 compare 的开销 = 两个 item 里较深的那个 position
class Item(object):
    def __init__(self, id, position):
        self.id = id
        self.position = position

class Base(object):
    def __init__(self, items, rank):
        self.items = items
        self._rank = rank                      # id -> 真实名次，选手代码不该读它
        self._pos = dict((it.id, it.position) for it in items)
        self.total_cost = 0

    def compare(self, a, b):                   # True 表示 a < b
        self.total_cost += max(self._pos[a], self._pos[b])
        return self._rank[a] < self._rank[b]
