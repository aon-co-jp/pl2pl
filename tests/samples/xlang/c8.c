#include <stdio.h>
int is_big(int x) {
    return x > 10;
}
int main(void) {
    int count = 0;
    int i;
    for (i = 0; i < 25; i++) {
        count += is_big(i);
        if (i % 2) {
            count += 1;
        } else if (!(i % 5)) {
            count += 100;
        }
    }
    int both = (count > 0) + (count < 1000);
    int flag = count && both;
    int left = 3;
    while (left) {
        left -= 1;
    }
    long wide = count == 0;
    double d = (left == 0) * 2.5;
    printf("%d %d %d %d %d %ld %.2f\n", count, both, flag, left, count > 5, wide, d);
    return 0;
}
