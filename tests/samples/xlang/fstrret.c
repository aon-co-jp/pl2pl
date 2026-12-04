#include <stdio.h>
#include <string.h>

const char *parity(int n) {
    if (n % 2 == 0) {
        return "even != odd";
    }
    return "odd ";
}

const char *pick(const char *a, int n) {
    if (n > 0) {
        return a;
    }
    return "(none)";
}

const char *wrap(int n) {
    const char *word = parity(n);
    return word;
}

const char *loud(int n) {
    printf("loud %d\n", n);
    return "LOUD";
}

int main(void) {
    const char *p = "x";
    int i;
    for (i = 0; i < 3; i++) {
        p = parity(i);
        printf("[%s] %d\n", p, (int)strlen(p));
    }
    printf("%s|%s|\n", pick("taro", 1), pick("taro", 0));
    printf("%s\n", wrap(5));
    loud(1);
    printf("<%s>\n", loud(2));
    p = parity(4);
    if (strcmp(p, "even != odd") == 0) {
        printf("ok\n");
    }
    return 0;
}
