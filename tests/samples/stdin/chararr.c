#include <stdio.h>
#include <string.h>

void show(const char *label) {
    printf("[%s]\n", label);
}

int main(void) {
    char name[] = "taro";
    const char city[16] = "tokyo";
    printf("%s %s\n", name, city);
    show(name);
    if (strcmp(city, "tokyo") == 0) {
        printf("capital %s\n", city);
    }
    return 0;
}
