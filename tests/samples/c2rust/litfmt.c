#include <stdio.h>

int main(void) {
    const char *fmt = "v=%d\n";
    int big = 0;
    printf(fmt, 5);
    printf(big ? "A %d\n" : "B %03d\n", 7);
    const char *rows = "[%s:%d]\n";
    for (int i = 0; i < 3; i++) {
        printf(rows, "x", i);
    }
    return 0;
}
