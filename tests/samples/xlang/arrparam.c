#include <stdio.h>

void fill(int a[], int n) {
    for (int i = 0; i < n; i++) {
        a[i] = i * i;
    }
}

int sum(const int a[], int n) {
    int s = 0;
    for (int i = 0; i < n; i++) {
        s += a[i];
    }
    return s;
}

void scale(double w[], int n, double k) {
    for (int i = 0; i < n; i++) {
        w[i] *= k;
    }
}

int twice_sum(int a[], int n) {
    fill(a, n);
    return sum(a, n) * 2;
}

int main(void) {
    int v[6] = {0};
    double w[3] = {1.5, 2.5, 3.5};
    fill(v, 6);
    printf("%d %d\n", sum(v, 6), v[5]);
    printf("%d\n", twice_sum(v, 5));
    scale(w, 3, 2);
    printf("%.2f %.2f %.2f\n", w[0], w[1], w[2]);
    return 0;
}
