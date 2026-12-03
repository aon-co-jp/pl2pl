#include <stdio.h>
#include <string.h>
#include <stdlib.h>

int main(void) {
    char head[64] = "";
    char line[8] = "";
    int total = 0;
    int count = 0;

    if (fgets(head, sizeof(head), stdin) != NULL) {
        head[strcspn(head, "\n")] = '\0';
        printf("head=[%s] %d\n", head, strlen(head));
    }
    fgets(head, 64, stdin);
    printf("second=%d\n", atoi(head));
    while (fgets(line, sizeof(line), stdin) != NULL) {
        count++;
        total += atoi(line);
        line[strcspn(line, "\n")] = 0;
        if (strcmp(line, "end") == 0) {
            break;
        }
        printf("<%s>", line);
    }
    printf("\ncount=%d total=%d last=[%s]\n", count, total, line);
    while (fgets(head, sizeof head, stdin)) {
        printf("%s", head);
    }
    printf("|%s|\n", head);
    return 0;
}
