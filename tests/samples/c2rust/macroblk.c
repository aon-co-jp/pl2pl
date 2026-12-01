#include <stdio.h>

#define SWAP(t, a, b) { t tmp = a; a = b; b = tmp; }
#define ABS(x) ((x) < 0 ? -(x) : (x))
#define CLAMP(v, lo, hi) ((v) < (lo) ? (lo) : ((v) > (hi) ? (hi) : (v)))
#define SIZE 5

int main(void) {
    int a = 3, b = 9;
    double x = 1.5, y = -2.5;
    SWAP(int, a, b);
    SWAP(double, x, y);
    printf("%d %d %.1f %.1f\n", a, b, x, y);
    int arr[SIZE] = {5, 4, 3, 2, 1};
    int i, j;
    for (i = 0; i < SIZE - 1; i++)
        for (j = 0; j < SIZE - 1 - i; j++)
            if (arr[j] > arr[j + 1]) SWAP(int, arr[j], arr[j + 1]);
    for (i = 0; i < SIZE; i++) printf("%d ", arr[i]);
    printf("\n%d %d %d\n", ABS(-7), CLAMP(15, 0, 10), CLAMP(-3, 0, 10));
    return 0;
}
