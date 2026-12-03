#include <stdio.h>
#include <string.h>

int count(const char *s) {
    int n = strlen(s);
    return n;
}

int main(void) {
    char name[] = "taro";
    const char *city = "東京";
    int total = 0;
    int i = 0;
    total = strlen(name) + strlen(city);
    printf("%d %d\n", total, count("hello"));
    for (i = 0; i < strlen(name); i++) {
        total += i;
    }
    if (strlen(city) > 4) {
        printf("bytes %d\n", total);
    }
    return 0;
}
