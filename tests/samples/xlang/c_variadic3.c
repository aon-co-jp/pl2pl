#include <stdio.h>
#include <stdarg.h>
long mx(int n, ...) {
    va_list ap;
    va_start(ap, n);
    long m = va_arg(ap, long);
    for (int i = 1; i < n; i++) {
        long v = va_arg(ap, long);
        if (v > m) {
            m = v;
        }
    }
    va_end(ap);
    return m;
}
int main(void) {
    long a = mx(3, 5L, 9L, 2L);
    if (mx(2, 1L, 4L) == 4) {
        printf("four %ld\n", a);
    }
    printf("%ld\n", mx(1, 7L));
    return 0;
}
