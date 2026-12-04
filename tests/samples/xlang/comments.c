#include <stdio.h>

/* ファイルの先頭のコメント (括弧が
   複数行) */

int main(void) {
    int i = 0; /* 回数 */
    int s = 0;
    /*
     * 説明 { 波括弧
     */
    do
        i += 1;
    while (i < 5);
    printf("%d %d /* not a comment */\n", i, s); /* 末尾 */
    do {
        i--; // 戻す
    } while (i > 1 /* 途中 */);
    /* s = 100; */
    for (i = 0; i < 3; i++) /* 繰り返し */
        s += i;
    if (s > 0) { /* 開き } */
        printf("%d %d\n", i, s);
    }
    return 0;
}
