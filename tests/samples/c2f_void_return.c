#include <stdio.h>
void show(int n) {
    if (n > 5) {
        return;
    }
    printf("n=%d\n", n);
}
int main(void) {
    show(3);
    show(9);
    return 0;
}
