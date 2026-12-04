#include <stdio.h>
#include <string.h>

void label(int k) {
    char out[64];
    sprintf(out, "item-%d", k);
    strncat(out, "-abcdef", 3);
    printf("[%s] %d\n", out, (int)strlen(out));
}

int main(void) {
    char b[128];
    char s[8];
    char t[16];
    const char *name = "taro";
    int n = -42;
    sprintf(b, "%s=%d;", name, n);
    printf("%s\n", b);
    sprintf(b, "%8s|%-8s|%d|%s|100%%", name, name, n * 3, "x y ");
    printf("%s\n", b);
    sprintf(b, "%s %s %s %s %s %s: %d %d %d", name, "alpha", "beta", "gamma", "delta", "epsilon", n, n + 1, n + 2);
    printf("%s\n", b);
    snprintf(s, sizeof(s), "%s-%d", name, 123456);
    printf("[%s] %d\n", s, (int)strlen(s));
    snprintf(s, 4, "%s", "ab");
    printf("[%s]\n", s);
    strncpy(t, "abcdefghij", 5);
    t[5] = '\0';
    printf("[%s]\n", t);
    strncpy(t, "xy", sizeof(t) - 1);
    t[sizeof(t) - 1] = '\0';
    printf("[%s]\n", t);
    label(7);
    return 0;
}
