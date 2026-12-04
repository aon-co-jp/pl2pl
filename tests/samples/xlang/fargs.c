#include <stdio.h>

double half(double d) {
    return d / 2;
}

double mix(double a, int n, double b) {
    return a * n + b;
}

int whole(int n) {
    return n * 10;
}

void show(double d) {
    printf("%.3f\n", d);
}

int main(void) {
    int i = 7;
    double x = 2.75;
    show(5);
    show(i);
    show(i + 1);
    show(x);
    show(half(i));
    show(mix(i, 3, 1));
    show(mix(half(3), i, half(half(i * 2))));
    printf("%d %d\n", whole(i), whole((int)(x * 3)));
    printf("%.2f %.2f\n", half(-4), mix(x, whole(2), -i));
    return 0;
}
