#include <stdio.h>
#include <string.h>

int main(void) {
    char a[8];
    char b[16];
    char c[16];
    strncpy(a, "abcdefghij", sizeof(a) - 1);
    a[sizeof(a) - 1] = '\0';
    printf("%s|\n", a);
    strncpy(a, "xy", 5);
    a[5] = '\0';
    printf("%s|\n", a);
    strcpy(b, "head-");
    strncat(b, "123456", 3);
    printf("%s|\n", b);
    strncat(b, "abcdefghijklmnop", sizeof(b) - strlen(b) - 1);
    printf("%s|\n", b);
    strcpy(c, "tail-");
    strncat(c, a, 4);
    printf("%s|\n", c);
    return 0;
}
