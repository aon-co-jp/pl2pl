#include <stdio.h>

int shift(int x) {
    char c = x;
    c += 1;
    return c;
}

int main(void) {
    char c = 'a';
    signed char d;
    char e = 120; // wraps below
    int i = 0;

    d = c;
    for (i = 0; i < 6; i++) {
        putchar(c);
        c++;
    }
    putchar('\n');
    --c;
    d -= 40;
    printf("%c %d %d\n", c, c, d);
    for (i = 0; i < 12; i++) {
        e++;
        printf("%d ", e);
    }
    printf("\n");
    e = 200;
    d *= 3;
    printf("%d %d %d %d\n", e, d, shift(127), shift('A'));
    for (char k = 'x'; k <= 'z'; k++) {
        putchar(k);
    }
    putchar('\n');
    if (c == 'f') {
        printf("f\n");
    }
    return 0;
}
