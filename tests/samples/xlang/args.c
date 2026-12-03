#include <stdio.h>
#include <stdlib.h>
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
    return 0;
}
