#include <stdio.h>

void run(unsigned n) {
    unsigned i;
    unsigned total = 0;
    int k;
    for (i = 0; i < n; i++) {
        total += i * 1000000007;
    }
    printf("%u %u\n", i, total);
    unsigned j;
    for (j = 2; j <= 5; ++j) {
        total ^= j;
        printf("%u ", total);
    }
    for (k = 0; k < n; k++) {
        printf("%d,", k);
    }
    printf("%d\n", k);
}

int main(void) {
    run(0);
    run(7);
    return 0;
}
