#include <stdio.h>
#include <stdlib.h>

int sum(int *a, int n) {
    int s = 0;
    int *p = a;
    int i;
    for (i = 0; i < n; i++) {
        s += *p;
        p++;
    }
    return s;
}

int main(void) {
    int n = 5;
    int *buf = (int *)malloc(n * sizeof(int));
    int i;
    for (i = 0; i < n; i++) {
        buf[i] = (i + 1) * 3;
    }
    printf("sum=%d\n", sum(buf, n));
    int *q = buf + 2;
    *q = 100;
    printf("q=%d buf2=%d\n", *q, buf[2]);
    int x = 7;
    int *px = &x;
    *px = *px + 1;
    printf("x=%d\n", x);
    free(buf);
    return 0;
}
