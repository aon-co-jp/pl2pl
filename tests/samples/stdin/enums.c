#include <stdio.h>

enum color { RED, GREEN, BLUE = 10, BLACK };

typedef enum {
    OFF = -1,
    ON, // zero
    AUTO = ON + 5,
    MANUAL
} mode;

enum { LIMIT = 3 };

enum color next(enum color c) {
    if (c == RED) {
        return GREEN;
    }
    if (c == GREEN) {
        return BLUE;
    }
    return BLACK;
}

int main(void) {
    enum color c = RED;
    enum color d;
    mode m = AUTO;
    int i;
    int slot[LIMIT] = {4, 5};
    printf("%d %d %d\n", slot[0], slot[LIMIT - 1], slot[1] + BLACK - BLUE);

    for (i = 0; i < LIMIT; i++) {
        c = next(c);
        printf("%d ", c);
    }
    printf("\n");
    d = BLACK;
    switch (d) {
    case BLUE:
        printf("blue\n");
        break;
    case BLACK:
        printf("black %d\n", d);
        break;
    default:
        printf("other\n");
    }
    printf("%d %d %d %d RED=%d\n", OFF, ON, m, MANUAL, RED);
    if (m == AUTO && c != RED) {
        m = OFF;
    }
    printf("%d\n", m);
    return 0;
}
