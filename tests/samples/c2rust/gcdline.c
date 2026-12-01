#include <stdio.h>
#include <string.h>
static int gcd(int a, int b) { while (b != 0) { int t = a % b; a = b; b = t; } return a; }
int main(void) {
    char buf[32];
    strcpy(buf, "hello");
    int n = (int)strlen(buf);
    int total = 0;
    for (int i = 0; i < n; i++) total += buf[i];
    printf("%d %d %d\n", n, total, gcd(48, 18));
    return 0;
}
