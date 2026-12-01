import struct
import subprocess
import sys
from array import array
from collections import deque
from pathlib import Path


source = Path(__file__).parent / "question/145284816889895.png"
with source.open("rb") as image:
    width, height = struct.unpack_from(">II", image.read(24), 16)
rgb = subprocess.check_output(["magick", str(source), "-depth", "8", "rgb:-"])

# 用一圈空白像素作边界，四邻域在图像边缘也不会绕到相邻的行。
stride = width + 2
size = stride * (height + 2)
neighbors = (-stride, stride, -1, 1)
foreground = bytearray(size)
colors = bytearray(size)
for y in range(height):
    row = (y + 1) * stride + 1
    for x in range(width):
        offset = 3 * (y * width + x)
        r, g, b = rgb[offset:offset + 3]
        pos = row + x
        foreground[pos] = max(g, b) >= 70
        if abs(r - 35) <= 48 and abs(g - 182) <= 48 and abs(b - 153) <= 48:
            colors[pos] = 1
        elif min(r, g, b) >= 207:
            colors[pos] = 2

# 求从中心沿螺旋到每个前景像素的最短步数。
center = (height // 2 + 1) * stride + width // 2 + 1
steps = array("i", [-1]) * size
steps[center] = 0
queue = deque([center])
while queue:
    pos = queue.popleft()
    for delta in neighbors:
        nxt = pos + delta
        if foreground[nxt] and steps[nxt] == -1:
            steps[nxt] = steps[pos] + 1
            queue.append(nxt)

# 每个同色色块代表一位，平均步数决定它在螺旋上的次序。
regions = []
for start, color in enumerate(colors):
    if color == 0:
        continue
    colors[start] = 0
    queue.append(start)
    area = distance_sum = 0
    while queue:
        pos = queue.popleft()
        area += 1
        distance_sum += steps[pos]
        for delta in neighbors:
            nxt = pos + delta
            if colors[nxt] == color:
                colors[nxt] = 0
                queue.append(nxt)
    if area >= 5:
        regions.append((distance_sum / area, color - 1))

bits = "".join(str(bit) for _, bit in sorted(regions))
if len(bits) % 8:
    raise ValueError(f"位数 {len(bits)} 不是 8 的倍数")
sys.stdout.buffer.write(int(bits, 2).to_bytes(len(bits) // 8, "big"))
