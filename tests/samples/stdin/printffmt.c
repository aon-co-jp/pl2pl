#include <stdio.h>
#include <string.h>

int main(void) {
    int n = 42;
    long big = -7;
    double x = 3.14159;
    int i = 0;

    printf("[%05d][%-5d][%+d][% d]\n", n, n, n, n);
    printf("[%x][%08X][%u][%o]\n", n, n, n, n);
    printf("[%c][%c%c]\n", 'a', 65 + 1, 'z');
    printf("[%e][%.3g][%G][%-10.2f|]\n", x, x, x, x);
    printf("[%6s][%-6s|][%.2s]\n", "ab", "cd", "efgh");
    printf("%-8ld|%+.2f %% \"q\"\n", big, x);
    for (i = 0; i < 3; i++) {
        printf("%02d:", i);
    }
    printf("\n");
    printf("%d %s %.2f %5d\n", n, "plain", x, n);
    return 0;
}
