#include <stdio.h>

int main(void) {
    unsigned p = 2, q = 9;
    unsigned int r, s = 7;
    r = p - q;
    s -= q;
    printf("%u %u %u %u\n", p, q, r, s);
    p -= 3; q *= 1000000000;
    printf("%u %u\n", p, q);
    return 0;
}
