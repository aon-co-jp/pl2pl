#include <stdio.h>
#include <string.h>

void greet(const char *who, int times) {
    for (int i = 0; i < times; i++) {
        printf("hello %s\n", who);
    }
}

int score(const char *name) {
    if (strcmp(name, "taro") == 0) {
        return 10;
    }
    return 1;
}

void show(char *label) {
    greet(label, 1);
    printf("%s=%d\n", label, score(label));
}

int main(void) {
    const char *name = "hanako";
    greet(name, 2);
    show("taro");
    show(name);
    return 0;
}
