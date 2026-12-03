#include <stdio.h>
#define FAST
#ifdef FAST
#define STEP 2
#else
#define STEP 1
#endif
#ifndef LIMIT
#define LIMIT 10
#endif
int main(void) {
    int sum = 0;
    int i;
    for (i = 0; i < LIMIT; i += STEP) {
        sum += i;
    }
#if 0
    sum += 1000;
#endif
#if defined(MISSING)
    sum += 2000;
#else
    sum += 3;
#endif
#if !defined(MISSING)
#ifdef FAST
    sum += 5;
#else
    sum += 4000;
#endif
#endif
    printf("%d %d\n", sum, STEP);
    return 0;
}
