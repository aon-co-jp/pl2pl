#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LIMIT 100
#define TWICE(x) ((x) + (x))

int main(void) {
    char *text = strdup("the quick brown fox jumps over the lazy dog");
    char *hit = strstr(text, "fox");
    if (hit != NULL) {
        printf("found at %d: %s\n", (int)(hit - text), hit);
    }
    if (strstr(text, "cat") == NULL) printf("no cat\n");
    int *a = (int *)malloc(4 * sizeof(int));
    int *b = (int *)malloc(4 * sizeof(int));
    int i;
    for (i = 0; i < 4; i++) { a[i] = i; b[i] = i; }
    printf("cmp=%d\n", memcmp(a, b, 4 * sizeof(int)) == 0);
    b[3] = 9;
    printf("cmp=%d\n", memcmp(a, b, 4 * sizeof(int)) != 0);
    memmove(a + 1, a, 3 * sizeof(int));
    printf("%d %d %d %d\n", a[0], a[1], a[2], a[3]);
    printf("t=%d lim=%d\n", TWICE(LIMIT), LIMIT / 4);
    free(a); free(b); free(text);
    return 0;
}
