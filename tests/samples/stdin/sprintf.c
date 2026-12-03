#include <stdio.h>
#include <string.h>

int main(void) {
    char line[64];
    char head[8];
    char one[4];
    int n = 0;
    for (n = 0; n < 3; n++) {
        sprintf(line, "item-%d: %s 100%%", n * -7, "taro");
        printf("%s\n", line);
    }
    snprintf(head, sizeof(head), "%s", line);
    printf("%s|\n", head);
    snprintf(one, 4, "%d", 123456);
    printf("%s %d\n", one, strlen(one) > 2);
    sprintf(line, "plain");
    strcat(line, head);
    printf("%s\n", line);
    return 0;
}
