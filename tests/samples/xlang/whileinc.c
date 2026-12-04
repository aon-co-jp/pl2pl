#include <stdio.h>

int main(void) {
    int i = 0;
    int n = 5;
    int s = 0;
    int k = 4;
    int j = 10;

    while (i++ < n) {
        if (i == 2) {
            continue;
        }
        s += i;
    }
    printf("%d %d\n", i, s);
    while (--j > 3)
        s += j;
    printf("%d %d\n", j, s);
    while (k--) {
        s = s * 2;
    }
    printf("%d %d\n", k, s);
    i = 0;
    while (++i < 20) {
        if (i > 6) {
            break;
        }
    }
    printf("%d\n", i);
    return 0;
}
