#include <stdio.h>

char upper(char c) {
    if (c >= 'a' && c <= 'z') {
        return c - 32;
    }
    return c;
}

static signed char next(signed char c) {
    c++;
    return c;
}

int narrow(char a, int b, char z) {
    a += b;
    return a * 1000 + z;
}

char sum(int x, int y) {
    return x + y;
}

void show(char c) {
    printf("<%c:%d>", c, c);
}

int main(void) {
    int i = 0;
    for (i = 'a'; i <= 'e'; i++) {
        putchar(upper(i));
    }
    putchar('\n');
    printf("%d %d %d\n", next(127), next('A'), narrow(100, 100, 300));
    printf("%d %d\n", sum(100, 100), upper(353));
    show('q');
    show(321);
    printf("\n");
    return 0;
}
