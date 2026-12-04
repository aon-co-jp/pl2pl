#include <stdio.h>
#include <string.h>

long big(int k) {
    return k * 1000000L * 1000;
}

void row(int k) {
    char line[128];
    sprintf(line, "|%5d|%-5d|%05d|%+d|", k, k, k, k * 7);
    printf("%s %d\n", line, (int)strlen(line));
}

int main(void) {
    char b[128];
    long v = 1234567890123;
    int n = -42;
    sprintf(b, "%ld %12ld|%-12ld|", v, v / 1000, v % 1000);
    printf("%s\n", b);
    sprintf(b, "%d/%3d/% d/%2d", n, n, 7, 12345);
    printf("%s\n", b);
    snprintf(b, 8, "%6d%6d", n, n);
    printf("[%s]\n", b);
    sprintf(b, "%d:%ld", (n + 2) * 3, big(5));
    printf("%s\n", b);
    row(0);
    row(-123456);
    return 0;
}
