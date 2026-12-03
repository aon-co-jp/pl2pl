#include <stdio.h>

int up(int c) {
    if (c >= 'a' && c <= 'z') {
        return c - 32;
    }
    return c;
}

int main(void) {
    int c;
    int lines = 0;
    int digits = 0;
    int first = getchar();

    if (first != EOF) {
        printf("first=%d EOF\n", first);
    }
    while ((c = getchar()) != EOF && c != '!') {
        if (c == '\n') {
            lines++;
            putchar(c);
            continue;
        }
        if (c >= '0' && c <= '9') {
            digits += c - '0';
        }
        putchar(up(c));
    }
    printf("\nlines=%d digits=%d\n", lines, digits);
    c = getchar();
    while (c != EOF) {
        putchar(c);
        c = getchar();
    }
    return 0;
}
