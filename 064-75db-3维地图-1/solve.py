"""Enumerate exact covers of the cube by all nine labeled polycubes."""

from itertools import permutations, product


# Each tuple lists the layers from bottom to top, with rows separated by "/".
PIECES = [
    ("1001/1111/1000",),
    ("110/110/010", "000/000/011"),
    ("0011/1111", "0000/0001"),
    ("1111/1110",),
    ("1110/1011/1000",),
    ("0010/1111", "0010/0110"),
    ("1100/0111/1100",),
    ("011/111", "000/110"),
    ("1100/0111", "1100/0000"),
]


def orientations(layers):
    cells = [(x, y, z) for z, layer in enumerate(layers)
             for y, row in enumerate(layer.split("/"))
             for x, bit in enumerate(row) if bit == "1"]
    shapes = set()
    for axes in permutations(range(3)):
        inversions = sum(a > b for i, a in enumerate(axes) for b in axes[i + 1:])
        for signs in product((-1, 1), repeat=3):
            if signs[0] * signs[1] * signs[2] != (-1) ** inversions:
                continue
            rotated = [tuple(s * cell[a] for s, a in zip(signs, axes)) for cell in cells]
            origin = tuple(map(min, zip(*rotated)))
            shapes.add(tuple(sorted(tuple(n - m for n, m in zip(c, origin)) for c in rotated)))
    return shapes


def solve():
    # Columns 0..63 are cells, columns 64..72 are single-use pieces.
    columns = [0] * 73
    placements = []
    for piece, layers in enumerate(PIECES, 1):
        for shape in orientations(layers):
            bounds = [range(4 - max(c[a] for c in shape)) for a in range(3)]
            for i, j, k in product(*bounds):
                cells = [16 * (x + i) + 4 * (y + j) + z + k for x, y, z in shape]
                used = [*cells, 63 + piece]
                for col in used:
                    columns[col] |= 1 << len(placements)
                value = piece * sum(10 ** (63 - c) for c in cells)
                placements.append((used, value))

    conflicts = []
    for used, _ in placements:
        mask = 0
        for col in used:
            mask |= columns[col]
        conflicts.append(mask)

    count = total = 0

    def visit(remaining, available, value):
        nonlocal count, total
        if not remaining:
            count += 1
            total += value
            return
        options = min((columns[c] & available for c in remaining), key=int.bit_count)
        while options:
            bit = options & -options
            options ^= bit
            index = bit.bit_length() - 1
            used, amount = placements[index]
            visit(remaining.difference(used), available & ~conflicts[index], value + amount)

    visit(set(range(len(columns))), (1 << len(placements)) - 1, 0)
    return count, total


if __name__ == "__main__":
    count, total = solve()
    print(f"方案数 {count}")
    print(total)
