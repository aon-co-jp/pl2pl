#include <stdio.h>

void greet(void) {
    const char *word = "hello && goodbye!";
    printf("<%s>\n", word);
}

int main(void) {
    const char *name = "taro";
    const char *msg = "it's != true";
    const char *quoted = "say \"hi\" \\ ok";
    int n = 3;
    printf("%s\n", "literal ! && || 1.5");
    printf("name=%s n=%d\n", name, n);
    printf("%s|%s|\n", msg, name);
    printf("%s\n", quoted);
    name = "hanako ";
    printf("[%s]\n", name);
    if (n > 2) {
        name = "x";
    }
    printf("[%s]\n", name);
    name = msg;
    printf("[%s] %s\n", name, "(int)x % 2");
    greet();
    return 0;
}
