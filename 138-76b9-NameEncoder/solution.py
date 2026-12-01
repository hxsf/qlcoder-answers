from bisect import bisect_right
from itertools import accumulate


# Number of three-digit prefixes reserved for each input length, in order.
WIDTHS = [1, 1, 8] + [57] * 17 + [1] * 20
STARTS = [0, *accumulate(WIDTHS)]
LOWER = [0] + [10**n for n in range(1, 41)]


def forest_shape(count, width):
    # Each root has 'base' nodes above the deepest layer, with room for
    # 'capacity' more on that layer. Fill the last layer from left to right.
    base, capacity = 0, 1
    while width * (base + capacity) < count:
        base += capacity
        capacity *= 10
    return base, capacity, count - width * base


SHAPES = [forest_shape(LOWER[n + 1] - LOWER[n], width)
          for n, width in enumerate(WIDTHS)]


def encode(num):
    if num < 0:
        raise ValueError("expected a nonnegative integer")
    if num >= LOWER[-1]:
        if num == LOWER[-1]:
            return "999"
        digits = str(num - LOWER[-1])
        return "999" + "9" * (len(digits) - 1) + "0" + digits

    n = bisect_right(LOWER, num) - 1
    rank = num - LOWER[n]
    base, capacity, extra = SHAPES[n]
    parts = []
    while True:
        # The sibling subtrees comprise full ones, at most one partial one,
        # and ones with no leaves on the deepest layer.
        full, remainder = divmod(extra, capacity)
        full_end = full * (base + capacity)
        partial_end = full_end + base + remainder
        if rank < full_end:
            child, rank = divmod(rank, base + capacity)
            extra = capacity
        elif rank < partial_end:
            child, rank, extra = full, rank - full_end, remainder
        else:
            child, rank = divmod(rank - partial_end, base)
            child += full + 1
            extra = 0
        parts.append(str(child) if parts else str(STARTS[n] + child).zfill(3))
        if rank == 0:
            return "".join(parts)
        rank -= 1  # The current prefix is itself a valid name.
        base, capacity = (base - 1) // 10, capacity // 10


def decode(code):
    head = int(code[:3])
    if head == 999:
        if len(code) == 3:
            return LOWER[-1]
        separator = code.index("0", 3)
        return LOWER[-1] + int(code[separator + 1:])

    n = bisect_right(STARTS, head) - 1
    base, capacity, extra = SHAPES[n]
    # Each descent skips one node (the parent) and all earlier siblings.
    rank = LOWER[n] + len(code) - 3
    for child in (head - STARTS[n], *map(int, code[3:])):
        preceding_leaves = min(extra, child * capacity)
        rank += child * base + preceding_leaves
        extra = min(capacity, extra - preceding_leaves)
        base, capacity = (base - 1) // 10, capacity // 10
    return rank


if __name__ == "__main__":
    code = encode(123456)
    print(code, decode(code))
