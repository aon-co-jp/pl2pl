#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAXN 8
#define MAX(a, b) ((a) > (b) ? (a) : (b))
#define MIN(a, b) ((a) < (b) ? (a) : (b))

struct Item {
    int id;
    double price;
};

struct Item *make(int id, double price) {
    struct Item *it = (struct Item *)malloc(sizeof(struct Item));
    if (it == NULL) return NULL;
    it->id = id;
    it->price = price;
    return it;
}

void swap(int *a, int *b) {
    int t = *a;
    *a = *b;
    *b = t;
}

int main(void) {
    struct Item *items[3];
    int i;
    for (i = 0; i < 3; i++) {
        items[i] = make(i + 1, 1.5 * (i + 1));
    }
    double tot = 0.0;
    for (i = 0; i < 3; i++) {
        tot += items[i]->price;
        printf("id=%d price=%.2f\n", items[i]->id, items[i]->price);
    }
    printf("tot=%.2f max=%d min=%d\n", tot, MAX(3, MAXN), MIN(3, MAXN));
    int a = 1, b = 2;
    swap(&a, &b);
    printf("a=%d b=%d\n", a, b);
    for (i = 0; i < 3; i++) free(items[i]);
    return 0;
}
