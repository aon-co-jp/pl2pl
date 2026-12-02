#include <stdio.h>

int trace(int m[3][3]) {
    int t = 0;
    for (int i = 0; i < 3; i++) {
        t += m[i][i];
    }
    return t;
}

int main(void) {
    int m[3][3];
    for (int i = 0; i < 3; i++) {
        for (int j = 0; j < 3; j++) {
            m[i][j] = i * 3 + j;
        }
    }
    printf("%d\n", trace(m));
    printf("%d\n", m[2][1]);
    return 0;
}
