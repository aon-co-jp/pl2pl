#include <stdio.h>

unsigned hash(int n) {
    unsigned h = 2166136261u;
    int i;
    for (i = 0; i < n; i++) {
        h = h ^ i;
        h = h * 16777619;
    }
    return h;
}

unsigned int step(unsigned v) {
    if (v > 100) {
        return v / 3;
    }
    return v - 5;
}

int main(void) {
    unsigned a = hash(4);
    unsigned b;
    int k;
    b = hash(9);
    printf("%u %u\n", a, b);
    for (k = 0; k < 25; k++) {
        a = step(a);
        printf("%u ", a);
    }
    b = step(3);
    printf("\n%u %x\n", b, b);
    return 0;
}
