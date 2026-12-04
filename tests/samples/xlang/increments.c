#include <stdio.h>

int twice(int x) {
    return x * 2;
}

int main(void) {
    int a[6] = {0, 0, 0, 0, 0, 0};
    int n = 0;
    int i = 0;
    int k = 5;
    int s = 0;

    a[n++] = 3;
    a[n++] = 4;
    a[++n] = 9;
    s += ++i > 0;
    s = s + twice(k--);
    int m = ++k * 10;
    printf("%d %d %d %d\n", n++, i, k, m);
    printf("--k stays %d\n", --k);
    if (++i > 1) {
        s += a[--n];
    }
    for (i = 0; i < 4; i++) {
        s += a[i];
        a[i] = n--;
    }
    printf("%d %d %d %d %d %d\n", s, n, i, a[0], a[3], k);
    return 0;
}
