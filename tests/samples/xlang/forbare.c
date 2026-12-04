#include <stdio.h>

int main(void) {
    int i;
    int j;
    int s = 0;

    for (i = 0; i * i < 30; i++)
        s += i;
    printf("%d %d\n", i, s);
    for (i = 0; i * i < 80; i++) {
        if (i % 2 == 0) continue;
        s += i;
    }
    printf("%d %d\n", i, s);
    for (i = 0; i < 4 && s > 0; i++)
    {
        s--;
    }
    printf("%d %d\n", i, s);
    for (i = 0; i + 1 < 6; i++) {
        if (i == 2) {
            continue;
        }
        for (j = 0; j < 3; j++) {
            if (j == 1) continue;
            s += i * j;
        }
    }
    printf("%d %d %d\n", i, j, s);
    return 0;
}
