#include <stdio.h>

int is_big(int x) {
    return x > 5;
}

int pick(int flag, int a, int b) {
    if (flag) {
        return a;
    }
    return b;
}

int mask(int v) {
    return v & 15;
}

void show(int v) {
    if (v) {
        printf("yes %d\n", v);
    } else {
        printf("no\n");
    }
}

int main(void) {
    int i;
    int s = 0;

    printf("%d %d\n", is_big(3), is_big(9));
    printf("%d %d\n", pick(1 > 2, 10, 20), pick(s == 0, 30, 40));
    printf("%d %d\n", mask(255), mask(3 | 8));
    for (i = 0; i < 12; i++) {
        s += is_big(i);
        if (is_big(i) && !mask(i - 8)) {
            printf("hit %d\n", i);
        }
    }
    show(s == 6);
    show(mask(16));
    printf("%d\n", s);
    return 0;
}
