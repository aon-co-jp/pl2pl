#include <stdio.h>

int total(int n) {
    int sq[5];
    int i;
    int s = 0;
    for (i = 0; i < 5; i++) {
        sq[i] = i * i + n;
    }
    for (i = 0; i < 5; i++) {
        s += sq[i];
    }
    return s;
}

int main(void) {
    int a[6] = {5, 2, 9, 1};
    double w[] = {0.5, 1.5, 2.5};
    int i;
    int j;
    int t;

    a[4] = a[0] + a[1];
    a[5] = a[a[3]] * 3;
    for (i = 0; i < 6; i++) {
        for (j = 0; j < 5 - i; j++) {
            if (a[j] > a[j + 1]) {
                t = a[j];
                a[j] = a[j + 1];
                a[j + 1] = t;
            }
        }
    }
    for (i = 0; i < 6; i++) {
        printf("%d ", a[i]);
    }
    printf("\n");
    a[0] += 7;
    a[1]++;
    a[2] |= 8;
    printf("%d %d %d %d\n", a[0], a[1] % 3, a[2] & 5, a[3] == 5);
    printf("%.2f %.2f\n", w[0] + w[2], w[1] * 2);
    printf("%d %d\n", total(0), total(2));
    return 0;
}
