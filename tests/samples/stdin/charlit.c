#include <stdio.h>
#include <string.h>

int count(int c) {
    if (c >= 'a' && c <= 'z') {
        return c - 'a' + 'A';
    }
    return c;
}

int main(void) {
    char out[64];
    int i = 0;
    int q = '\'';
    int brace = '{';

    // it's a comment with 'quotes'
    for (i = 'a'; i <= 'e'; i++) {
        putchar(i);
        putchar(count(i));
        putchar(',');
    }
    putchar('\n');
    putchar(q);
    putchar(brace);
    putchar('}');
    putchar('\\');
    putchar('"');
    putchar('\t');
    putchar('.');
    putchar('\n');
    printf("%d %d %d %c|'x'|\n", 'A', '\n', '0' + 5, 'Z');
    sprintf(out, "%c%3c%-3c|", ',', '\\', '"');
    printf("%s\n", out);
    if (brace == '{') {
        printf("brace\n");
    }
    return 0;
}
