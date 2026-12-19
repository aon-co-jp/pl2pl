#include <stdio.h>
#include <string.h>

int main() {
    char src[4] = "abc";
    char dst[4] = {0};
    memcpy(dst, src, 4);
    printf("%s\n", dst);
    return 0;
}
