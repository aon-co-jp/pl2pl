#include <stdio.h>
int add(int a, int b) {
    return a + b;
}
double half(double x) {
    return x / 2.0;
}
int main(void) {
    int s = add(3, 4);
    double h = half(5.0);
    printf("s=%d h=%.2f\n", s, h);
    return 0;
}
