#include <stdio.h>
#include <stdarg.h>
int cnt(int n, ...) {
    va_list ap;
    va_start(ap, n);
    int s = 0;
    for (int i = 0; i < n; i++) {
        s += va_arg(ap, int);
    }
    va_end(ap);
    return s;
}
int main(void) {
    int x = 5;
    if (x > 10) {
        printf("big\n");
    } else if (cnt(2, 3, 4) == 7) {
        printf("seven\n");
    } else {
        printf("other\n");
    }
    return 0;
}
