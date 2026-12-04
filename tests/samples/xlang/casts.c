#include <stdio.h>

int main(void) {
    int a = -17;
    int b = 5;
    double d = 7.5;
    int s = 0;

    a /= b;
    printf("%d %d %d\n", a, -17 / 5, -17 % 5);
    s = (int)d + (int)-d;
    printf("%d %.3f\n", s, d / 2);
    s = (int)-(d * b) % 7;
    d = (double)-a / b + (double)(int)-d;
    printf("%d %.4f\n", s, d);
    s = a - (int)!b + (int)-3.9;
    printf("%d\n", s);
    return 0;
}
