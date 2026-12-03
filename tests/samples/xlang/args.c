#include <stdio.h>
#include <stdlib.h>
#include <string.h>
int main(int argc, char *argv[]) {
    int i;
    int sum = 0;
    for (i = 1; i < argc; i++) {
        sum += atoi(argv[i]);
    }
    printf("argc=%d sum=%d\n", argc, sum);
    if (argc > 1) {
        double d = atof(argv[1]);
        printf("first=%.3f\n", d);
    }
    for (i = 1; i < argc; i++) {
        printf("[%s]\n", argv[i]);
    }
    if (argc > 2) {
        printf("%s and %s\n", argv[2], argv[1]);
    }
    for (i = 1; i < argc; i++) {
        if (strcmp(argv[i], "-v") == 0) {
            printf("verbose at %d\n", i);
        } else if (!strcmp(argv[i], "x")) {
            printf("x at %d\n", i);
        }
        if (strcmp("5", argv[i]) != 0) {
            printf("not five\n");
        }
    }
    return 0;
}
