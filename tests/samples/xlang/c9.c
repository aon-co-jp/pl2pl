#include <stdio.h>
int sign(int x) {
    return x > 0 ? 1 : x < 0 ? -1 : 0;
}
int main(void) {
    int i = 0;
    int total = 0;
    do {
        int step = i % 2 == 0 ? 10 : 1;
        total += step;
        i++;
    } while (i < 5);
    int once = 0;
    do {
        once += 1;
    } while (once > 100);
    int rows = 0;
    do {
        int j;
        for (j = 0; j < 4; j++) {
            if (j == 1) {
                continue;
            }
            if (j == 3) {
                break;
            }
            rows += 1;
        }
        i -= 1;
    } while (i > 0);
    int a = sign(-7);
    int b = (total > 20) ? total : 0;
    a += b > 0 ? sign(b) : 100;
    printf("%d %d %d %d %d\n", total, once, rows, a, b);
    return 0;
}
