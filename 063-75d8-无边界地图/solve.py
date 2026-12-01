from collections import Counter
from itertools import combinations, product


NEIGHBORS = [(dx, dy) for dx, dy in product((-1, 0, 1), repeat=2) if dx or dy]
INITIAL = {(1, 0), (2, 0), (0, 1), (1, 1), (1, 2)}


def step(live):
    counts = Counter((x + dx, y + dy) for x, y in live for dx, dy in NEIGHBORS)
    return {cell for cell, n in counts.items() if n == 3 or (n == 2 and cell in live)}


def components(live):
    remaining = live.copy()
    while remaining:
        group = [remaining.pop()]
        for x, y in group:
            near = {p for p in remaining if max(abs(p[0] - x), abs(p[1] - y)) <= 3}
            remaining -= near
            group.extend(near)
        yield set(group)


def periodic_tail(live):
    # A component may translate after four generations (a glider).
    objects = []
    totals = [0] * 4
    for group in components(live):
        phases = [group]
        for _ in range(4):
            phases.append(step(phases[-1]))
        dx, dy = (b - a for a, b in zip(min(group), min(phases[4])))
        assert phases[4] == {(x + dx, y + dy) for x, y in group}
        objects.append((phases, (dx, dy)))
        for k in range(4):
            totals[k] += len(phases[k])

    # On at least one axis the two one-cell neighborhoods are already
    # disjoint, and the gap will never shrink in subsequent periods.
    for (a, va), (b, vb) in combinations(objects, 2):
        for k in range(4):
            separated = False
            for axis in (0, 1):
                ca = [p[axis] for p in a[k]]
                cb = [p[axis] for p in b[k]]
                separated |= (min(cb) - max(ca) > 2 and vb[axis] >= va[axis])
                separated |= (min(ca) - max(cb) > 2 and va[axis] >= vb[axis])
            assert separated, "Components can interact again"
    return totals


def main():
    live = INITIAL
    best_generation, best_count = 0, len(live)
    for generation in range(1, 1501):
        live = step(live)
        if len(live) > best_count:
            best_generation, best_count = generation, len(live)
    assert max(periodic_tail(live)) <= best_count
    print(f"{best_generation}-{best_count}")


if __name__ == "__main__":
    main()
