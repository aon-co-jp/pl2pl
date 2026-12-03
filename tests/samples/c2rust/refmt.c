#include <stdio.h>

int main(void) {
    const char *fmt = "small %d\n";
    for (int i = 0; i < 5; i++) {
        if (i == 2)
            fmt = "mid %03d\n";
        if (i == 4) {
            fmt = "big [%d]\n";
        }
        printf(fmt, i);
    }
    fmt = "small %d\n";
    printf(fmt, 9);
    return 0;
}
