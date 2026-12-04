#include <stdio.h>
#include <string.h>

int main(void) {
    char b[128];
    int n = -42;
    int k = 48879;
    long big = 1234567890123;
    int i;
    sprintf(b, "%x %X %o|%x %X", k, k, k, n, 0);
    printf("%s\n", b);
    sprintf(b, "[%8x][%-8X][%08x][%2o]", k, k, k, k);
    printf("%s\n", b);
    sprintf(b, "%lx %lX|%16lx|", big, big, big);
    printf("%s\n", b);
    for (i = 0; i < 3; i++) {
        sprintf(b, "<%c%c|%3c|%-3c|>", 65 + i, 'z', 'q', 97 + i);
        printf("%s %d\n", b, (int)strlen(b));
    }
    return 0;
}
