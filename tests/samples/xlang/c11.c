#include <stdio.h>
#define SIZE 8
#define LAST (SIZE - 1)
#define STEP -2
#define RATE 1.5 /* 倍率 */
int total(int n) {
    return n * SIZE;
}
int main(void) {
    int a[SIZE];
    int i;
    for (i = 0; i < SIZE; i++) {
        a[i] = i * i;
    }
    int sum = 0;
    for (i = LAST; i >= 0; i += STEP) {
        sum += a[i];
    }
    double d = sum * RATE;
    int x = 10 - STEP;
    printf("SIZE=%d sum=%d d=%.2f x=%d t=%d\n", SIZE, sum, d, x, total(LAST));
    return 0;
}
