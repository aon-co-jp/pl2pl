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
    for (unsigned d = n; d > 0; d--) {
        printf("%u.", d);
    }
    for (unsigned d = 20; d >= 5; d -= 5) {
        printf("%u:", d);
    }
    for (unsigned e = 4294967280u; e < 4294967290u; e += 4) {
        printf("%u;", e);
    }
    for (unsigned e = 30; e > 2; e -= 3) {
        printf("%x ", e);
    }
    printf("\n");
}

int main(void) {
    run(0);
    run(7);
    return 0;
}
