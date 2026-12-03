#include <stdio.h>
#include <string.h>

int main(void) {
    char out[128];
    char small[10];
    long big = 1234567;
    long long huge = 9000000000LL;
    double x = 3.14159;
    double y = -0.5;
    int n = -42;

    sprintf(out, "[%ld][%lld][%12ld][%-12ld]", big, huge, big, big);
    printf("%s\n", out);
    sprintf(out, "[%5d][%-5d][%05d][%+d][% d]", n, n, n, 7, 7);
    printf("%s\n", out);
    sprintf(out, "[%f][%lf][%.2f][%8.3f][%-8.1f]", x, y, x, y, x);
    printf("%s\n", out);
    sprintf(out, "[%+.4f][%010.2f][%.0f]", x, y, x);
    printf("%s\n", out);
    sprintf(out, "[%6s][%-6s][%.2s][%6.3s]", "ab", "cd", "efgh", "ijklm");
    printf("%s\n", out);
    snprintf(small, sizeof(small), "%8.3f|%ld", x, big);
    printf("%s\n", small);
    sprintf(out, "%d%% %.1f", n, y * 3);
    printf("%s\n", out);
    return 0;
}
