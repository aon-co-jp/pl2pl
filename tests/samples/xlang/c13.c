#include <stdio.h>
void fill(int *a, int n) {
    int i;
    for (i = 0; i < n; i++) {
        a[i] = i * 3;
    }
}
int sum(const int* a, int n) {
    int s = 0;
    int i;
    for (i = 0; i < n; i++) {
        s += a[i];
    }
    return s;
}
void both(int * a, int n) {
    fill(a, n);
    a[0] = sum(a, n);
}
double mean(const double *w, int n) {
    double t = 0.0;
    int i;
    for (i = 0; i < n; i++) {
        t += w[i];
    }
    return t / n;
}
int main(void) {
    int a[7];
    double w[] = {1.5, 2.0, 4.0};
    both(a, 7);
    printf("%d %d %d %.3f\n", a[0], a[6], sum(a, 7), mean(w, 3));
    return 0;
}
