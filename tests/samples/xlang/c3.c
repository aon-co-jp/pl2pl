#include <stdio.h>
int main(void) {
    for (int a = -9; a <= 9; a += 3) {
        int q = a / 4;
        int r = a % 4;
        int s = a / -4;
        printf("%d q=%d r=%d s=%d lt=%d\n", a, q, r, s, a < 0);
    }
    int n = 10;
    n /= 3;
    n %= 2;
    double half = 7 / 2;
    double real = 7 / 2.0;
    int cut = real * 3;
    for (int i = 10; i > 0; i -= 3) {
        printf("%d ", i);
    }
    printf("\n");
    printf("n=%d half=%.2f real=%.2f cut=%d g=%g 100%%\n", n, half, real, cut, real);
    return 0;
}
