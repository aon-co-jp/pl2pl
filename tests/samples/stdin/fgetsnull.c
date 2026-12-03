#include <stdio.h>
#include <string.h>

int main(void) {
    char line[32] = "";
    int count = 0;

    if (fgets(line, sizeof(line), stdin) == NULL) {
        printf("empty\n");
        return 0;
    }
    printf("first=%s", line);
    while (count < 100) {
        if (fgets(line, 32, stdin) == NULL) {
            break;
        }
        count++;
    }
    if (fgets(line, sizeof line, stdin) == NULL) {
        printf("|count=%d last=%s|\n", count, line);
    }
    return 0;
}
