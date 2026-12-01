#include <stdio.h>
#include <fstream>
#include <string>
#include <string.h>

int d(int keys[], const char c[], char m[]){
    int clen = strlen(c);
    int i,j;
    for ( i = 0 ; i < clen ; i += 6) {
        unsigned int tmp = 0;
        sscanf(c+i,"%6x",&tmp);
        for(j=0;j<3;++j)
        {
            tmp = (tmp<<17) | (tmp>>7);
            tmp = tmp & ((1<<24) - 1);
            tmp ^= (keys[tmp&3] << 8);
        }
        m[i/2]= ((tmp&0xff0000)>>16);
        m[i/2+1]= ((tmp&0xff00)>>8);
        m[i/2+2]= (tmp &0xff);
        for(j=0;j<3;++j)
        {
            if((m[i/2+j]<32)||(m[i/2+j]>126))
                return 0;
        }
    }
    return 1;
}

int main() {
	int keys[] = {0,0,0,0};//key数组是byte数组,元素的取值范围是0-255
    std::ifstream input("question/cipher.txt");
    std::string text;
    if (!(input >> text) || text.size() != 1968 || text.find_first_not_of("0123456789abcdef") != std::string::npos) {
        fprintf(stderr, "Expected 1968 hexadecimal digits in question/cipher.txt\n");
        return 1;
    }
    char xx[1000] = {};
    for (int i = 122; i < 256; i++) {
        keys[0] = i;
        for (int j = 34; j < 256; j++) {
            keys[1] = j;
            for (int k = 79; k < 256; k++) {
                keys[2] = k;
                for (int l = 23; l < 256; l++) {
                    keys[3] = l;
                    if (d(keys, text.c_str(), xx)) {
	                    printf("%d %d %d %d\n%s\n", keys[0],keys[1], keys[2], keys[3],xx);
                        goto exit;
                    }
                }
            }
        }
    }
    exit:
	// printf("%s\n", xx);
	return 0;
}
