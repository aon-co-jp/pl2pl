#include <stdio.h>
#include <string.h>

void reverse(char *s) {
    int n = strlen(s);
    for (int i = 0; i < n / 2; i++) {
        char t = s[i];
        s[i] = s[n - 1 - i];
        s[n - 1 - i] = t;
    }
}

int main(void) {
    char buf[16];
    strcpy(buf, "hello");
    reverse(buf);
    printf("%s %d\n", buf, (int)strlen(buf));
    return 0;
}
