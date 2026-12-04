#include <stdio.h>

int main(void)
{
    int i;
    int n = 0;

    for (i = 0; i < 9; i++)
    {
        n += i;
    }
    printf("%d %d\n", i, n);
    for (i = 0; i < 4; i++)
        n++;
    printf("%d %d\n", i, n);
    return 0;
}
