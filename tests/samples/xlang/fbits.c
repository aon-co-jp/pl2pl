#include <stdio.h>

int main(void) {
    int a = 6;
    int b = 3;
    int i;
    int c;

    printf("%d %d %d\n", a & b, a | b, a ^ b);
    printf("%d %d %d\n", a << 3, -40 >> 2, ~a);
    printf("%d %d\n", a + b & 4, a >> 1 & 1);
    c = (a & 0x0F) % 4 + (1 << 2 | 1);
    printf("%d %d\n", c, (a - b - 1) | (c - (b - 1)) * 2);
    for (i = 0; i < 20; i++) {
        if ((i & 3) == 0 && (i & 4) != 0) {
            printf("%d\n", i >> 1);
        }
    }
    if (a & 2) {
        printf("two\n");
    } else if (~a & 8) {
        printf("eight\n");
    }
    c = 13;
    while (c & 1) {
        c = c >> 1;
    }
    if (!(c & 4) || (a & 4 && b > 0)) {
        printf("%d\n", c);
    }
    return 0;
}
