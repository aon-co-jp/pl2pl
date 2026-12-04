#include <stdio.h>

int show(int v) {
    printf("v=%d\n", v);
    return v * 2;
}

double half(double d) {
    printf("%.2f\n", d / 2);
    return d / 2;
}

int twice(int v) {
    int r;
    r = show(v);
    show(r);
    return r;
}

int plain(int v) {
    return v + 1;
}

int main(void) {
    int i;
    for (i = 0; i < 3; i++) {
        show(i);
    }
    half(5.0);
    plain(i);
    printf("%d\n", twice(4));
    printf("%d %d\n", plain(i), plain(plain(i)));
    printf("a=%d b=%d\n", i, show(plain(i)));
    return 0;
}
