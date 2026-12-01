"""Match the five tabs on each side and the colors across each matching seam."""
from collections import defaultdict
from pathlib import Path
import sys
from zipfile import ZipFile

import numpy as np
from PIL import Image

PITCH = 20
COLS, ROWS = 80, 60


def candidates(images):
    """Return (color error, left piece, right piece) for compatible horizontal cuts."""
    rows = np.arange(4, 24)
    mask = (images[:, rows] != 255).any(axis=-1)
    left = mask.argmax(axis=-1)
    right = 27 - mask[:, :, ::-1].argmax(axis=-1)
    by_shape = defaultdict(list)
    usable = mask.any(axis=-1).all(axis=-1)
    for index in np.flatnonzero(usable):
        by_shape[tuple(left[index])].append(index)

    edges = []
    for i in np.flatnonzero(usable):
        border = right[i]
        choices = by_shape.get(tuple(border + 1 - PITCH))
        if not choices:
            continue
        # Compare the two pixels touching on each row, plus the vertical contacts at each tab.
        y1, x1 = list(rows), list(border)
        y2, x2 = list(rows), list(border + 1 - PITCH)
        for k, (before, after) in enumerate(zip(border, border[1:])):
            for x in range(min(before, after) + 1, max(before, after) + 1):
                y1.append(rows[k] + (after > before))
                y2.append(rows[k] + (after < before))
                x1.append(x)
                x2.append(x - PITCH)
        reference = images[i, y1, x1].astype(float)
        neighbors = images[np.array(choices)[:, None], y2, x2].astype(float)
        errors = np.mean((neighbors - reference) ** 2, axis=(1, 2))
        for k in np.argsort(errors)[:3]:
            edges.append((errors[k], i, choices[k]))
    return edges


def ranked_edges(tiles):
    for vertical, images in enumerate([tiles, tiles.swapaxes(1, 2)]):
        matches = candidates(images)
        outgoing, incoming = defaultdict(list), defaultdict(list)
        for error, i, j in matches:
            outgoing[i].append(error)
            incoming[j].append(error)
        for neighbors in (outgoing, incoming):
            for i, errors in neighbors.items():
                neighbors[i] = sorted(errors + [1e8, 1e8])[1]
        for error, i, j in matches:
            ratio = (error + 1) / (min(outgoing[i], incoming[j]) + 1)
            yield ratio * (error + 1) ** 0.25, i, j, vertical


def assemble(tiles):
    groups = {i: {(0, 0): i} for i in range(len(tiles))}
    bounds = {i: (0, 0, 0, 0) for i in groups}
    owner = list(groups)
    position = [(0, 0)] * len(tiles)
    for _, i, j, vertical in sorted(ranked_edges(tiles)):
        a, b = owner[i], owner[j]
        if a == b:
            continue
        dx = position[i][0] - position[j][0] + (vertical == 0)
        dy = position[i][1] - position[j][1] + (vertical == 1)
        if len(groups[a]) < len(groups[b]):
            a, b, dx, dy = b, a, -dx, -dy
        x0, y0, x1, y1 = bounds[a]
        u0, v0, u1, v1 = bounds[b]
        box = (min(x0, u0 + dx), min(y0, v0 + dy), max(x1, u1 + dx), max(y1, v1 + dy))
        if box[2] - box[0] >= COLS or box[3] - box[1] >= ROWS:
            continue
        shifted = {(x + dx, y + dy): piece for (x, y), piece in groups[b].items()}
        if not groups[a].keys().isdisjoint(shifted):
            continue
        for loc, piece in shifted.items():
            position[piece], owner[piece] = loc, a
        groups[a].update(shifted)
        bounds[a] = box
        del groups[b]
    if len(groups) != 1:
        raise ValueError(f"拼图仍分为 {len(groups)} 组")
    group = next(iter(groups.values()))
    x0 = min(x for x, _ in group)
    y0 = min(y for _, y in group)
    return {(x - x0, y - y0): i for (x, y), i in group.items()}


def main(output):
    archive = Path(__file__).parent / "question" / "pieces.zip"
    with ZipFile(archive) as puzzle:
        tiles = np.array([np.array(Image.open(puzzle.open(name)).convert("RGB"))
                          for name in puzzle.namelist()])
    canvas = Image.new("RGB", (COLS * PITCH + 8, ROWS * PITCH + 8), "white")
    for (x, y), i in assemble(tiles).items():
        mask = Image.fromarray((tiles[i] != 255).any(axis=-1))
        canvas.paste(Image.fromarray(tiles[i]), (x * PITCH, y * PITCH), mask)
    canvas.save(output)


if __name__ == "__main__":
    main(sys.argv[1])
