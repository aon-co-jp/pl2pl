#include <stdio.h>

int twice(int x) { return x * 2; }

int main(void) {
    unsigned p = 2;
    unsigned q = 9;
    printf("%u %u %d\n", (p - q) * 2, p - (q + (p * 3)), twice(7));
    printf("%u %u\n", (p), twice(3) + p);
    return 0;
}
