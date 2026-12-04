#include <stdio.h>

int main(void) {
    int a[6] = {5, 2, 9, 1, 7, 3};
    int n = 6;
    int i;
    int j;
    int t;
    int s = 0;

    for (i = 0; i < n; i++) {
        for (j = 0; j + 1 < n - i; j++) {
            if (a[j] > a[j + 1]) {
                t = a[j];
                a[j] = a[j + 1];
                a[j + 1] = t;
            }
        }
    }
    for (i = 0; i < n; i++) {
        printf("%d ", a[i]);
    }
    printf("\n");
    for (i = 0; i < n && a[i] < 6; i++) {
        s += a[i];
    }
    printf("%d %d\n", i, s);
    for (i = 0; i * i < 50; i++) {
        if (i % 2 == 0) {
            continue;
        }
        s += i;
    }
    printf("%d %d\n", i, s);
    for (i = 20; i != 8; i -= 3) {
        s--;
    }
    printf("%d %d\n", i, s);
    for (int k = 0; k + 2 < 7; k++) {
        s += k;
    }
    for (int k = 9; k * 2 > 10; k--) {
        s += k;
    }
    printf("%d\n", s);
    return 0;
}
