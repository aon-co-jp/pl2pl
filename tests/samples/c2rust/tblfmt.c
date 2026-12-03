#include <stdio.h>

int main(void) {
    const char *rows[] = {"zero %d\n", "one %03d\n", "many [%d]\n"};
    const char *sign = 3 > 2 ? "+%d\n" : "-%d\n";
    for (int i = 0; i < 3; i++) {
        printf(rows[i], i);
    }
    printf(sign, 4);
    for (int k = 0; k < 3; k++) {
        sign = k % 2 ? "odd %d\n" : "even %d\n";
        printf(sign, k);
    }
    printf(rows[2], 10);
    for (int j = 0; j < 4; j++) {
        printf(rows[(j + 1) % 3], j);
        printf(rows[j % 2 + 1], j * 7);
    }
    return 0;
}
