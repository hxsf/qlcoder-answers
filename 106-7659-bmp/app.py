import struct
from pathlib import Path

source = Path(__file__).parent / "question/145752260153647.bmp"
data = source.read_bytes()
offset, = struct.unpack_from("<I", data, 10)
width, height = struct.unpack_from("<ii", data, 18)
depth, = struct.unpack_from("<H", data, 28)
if depth != 7 or width % 32:
    raise ValueError("Expected the 7-bit, row-aligned puzzle image")

header = bytearray(data[:offset])
bits = "".join(f"{value:08b}" for value in data[offset:])
pixels = bytes(int(bits[i:i + depth], 2) for i in range(0, len(bits), depth))
if len(pixels) != width * abs(height):
    raise ValueError("Pixel count disagrees with the bitmap dimensions")
struct.pack_into("<H", header, 28, 8)
struct.pack_into("<I", header, 34, len(pixels))
struct.pack_into("<I", header, 2, len(header) + len(pixels))
Path("repaired.bmp").write_bytes(header + pixels)
