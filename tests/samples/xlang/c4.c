#include <stdio.h>
int main(void) {
    int a[6] = {9, -7, 4};
    double w[] = {1.5, 2.5, 3.5};
    int n = 6, sum = 0;
    for (int i = 0; i < n; i++) {
        a[i] += i * 3;
        a[i] /= 2;
        sum += a[i];
    }
    a[0]++;
    ++a[1];
    a[n - 1]--;
    --a[n - 2];
    for (int i = 0; i < 3; i++) {
        w[i] *= 2.0;
        printf("%.1f ", w[i]);
    }
    printf("\n");
    printf("sum=%d first=%d last=%d rem=%d\n", sum, a[0], a[n - 1], a[1] % 2);
    return 0;
}
