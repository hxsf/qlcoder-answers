import struct
def write_to_buffer(nums):
    buf = bytearray()
    for n in nums:
        bytes = struct.pack('i', n)
        buf.extend(bytes)
    return buf


def read_from_buffer(buf):
    nums = []
    ll = len(buf)
    for i in range(0, ll, 4):
        n, = struct.unpack('i', buf[i:i+4])
        nums.append(n)
    return nums
