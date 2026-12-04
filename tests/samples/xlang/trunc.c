#include <stdio.h>

int whole(int n) {
    return n * 10;
}

int cut(double d) {
    return d * 3;
}

int main(void) {
    double x = 2.75;
    int r = x * 3;
    int s = 0;
    s = x * -5;
    printf("%d %d\n", r, s);
    s += x;
    printf("%d\n", s);
    printf("%d %d\n", whole(x * 3), whole(x * -3));
    printf("%d\n", whole(2.9));
    printf("%d %d\n", cut(x), cut(-x));
    r = whole(cut(x * 2.5));
    printf("%d\n", r);
    return 0;
}
