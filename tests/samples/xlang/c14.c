#include <stdio.h>
void set(int *p, int v) {
    *p = v;
}
void swap(int *a, int *b) {
    int t = *a;
    *a = *b;
    *b = t;
}
void add(int *total, int k) {
    *total += k * *total;
    set(total, *total + 1);
}
void divide(int n, int d, int* q, int * r) {
    *q = n / d;
    *r = n % d;
}
int main(void) {
    int x = 2;
    int y = 9;
    swap(&x, &y);
    add(&x, 3);
    int q;
    int r;
    divide(x, y, &q, &r);
    double z = x * y;
    printf("%d %d q=%d r=%d z=%.1f\n", x, y, q, r, z);
    return 0;
}
