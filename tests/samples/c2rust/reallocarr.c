#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    int cap = 2, n = 0;
    int *v = (int *)malloc(cap * sizeof(int));
    int i;
    for (i = 0; i < 10; i++) {
        if (n == cap) {
            cap *= 2;
            v = (int *)realloc(v, cap * sizeof(int));
        }
        v[n++] = i * i;
    }
    long s = 0;
    for (i = 0; i < n; i++) s += v[i];
    printf("n=%d cap=%d s=%ld\n", n, cap, s);
    int *w = (int *)calloc(n, sizeof(int));
    memcpy(w, v, n * sizeof(int));
    printf("w9=%d\n", w[9]);
    free(v);
    free(w);
    return 0;
}
