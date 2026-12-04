#include <stdio.h>

void run(int limit) {
    unsigned int n = 0;
    unsigned int big = 4294967290u;
    unsigned steps = 0;
    int minus = -1;
    n = n - 1;
    if (n > 100) {
        printf("wrapped %u\n", n);
    }
    if (n == minus) {
        printf("same as -1\n");
    } else {
        printf("differs\n");
    }
    if (limit < big && big > 4000000000) {
        printf("limit %d below %u\n", limit, big);
    } else if (big % 7 == 3) {
        printf("mod\n");
    } else {
        printf("other\n");
    }
    while (big > 10) {
        big++;
        steps++;
    }
    printf("%u %u\n", big, steps);
    while (steps) {
        steps /= 2;
        if (steps % 2) {
            printf("odd %u\n", steps);
        }
    }
}

int main(void) {
    run(5);
    run(-5);
    return 0;
}
