#include <stdio.h>
#include <string.h>

int main(void) {
    char out[160];
    int n = 511;
    int neg = -1;
    long big = -2;
    double v[8] = {0.0, 1.5, 100000.0, 1000000.0, 0.0001, 0.00001, -123456.789, 6.02e23};
    int i = 0;

    sprintf(out, "[%u][%o][%u][%lu][%06o][%-8u]", n, n, neg, big, n, n);
    printf("%s\n", out);
    sprintf(out, "[%llu][%lo][%o]", big, big, neg);
    printf("%s\n", out);
    for (i = 0; i < 8; i++) {
        sprintf(out, "[%g][%e][%.3g][%12.4E]", v[i], v[i], v[i], v[i]);
        printf("%s\n", out);
        sprintf(out, "[%-12g|][%+.2e][%010.3g][%G][%.0g]", v[i], v[i], v[i], v[i], v[i]);
        printf("%s\n", out);
    }
    return 0;
}
