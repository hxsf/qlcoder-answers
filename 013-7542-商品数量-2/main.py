from bisect import bisect_left, bisect_right, insort
from pathlib import Path

prices = []
stock = {}
total = 0
data = Path(__file__).parent / "question" / "144043063958496.txt"
with data.open() as records:
    for row in records:
        op, first, second = row.split()
        quantity, price = int(first), int(second)
        if op == "query":
            start = bisect_left(prices, quantity)
            end = bisect_right(prices, price)
            total += sum(stock[p] for p in prices[start:end])
        else:
            if price not in stock:
                insort(prices, price)
                stock[price] = 0
            stock[price] += quantity if op == "up" else -quantity
            if stock[price] == 0:
                del stock[price]
                prices.pop(bisect_left(prices, price))

print(total)
