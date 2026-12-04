#include <stdio.h>

unsigned scramble(int n) {
    unsigned h = 77u;
    int i;
    for (i = 0; i < n; i++) {
        h = h * 2654435761u;
        h ^= i;
    }
    return h;
}

unsigned mix2(unsigned a, int b) {
    return a * b + 1;
}

int main(void) {
    unsigned x = scramble(2);
    int k;
    for (k = 0; k < 6; k++) {
        printf("%d: %u [%08x] %d\n", k, scramble(k), scramble(k + 1), k * (k + 1));
    }
    printf("%u %u\n", mix2(x, -2), mix2(x, 3));
    printf("%12u|%-12u|\n", mix2(x, 7), x);
    x = mix2(x, -1);
    printf("%u\n", x);
    return 0;
}
