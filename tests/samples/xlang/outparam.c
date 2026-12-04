#include <stdio.h>

void divmod(int a, int b, int *q, int *r) {
    *q = a / b;
    *r = a % b;
}

void mean(const double *w, int n, double *out) {
    double s = 0;
    for (int i = 0; i < n; i++) {
        s += w[i];
    }
    *out = s / n;
}

void bump(int *p) {
    *p += 1;
}

int main(void) {
    int q = 0;
    int r = 0;
    divmod(17, 5, &q, &r);
    printf("%d %d\n", q, r);
    double w[4] = {1.5, 2.0, 4.0, 8.0};
    double m = 0;
    mean(w, 4, &m);
    printf("%.4f\n", m);
    bump(&q);
    printf("%d\n", q);
    return 0;
}
