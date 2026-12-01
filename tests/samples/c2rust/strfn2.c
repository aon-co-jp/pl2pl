#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

char *upper(const char *s) {
    int n = strlen(s);
    char *r = (char *)malloc(n + 1);
    int i;
    for (i = 0; i < n; i++) r[i] = toupper(s[i]);
    r[n] = '\0';
    return r;
}

int count_char(const char *s, char c) {
    int n = 0;
    while (*s != '\0') {
        if (*s == c) n++;
        s++;
    }
    return n;
}

void reverse(char *s) {
    int i = 0, j = strlen(s) - 1;
    while (i < j) {
        char t = s[i];
        s[i] = s[j];
        s[j] = t;
        i++;
        j--;
    }
}

int main(void) {
    char *u = upper("Hello World");
    printf("%s\n", u);
    printf("l=%d\n", count_char(u, 'L'));
    reverse(u);
    printf("%s\n", u);
    char buf[64];
    sprintf(buf, "%s-%d", u, 42);
    printf("%s %d\n", buf, (int)strlen(buf));
    if (strcmp(u, "DLROW OLLEH") == 0) printf("same\n");
    free(u);
    return 0;
}
