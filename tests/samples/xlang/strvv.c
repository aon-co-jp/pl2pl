#include <stdio.h>
#include <string.h>

int main(void) {
    const char *a = "taro";
    const char *b = "taro";
    const char *c = "taro ";
    int n = 0;
    if (strcmp(a, b) == 0) {
        printf("a==b\n");
    }
    if (strcmp(a, c) != 0) {
        printf("a!=c\n");
    }
    if (!strcmp(b, a)) {
        n = (int)strlen(c);
    }
    printf("%d\n", n);
    c = b;
    if (strcmp(c, a) == 0 && strcmp(c, "x") != 0) {
        printf("[%s][%s][%s]\n", a, b, c);
    }
    return 0;
}
