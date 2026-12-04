#include <stdio.h>

void dump(int v) {
    printf("%x/%X/%o|%08x|%-6X|\n", v, v, v, v, v);
}

int main(void) {
    int i;
    long big = 987654321098;
    const char *name = "taro";
    for (i = 0; i < 4; i++) {
        printf("%c", 'A' + i);
    }
    printf("%c", 10);
    printf("%s=%x %5d|%-4d| %c%c\n", name, 255, 42, -7, 'o', 'k');
    printf("%lx %16lX|\n", big, big);
    dump(0);
    dump(48879);
    dump(-1);
    return 0;
}
