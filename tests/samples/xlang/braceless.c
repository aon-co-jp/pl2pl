#include <stdio.h>

int main(void) {
    int i;
    int j;
    int s = 0;

    for (i = 0; i < 4; i++)
        for (j = 0; j < 3; j++)
            s += i * j;
    printf("%d %d %d\n", i, j, s);
    for (i = 0; i < 10; i++)
        if (i % 3 == 0)
            s += i;
        else
            s--;
    printf("%d %d\n", i, s);
    if (s > 3)
        printf("big\n");
    else if (s > 0)
        printf("small\n");
    else
        printf("none\n");
    i = 0;
    while (i < 5)
        i += 2;
    for (j = 0; j * j < 40; j++)
        if (j > 2)
            s += j;
    if (s > 100) s = 0;
    else s++;
    for (i = 0; i < 5; i++)
    {
        if (i == 1)
        {
            s += 100;
        }
        else if (i == 2) s += 200;
        else
            s += 1;
    }
    if (s < 0) {
        s = 1;
    }
    else
        s += 2;
    printf("%d %d %d\n", i, j, s);
    return 0;
}
