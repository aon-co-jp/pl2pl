#include <stdio.h>

void dump(int v) {
    char b[64];
    printf("%u|%8u|%-8u|%08u|\n", v, v, v, v);
    sprintf(b, "<%u %12u>", v, v);
    printf("%s\n", b);
}

void wide(long v) {
    char b[64];
    printf("%lu|%24lu|%-22lu|\n", v, v, v);
    sprintf(b, "<%lu>", v);
    printf("%s\n", b);
}

int main(void) {
    long big = 987654321098;
    dump(0);
    dump(42);
    dump(-1);
    dump(-2147483647);
    wide(0);
    wide(big);
    wide(-big);
    wide(-1);
    return 0;
}
