#include <stdio.h>
int score(int k) {
    switch (k) {
        case 0: return 5;
        case 1:
        case 2:
            return 7;
        default:
            return 1;
    }
}
int main(void) {
    int total = 0;
    int odd = 0;
    int i;
    for (i = 0; i < 12; i++) {
        switch (i % 5) {
        case 0:
            total += 100;
            break;
        case 1: case 3:
            odd += 1; break;
        case 2: {
            int j;
            for (j = 0; j < 9; j++) {
                if (j == 3) {
                    break;
                }
                total += j;
            }
            break;
        }
        default:
            if (i > 5) {
                total += 2;
            } else {
                total += 3;
            }
        }
        switch (i) {
            case 4:
                continue;
        }
        total += score(i % 4);
    }
    printf("%d %d\n", total, odd);
    return 0;
}
