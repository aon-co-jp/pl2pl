#include <stdio.h>

int main(void) {
    int i;
    int s = 0;

    for (i = 0;
         i < 30;
         i++) {
        if (i % 2 == 0 && // even
            i % 3 == 0) {
            s += i;
        } else if (i > 20 ||
                   i == 7)
            s++;
    }
    while (s > 10 &&
           s % 7 != 0)
    {
        s--;
    }
    printf("%d %d\n", i,
           s);
    return 0;
}
