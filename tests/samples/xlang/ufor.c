#include <stdio.h>

void run(unsigned n) {
    unsigned i;
    unsigned total = 0;
    int k;
    for (i = 0; i < n; i++) {
        total += i * 1000000007;
    }
    printf("%u %u\n", i, total);
    for (unsigned j = 2; j <= 5; ++j) {
        total ^= j;
        printf("%u ", total);
    }
    for (k = 0; k < n; k++) {
        printf("%d,", k);
    }
    printf("%d\n", k);
    for (unsigned m = 0; m < 3; m++) {
        for (unsigned int q = m; q < n; q++) {
            printf("%u%u ", m, q);
        }
    }
    for (unsigned m = 1; m < 4; m++) {
        printf("%x;", m);
    }
    printf("\n");
}

int main(void) {
    run(0);
    run(7);
    return 0;
}
