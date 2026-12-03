#include <stdio.h>
#include <string.h>
#include <stdlib.h>

int main(void) {
    char name[64] = "";
    char word[64] = "";
    int n = 0;
    int count = 0;
    int total = 0;

    scanf("%s %d", name, &n);
    printf("name=[%s] n=%d len=%d\n", name, n, strlen(name));
    while (scanf("%s", word) == 1) {
        if (strcmp(word, "end") == 0) {
            break;
        }
        count++;
        total += atoi(word);
        printf("<%s>", word);
    }
    printf("\ncount=%d total=%d last=%s\n", count, total, word);
    return 0;
}
