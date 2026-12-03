#include <stdio.h>

int main(void) {
    unsigned u = 3, v = 5;
    unsigned d;
    d = u - v;
    printf("%u\n", d);
    unsigned a = 3;
    a -= 10;
    printf("%u %u\n", a, a / 3);
    unsigned w = 4000000000u;
    w += 500000000u;
    printf("%u\n", w);
    w = w * 3;
    printf("%u\n", w);
    unsigned k = 0;
    k--;
    printf("%u %d\n", k, k > 100);
    unsigned h = 5381;
    const char *s = "hello world, hash me";
    for (int i = 0; s[i]; i++) {
        h = h * 33 + s[i];
    }
    printf("%u\n", h);
    h <<= 5;
    h ^= 12345;
    printf("%u\n", h);
    unsigned p = 2;
    unsigned q = 9;
    printf("%u %u %d %u\n", p - q, p * q, 7, q - p);
    printf("[%08u] %u\n", p + 1, k + 2);
    return 0;
}
