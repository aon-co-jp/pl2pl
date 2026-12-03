#include <stdio.h>
int main(void) {
    int n = 0;
    double scale = 1.0;
    int last = -1;
    scanf("%d %lf", &n, &scale);
    double total = 0.0;
    for (int i = 0; i < n; i++) {
        int x = 0;
        scanf("%d", &x);
        total += (double)x * scale;
    }
    scanf("%d", &last);
    printf("n=%d total=%.2f last=%d\n", n, total, last);
    return 0;
}
