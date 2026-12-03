#include <stdio.h>
#include <string.h>

int main(void) {
    char name[64];
    char copy[64];
    int n = 0;
    strcpy(name, "taro");
    printf("%s %d\n", name, strlen(name) > 3);
    strcpy(copy, name);
    strcpy(name, "hanako");
    printf("%s %s\n", name, copy);
    for (n = 0; n < 3; n++) {
        if (n == 1) {
            strcpy(copy, "jiro");
        }
        if (strcmp(copy, "jiro") == 0) {
            printf("%d %s\n", n, copy);
        }
    }
    strcat(copy, "-");
    strcat(copy, name);
    printf("%s\n", copy);
    return 0;
}
