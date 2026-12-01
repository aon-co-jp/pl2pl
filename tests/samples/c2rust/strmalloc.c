#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BUFSZ 32
#define SQ(x) ((x) * (x))

int main(void) {
    char *s = (char *)malloc(BUFSZ);
    strcpy(s, "hello");
    strcat(s, " world");
    printf("%s len=%d\n", s, (int)strlen(s));
    char *t = strdup(s);
    t[0] = 'H';
    printf("%s %s\n", s, t);
    char *p = s;
    int cnt = 0;
    while (*p) {
        if (*p == 'o') cnt++;
        p++;
    }
    printf("o=%d sq=%d\n", cnt, SQ(cnt + 1));
    free(s);
    free(t);
    return 0;
}
