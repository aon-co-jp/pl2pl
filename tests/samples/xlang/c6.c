#include <stdio.h>
int main(void) {
    int g[3][4] = {{1, 2}, {3}};
    double h[2][2] = {{0.5, 1.5}, {2.5, 3.5}};
    int sum = 0;
    for (int i = 0; i < 3; i++) {
        for (int j = 0; j < 4; j++) {
            g[i][j] += i * j;
            sum += g[i][j];
        }
    }
    g[2][3]++;
    g[1][0] /= 2;
    h[1][0] *= 2.0;
    printf("sum=%d a=%d b=%d h=%.1f\n", sum, g[2][3], g[1][0], h[1][0] + h[0][1]);
    return 0;
}
