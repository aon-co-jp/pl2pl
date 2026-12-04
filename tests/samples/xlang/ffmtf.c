#include <stdio.h>

int main(void) {
    char b[128];
    double vals[8] = {0.0, 0.5, -0.5, 2.5, 3.14159265, -1234.5678, -0.001, 1000000.125};
    int i;
    for (i = 0; i < 8; i++) {
        double d = vals[i];
        sprintf(b, "%f|%.2f|%.0f|%8.3f|%-10.1f|%08.2f|", d, d, d, d, d, d);
        printf("%s\n", b);
        printf("[%+.3f][% .1f][%-9.2f] %x %c\n", d, d, d, i * 99, 'a' + i);
        printf("[%+09.2f]\n", d);
    }
    return 0;
}
