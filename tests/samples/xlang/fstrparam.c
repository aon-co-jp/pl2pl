#include <stdio.h>
#include <string.h>

void show(const char *label, int n) {
    printf("%s=%d (%d)\n", label, n, (int)strlen(label));
}

int is_yes(char *word) {
    if (strcmp(word, "yes") == 0) {
        return 1;
    }
    return 0;
}

void both(const char *a, const char *b) {
    show(a, 1);
    show(b, 2);
    printf("[%s|%s]\n", a, b);
}

int main(void) {
    const char *name = "taro";
    show("apple ", 3);
    show(name, 4);
    printf("%d %d\n", is_yes("yes"), is_yes(name));
    both(name, "x y");
    return 0;
}
