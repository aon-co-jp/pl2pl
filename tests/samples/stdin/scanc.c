#include <stdio.h>
#include <string.h>

int main(void) {
    char name[8] = "";
    char word[64] = "";
    char op = '-';
    char raw = '-';
    int count = 0;

    scanf("%7s", name);
    printf("name=[%s] %d\n", name, strlen(name));
    scanf("%c", &raw);
    printf("raw=%d\n", raw);
    scanf(" %c", &op);
    printf("op=%c\n", op);
    if (scanf("%3s", word) == 1) {
        printf("word=[%s]\n", word);
    }
    while (scanf(" %c", &op) == 1) {
        if (op == '!') {
            break;
        }
        count++;
        putchar(op);
    }
    printf("\ncount=%d\n", count);
    while (scanf("%5s", word) == 1) {
        printf("<%s>", word);
    }
    printf("|%s|\n", word);
    while (scanf("%c", &raw) == 1) {
        printf("%d,", raw);
    }
    printf("\n");
    return 0;
}
