#include <stdio.h>
#include <string.h>

void check(int k) {
    const char *word = "yes";
    if (k > 0) {
        word = "yes ";
    }
    if (strcmp(word, "yes") == 0) {
        printf("%d same\n", k);
    } else {
        printf("%d differ %d\n", k, (int)strlen(word));
    }
}

int main(void) {
    const char *name = "taro";
    const char *other = "taro ";
    int len = 0;
    len = (int)strlen(name);
    printf("%d %d %d\n", len, (int)strlen("a b "), (int)strlen(other) * 2);
    if (strcmp(name, "taro ") == 0) {
        printf("same\n");
    }
    if (strcmp(name, "taro ") != 0) {
        printf("different\n");
    }
    if (!strcmp(name, "taro")) {
        printf("taro!\n");
    }
    for (int i = 0; i < (int)strlen(name); i++) {
        len += i;
    }
    printf("%d\n", len);
    check(0);
    check(1);
    return 0;
}
