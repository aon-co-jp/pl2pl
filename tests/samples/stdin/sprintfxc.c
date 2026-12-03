#include <stdio.h>
#include <string.h>

int main(void) {
    char out[128];
    int n = 255;
    int neg = -42;
    long big = -1;
    long long huge = 81985529216486895LL;
    int letter = 72;
    int i = 0;

    sprintf(out, "[%x][%X][%08x][%-6x][%4X]", n, n, n, n, n);
    printf("%s\n", out);
    sprintf(out, "[%x][%lx][%llX][%0lx]", neg, big, huge, huge);
    printf("%s\n", out);
    sprintf(out, "[%c][%c][%3c][%-3c][%c]", letter, 'i', 'j', letter + 1, ' ');
    printf("%s\n", out);
    for (i = 0; i < 5; i++) {
        sprintf(out, "%c%c:%02x", 65 + i, 'a', i * 100);
        printf("%s\n", out);
    }
    return 0;
}
