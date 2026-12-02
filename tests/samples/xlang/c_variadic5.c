#include <stdio.h>
#include <stdarg.h>
int sum2(int n, ...) {
    va_list ap;
    va_list ap2;
    va_start(ap, n);
    va_copy(ap2, ap);
    int s = 0;
    for (int i = 0; i < n; i++) {
        s += va_arg(ap, int);
    }
    int t = 0;
    for (int i = 0; i < n; i++) {
        t += va_arg(ap2, int);
    }
    va_end(ap);
    va_end(ap2);
    return s * 10 + t;
}
int main(void) {
    printf("%d\n", sum2(3, 1, 2, 3));
    return 0;
}
