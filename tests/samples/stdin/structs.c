#include <stdio.h>

struct point {
    int x;
    int y;
};

typedef struct {
    int id, qty; // two at once
    double price;
    long long total;
} item;

int dist(int a, int b) {
    struct point d = {a};
    d.y += b * 2;
    return d.x + d.y;
}

int main(void) {
    struct point p = {1, 2};
    struct point q;
    item it = {7, 3, 2.5};
    item copy;
    int i;

    q.x = p.x * 10;
    q.y = 0;
    for (i = 0; i < 4; i++) {
        q.y += p.y;
        p.x++;
    }
    it.price *= 3;
    it.total = it.qty * 3000000000LL;
    copy = it;
    copy.qty--;
    printf("p.x=%d p.y=%d q: %d %d\n", p.x, p.y, q.x, q.y);
    printf("%d %.2f %lld %d %d\n", it.id, it.price, it.total, copy.qty, it.qty);
    if (q.x > p.x) {
        printf("bigger %d\n", q.x - p.x);
    }
    p = q;
    printf("%d %d\n", p.x, dist(p.x, p.y));
    return 0;
}
