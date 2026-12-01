#include <stdio.h>
void show(int n) {
    printf("n=%d\n", n);
}
int sq(int n) {
    int m = n * n;
    return m + 1;
}
int main(void) {
    int a = sq(3);
    show(a);
    return 0;
}
