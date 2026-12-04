#include <stdio.h>

void show(int v) {
    printf("[%-6d][%06d][%+d][% d]\n", v, v, v, v);
    printf("[%+06d][%-+6d][%-06d][% 06d]\n", v, v, v, v);
    printf("[%+4d][%02d][%-2d]|%5d\n", v * 3, v, v, v);
}

int main(void) {
    int i;
    int vals[4] = {0, 7, -5, 123456};
    for (i = 0; i < 4; i++) {
        show(vals[i]);
    }
    printf("%05d %+d end\n", -42, 42);
    return 0;
}
