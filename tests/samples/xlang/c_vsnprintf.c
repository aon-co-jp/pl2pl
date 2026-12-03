#include <stdio.h>
#include <stdarg.h>
#include <stddef.h>
void fmtn(char *buf, size_t n, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, n, fmt, ap);
    va_end(ap);
}
void fmts(char *buf, const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vsprintf(buf, fmt, ap);
    va_end(ap);
}
int main(void) {
    char a[64];
    char b[64];
    fmtn(a, sizeof(a), "%d+%d", 1, 2);
    fmts(b, "<%s>", a);
    printf("%s %s\n", a, b);
    fmtn(a, 4, "%d", 123456);
    printf("%s\n", a);
    return 0;
}
