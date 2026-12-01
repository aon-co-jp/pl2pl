#include <stdio.h>
#include <stdlib.h>
typedef struct { int id; double w; } Item;
static int cmpi(const void *a, const void *b) { return ((const Item*)a)->id - ((const Item*)b)->id; }
static unsigned fib(unsigned n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
int main(void) {
    Item it[4] = {{3, 1.5}, {1, 2.5}, {4, 0.5}, {2, 3.5}};
    qsort(it, 4, sizeof(Item), cmpi);
    double sum = 0;
    for (int i = 0; i < 4; i++) { sum += it[i].w * it[i].id; printf("%d ", it[i].id); }
    printf("\n%.2f %u\n", sum, fib(10));
    int m[2][3] = {{1,2,3},{4,5,6}};
    int t = 0;
    for (int r = 0; r < 2; r++) for (int c = 0; c < 3; c++) t += m[r][c] << 1;
    switch (t % 3) { case 0: puts("zero"); break; case 1: puts("one"); break; default: puts("two"); }
    printf("%d %x\n", t, t ^ 0xff);
    return 0;
}
