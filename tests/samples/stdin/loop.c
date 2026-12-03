#include <stdio.h>
int main(void) {
    int a = 0;
    int b = 0;
    int pairs = 0;
    int sum = 0;
    while (scanf("%d %d", &a, &b) == 2) {
        if (a < 0) {
            continue;
        }
        pairs += 1;
        sum += a * b;
    }
    double d = 0.0;
    while (scanf("%lf", &d) == 1) {
        sum += 100;
    }
    printf("pairs=%d sum=%d a=%d b=%d\n", pairs, sum, a, b);
    return 0;
}
