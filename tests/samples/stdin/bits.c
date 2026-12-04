#include <stdio.h>

#define SHIFT 3
#define MASK ((1 << SHIFT) - 1)
#define HIGH (0x10 << 1)
#define BOTH (MASK | HIGH)

enum flag {
    READ = 1 << 0,
    WRITE = 1 << 1,
    EXEC = 1 << 2,
    ALL = READ | WRITE | EXEC,
    HEX = 0x1F,
    MIX = (HEX & ~3) + 1,
    LAST = ALL ^ WRITE,
    NEXT
};

int main(void) {
    int f = READ | EXEC;
    int i;

    printf("%d %d %d\n", MASK, HIGH, BOTH);
    printf("%d %d %d %d %d\n", ALL, HEX, LAST, NEXT, f);
    for (i = 0; i < 40; i++) {
        if ((i & MASK) == 0 && (i & HIGH) != 0) {
            printf("%d ", i >> SHIFT);
        }
    }
    printf("\n");
    f ^= ALL;
    printf("%d %d %d %d\n", f, 100 & MASK + 1, BOTH & i, 1 << 2 | 1);
    printf("%d %d\n", i % (MASK + 1) * 2, -HIGH / 3);
    printf("%d %d %d %d\n", MIX, ~f, ~(MASK + 1) & 255, -~i);
    f &= ~READ;
    if (~f != 0) {
        printf("%d %d\n", f, ~f + 1);
    }
    return 0;
}
