#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define N 4
#define SWAP(t, a, b) { t tmp = a; a = b; b = tmp; }

struct Rec {
    char *name;
    int score;
};

int main(void) {
    char **names = (char **)malloc(N * sizeof(char *));
    const char *src[N] = {"delta", "alpha", "charlie", "bravo"};
    int i, j;
    for (i = 0; i < N; i++) {
        names[i] = (char *)malloc(strlen(src[i]) + 1);
        strcpy(names[i], src[i]);
    }
    for (i = 0; i < N - 1; i++)
        for (j = 0; j < N - 1 - i; j++)
            if (strcmp(names[j], names[j + 1]) > 0) SWAP(char *, names[j], names[j + 1]);
    for (i = 0; i < N; i++) printf("%s\n", names[i]);
    struct Rec r;
    r.name = names[0];
    r.score = 10;
    struct Rec *pr = &r;
    pr->score += 5;
    printf("%s %d\n", pr->name, pr->score);
    for (i = 0; i < N; i++) free(names[i]);
    free(names);
    return 0;
}
