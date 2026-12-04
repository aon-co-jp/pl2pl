#include <stdio.h>

int main(void) {
    int i = 0;
    int n = 5;
    int s = 0;
    int k = 2;

    if (i++ > 0) {
        s = 100;
    } else {
        s = i;
    }
    printf("%d %d\n", i, s);
    if (k--) {
        s += k;
    }
    if (k-- > 5) {
        s = 0;
    }
    printf("%d %d\n", k, s);
    i = 0;
    do {
        s += i;
    } while (i++ < n);
    printf("%d %d\n", i, s);
    do
        s--;
    while (--i > 2);
    printf("%d %d\n", i, s);
    for (i = 0; i < 4; i++) {
        if (n-- > 3) {
            s += n;
        }
    }
    printf("%d %d %d\n", i, n, s);
    return 0;
}
