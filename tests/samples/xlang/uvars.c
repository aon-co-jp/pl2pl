#include <stdio.h>

int mix(int seed) {
    unsigned int h = 2166136261u;
    int i;
    for (i = 0; i < seed; i++) {
        h ^= i;
        h *= 16777619;
        printf("%u %x\n", h, h);
    }
    return 0;
}

int main(void) {
    unsigned int n = 0;
    unsigned total = 4000000000;
    unsigned int q;
    int k = -3;
    mix(6);
    n = n - 1;
    printf("%u %u %u\n", n, n / 7, n % 10);
    n++;
    printf("%u\n", n);
    n--;
    q = n >> 4;
    printf("[%12u][%-12X][%08x]\n", q, n, q);
    total += total;
    total = total + k * 5;
    printf("%u %o\n", total, total);
    total = total & 0xFFFF;
    total |= 0x70000000;
    total -= k;
    total /= 3;
    printf("%u\n", total);
    return 0;
}
