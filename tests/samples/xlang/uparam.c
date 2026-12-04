#include <stdio.h>

void show(unsigned v, int n) {
    int i;
    for (i = 0; i < n; i++) {
        v = v * 31;
        printf("%u %x\n", v, v);
    }
    if (v > 1000) {
        printf("large %u\n", v);
    }
}

int digits(unsigned int value) {
    int count = 0;
    while (value > 0) {
        value /= 10;
        count++;
    }
    return count;
}

void pass(unsigned a) {
    a--;
    show(a, 2);
}

int main(void) {
    unsigned h = 123456789;
    int minus = -1;
    show(h, 3);
    show(minus, 1);
    show(7, 2);
    pass(0);
    printf("%d %d %d\n", digits(minus), digits(100), digits(0));
    return 0;
}
