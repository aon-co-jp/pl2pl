#include <stdio.h>
double scaled(double k, int n) {
    return n * k;
}
int main(void) {
    int x = 7;
    long big = 100000;
    double total = 0.0;
    double w[3] = {1, 2.5, 3};
    int i;
    for (i = 0; i < 3; i++) {
        total += i * w[i];
    }
    total += x * 1.5;
    total += scaled(x, 2);
    x += 0.9;
    x *= 1.5;
    int y = total / 2;
    long z = big * x;
    double h = x / 2;
    if (total > x) {
        printf("gt\n");
    }
    printf("%.4f %d %d %ld %.2f\n", total, x, y, z, h);
    printf("%.4f %.4f\n", scaled(2, x), (x + 1) * 0.5 - y);
    return 0;
}
