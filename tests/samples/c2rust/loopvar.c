#include <stdio.h>

int main(void) {
    int i;
    int j;
    int n = 0;

    for (i = 0; i < 40; i++) {
        n += i;
    }
    printf("%d %d\n", i, n);
    for (i = 10; i > 0; i -= 3) {
        n--;
    }
    printf("%d\n", i);
    for (i = 5; i < 3; i++) {
        n++;
    }
    printf("%d\n", i);
    for (i = 0; i < 100; i += 7) {
        if (i > 20) {
            break;
        }
    }
    printf("%d\n", i);
    for (j = 0; j < 3; j++) {
        for (i = j; i <= 4; i++) {
            if (i == 3 && j == 1) {
                break;
            }
        }
        printf("%d:%d ", j, i);
    }
    printf("| %d %d\n", i, j);
    return 0;
}
