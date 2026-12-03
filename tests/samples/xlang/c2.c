#include <stdio.h>
int main(void) {
    int total = 0;
    for (int i = 1; i <= 20; i++) {
        if (i % 3 == 0) continue;
        if (i > 10) {
            break;
        }
        total += i;
        printf("i=%d\n", i);
    }
    int n = 0;
    while (n < 100) {
        n++;
        if (n < 3) {
            continue;
        }
        if (n == 6) break;
    }
    for (int j = 0; j < 3; j++) {
        for (int k = 0; k < 5; k++) {
            if (k == j + 1) break;
            printf("j=%d k=%d\n", j, k);
        }
    }
    printf("total=%d n=%d\n", total, n);
    return 0;
}
