#include <stdio.h>

int next(void) {
    int n = 7;
    return n++;
}

int before(void) {
    int n = 7;
    return --n;
}

int main(void) {
    int i;
    int k = 3;
    int s = 0;

    for (i = 0; i < 8; i++) {
        if (i == 0) {
            s += 1;
        } else if (k-- > 0) {
            s += 10;
        } else if (--k < -3) {
            s += 100;
        } else {
            s += 1000;
        }
    }
    printf("%d %d\n", k, s);
    if (s > 0)
        s = 1;
    else if (k++ < 0)
        s = 2;
    else if (k++ < 0)
        s = 3;
    printf("%d %d\n", k, s);
    printf("%d %d\n", next(), before());
    return 0;
}
