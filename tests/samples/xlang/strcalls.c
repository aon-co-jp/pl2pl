#include <stdio.h>
#include <string.h>

const char *parity(int n) {
    if (n % 2 == 0) {
        return "even";
    }
    return "odd ";
}

const char *pick(const char *a, int n) {
    if (n > 0) {
        return a;
    }
    return "(none)";
}

int main(void) {
    const char *p = "even";
    int total = 0;
    int i;
    for (i = 0; i < 4; i++) {
        if (strcmp(parity(i), "even") == 0) {
            printf("%d is even\n", i);
        }
        if (strcmp(p, parity(i)) != 0) {
            printf("%d differs\n", i);
        }
        total += (int)strlen(parity(i));
    }
    if (strcmp(parity(2), parity(4)) == 0 && !strcmp("(none)", pick("x,y", 0))) {
        printf("ok %d\n", total);
    }
    printf("%d\n", (int)strlen(pick("a b ", 1)));
    return 0;
}
