#include <stdio.h>
#include <string.h>

const char *grade(int score) {
    if (score >= 80) {
        return "A";
    }
    return "B";
}

const char *pick(const char *name, int flag) {
    if (flag == 1) {
        return name;
    }
    return "none";
}

int main(void) {
    const char *g = grade(90);
    printf("%s %s\n", g, grade(10));
    g = grade(85);
    if (strcmp(g, "A") == 0) {
        printf("top %s\n", pick("taro", 1));
    }
    printf("%s\n", pick(g, 0));
    return 0;
}
