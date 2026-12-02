#include <stdio.h>
#include <stdarg.h>
void logf2(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vprintf(fmt, ap);
    va_end(ap);
}
int main(void) {
    logf2("%d-%d\n", 3, 4);
    logf2("hello %d\n", 5);
    return 0;
}
