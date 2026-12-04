#include <stdio.h>
#include <string.h>

void tag(int k) {
    char buf[32];
    strcpy(buf, "tag");
    for (int i = 0; i < k; i++) {
        strcat(buf, "+");
    }
    printf("<%s> %d\n", buf, (int)strlen(buf));
}

int main(void) {
    char name[64];
    char copy[64];
    int n = 0;
    strcpy(name, "taro ");
    printf("[%s] %d\n", name, (int)strlen(name));
    strcpy(copy, name);
    strcpy(name, "hanako");
    printf("%s|%s|\n", name, copy);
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
    strcat(copy, name);
    printf("%s %d\n", copy, (int)strlen(copy));
    tag(0);
    tag(3);
    return 0;
}
