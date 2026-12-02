#include <stdio.h>
#include <stdarg.h>
void out(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    printf("> ");
    vfprintf(stdout, fmt, ap);
    va_end(ap);
}
void warn(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    fprintf(stderr, "warn: ");
    vfprintf(stderr, fmt, ap);
    va_end(ap);
}
int main(void) {
    out("%d %d\n", 1, 2);
    warn("code %d\n", 7);
    out("%s\n", "end");
    return 0;
}
