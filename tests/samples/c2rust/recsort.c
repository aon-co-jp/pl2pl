#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int x;
    double y;
    char name[16];
} Rec;

static int cmp(const void *a, const void *b) {
    return ((Rec *)a)->x - ((Rec *)b)->x;
}

int main(void) {
    Rec r[3];
    int i = 0;
    do {
        r[i].x = 10 - i * 3;
        r[i].y = i * 1.5;
        sprintf(r[i].name, "n%d", i);
        i++;
    } while (i < 3);
    qsort(r, 3, sizeof(Rec), cmp);
    for (i = 0; i < 3; i++) {
        printf("%d %.2f %s\n", r[i].x, r[i].y, r[i].name);
    }
    unsigned long h = 5381;
    const char *s = "hello";
    while (*s) {
        h = ((h << 5) + h) ^ (unsigned char)*s++;
    }
    printf("%lu\n", h % 1000);
    int k = 0;
    for (;;) {
        if (++k > 4) break;
        if (k == 2) continue;
        printf("k%d ", k);
    }
    printf("\n%s\n", k > 3 ? "big" : "small");
    return 0;
}
