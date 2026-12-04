#include <stdio.h>

long big(long n) {
    return n * 1000000;
}

long long sum(int k) {
    long long s = 0;
    for (int i = 0; i < k; i++) {
        s += big(i + 1000);
    }
    return s;
}

void show(long v) {
    printf("v=%ld [%12ld] [%-12ld] [%5ld]\n", v, v, v, v);
}

int main(void) {
    long x = big(5000);
    int i = 3;
    printf("%ld %lld\n", x, sum(4));
    show(x);
    show(i);
    show(-7);
    printf("%ld %5ld|\n", big(i), big(i * 2));
    return 0;
}
