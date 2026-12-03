#include <stdio.h>
#include <string.h>

int main(void) {
    const char *name = "taro";
    char *greet = "hi";
    int n = 0;
    printf("%s %s\n", greet, name);
    for (n = 0; n < 3; n++) {
        if (n == 1) {
            name = "hanako";
        }
        if (strcmp(name, "hanako") == 0) {
            printf("%d %s\n", n, name);
        } else if (!strcmp("taro", name)) {
            printf("%d first %s\n", n, name);
        }
    }
    greet = name;
    printf("%s\n", greet);
    return 0;
}
