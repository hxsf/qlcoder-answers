// 千里码「历史密文-2」的加密代码，Java 版。
//
// 做法：明文每 3 个字节一组，按先后顺序拼成一个 24 位的数 temp，
// 用 key 搅 3 轮，再把 temp 写成 6 位十六进制。最后一组不足 3 个字节时补 0。
//
// 运行：java 75ed.java（Java 11 及以上），或者 javac 75ed.java && java Encrypt
class Encrypt {

    static String encrypt(byte[] text, byte[] keys) {
        StringBuilder result = new StringBuilder();
        for (int i = 0; i < text.length; i += 3) {
            int temp = 0;
            for (int k = 0; k < 3; k++) {
                temp <<= 8;
                if (i + k < text.length) {
                    temp |= text[i + k] & 0xff;
                }
            }
            for (int j = 0; j < 3; j++) {
                // Java 的 byte 带符号，& 0xff 把它当成 0–255 来用
                temp ^= ((keys[temp&3] & 0xff) << 8);
                temp = (temp << 7) | (temp >> 17);
                temp &= ((1 << 24) - 1);
            }
            result.append(String.format("%06x", temp));
        }
        return result.toString();
    }

    public static void main(String[] args) throws Exception {
        byte[] keys = {11, 22, 33, 44};
        // 输出 5b0dcfc68c8d58e9c5680e4c
        System.out.println(encrypt("hello,world!".getBytes("UTF-8"), keys));
    }
}
