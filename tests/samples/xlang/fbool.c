#include <stdio.h>

int main(void) {
    int a = 6;
    int b = 3;
    int c = a > b;
    int i;
    int n = 0;

    printf("%d %d %d\n", a == 1, (a | b) != 7, a & 1 == 0);
    printf("%d %d %d\n", c, !a, !!b);
    c = (a > 2) + (b > 2) * 10;
    printf("%d %d\n", c, a > b && b);
    if (a) {
        printf("a\n");
    }
    if (!n && a - 6) {
        printf("no\n");
    } else if (!(a - 6)) {
        printf("zero\n");
    }
    i = 5;
    while (i) {
        n += i > 2;
        i--;
    }
    printf("%d %d\n", n, i);
    n = 12;
    n |= 1;
    n &= 7;
    n ^= 2;
    n <<= 4;
    n >>= 1;
    printf("%d %d\n", n, c == 11 || n < 0);
    return 0;
}
