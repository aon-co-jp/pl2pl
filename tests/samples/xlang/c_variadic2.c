#include <stdio.h>
#include <stdarg.h>
double avg(int n, ...) {
    va_list ap;
    va_start(ap, n);
    double t = 0.0;
    for (int i = 0; i < n; i++) {
        double v = va_arg(ap, double);
        t += v;
    }
    va_end(ap);
    return n > 0 ? t / n : 0.0;
}
int main(void) {
    printf("%.2f\n", avg(4, 1.0, 2.5, 3.5, 5.0));
    double r = avg(2, 10.0, 20.0);
    printf("%.1f\n", r);
    return 0;
}
