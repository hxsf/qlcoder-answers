# -*- coding: utf-8 -*-
# 千里码「历史密文-2」的加密代码，Python 版（Python 2、3 都能跑）。
#
# 做法：明文每 3 个字节一组，按先后顺序拼成一个 24 位的数 temp，
# 用 key 搅 3 轮，再把 temp 写成 6 位十六进制。最后一组不足 3 个字节时补 0。


def encrypt(text, keys):
    data = bytearray(text)
    result = ''
    for i in range(0, len(data), 3):
        temp = 0
        for k in range(3):
            temp <<= 8
            if i + k < len(data):
                temp |= data[i + k]
        for j in range(3):
            temp ^= (keys[temp&3] << 8)
            temp = (temp << 7) | (temp >> 17)
            temp &= ((1 << 24) - 1)
        result += '%06x' % temp
    return result


if __name__ == '__main__':
    keys = [11, 22, 33, 44]
    # 输出 5b0dcfc68c8d58e9c5680e4c
    print(encrypt(b'hello,world!', keys))
