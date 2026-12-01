// 千里码「历史密文-2」的加密代码，C++ 版。
//
// 做法：明文每 3 个字节一组，按先后顺序拼成一个 24 位的数 temp，
// 用 key 搅 3 轮，再把 temp 写成 6 位十六进制。最后一组不足 3 个字节时补 0。
#include <cstdio>
#include <string>
using namespace std;

string encrypt(const string &text, const unsigned char keys[4])
{
    string result;
    char buf[8];
    for (size_t i = 0; i < text.size(); i += 3)
    {
        int temp = 0;
        for (size_t k = 0; k < 3; k++)
        {
            temp <<= 8;
            if (i + k < text.size())
                temp |= (unsigned char)text[i + k];
        }
        for(int j=0;j<3;j++)
        {
            temp^=(keys[temp&3]<<8);
            temp=(temp<<7)|(temp>>17);
            temp&= ((1<<24)-1);
        }
        snprintf(buf, sizeof(buf), "%06x", temp);
        result += buf;
    }
    return result;
}

int main()
{
    unsigned char keys[4] = {11, 22, 33, 44};
    // 输出 5b0dcfc68c8d58e9c5680e4c
    printf("%s\n", encrypt("hello,world!", keys).c_str());
    return 0;
}
