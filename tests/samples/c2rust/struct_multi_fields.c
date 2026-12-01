#include <stdio.h>
#include <string.h>
#include <stdlib.h>
typedef struct P { int x, y; } P;
void swap(int *a, int *b) { int t = *a; *a = *b; *b = t; }
int main(void) {
  const char *names[] = {"zed", "amy", "kim"};
  int n = 3;
  for (int i = 0; i < n - 1; i++)
    for (int j = 0; j < n - 1 - i; j++)
      if (strcmp(names[j], names[j + 1]) > 0) { const char *t = names[j]; names[j] = names[j + 1]; names[j + 1] = t; }
  for (int i = 0; i < n; i++) printf("%s ", names[i]);
  P p = {1, 2}; P *q = &p; q->x += 5; swap(&q->x, &q->y);
  printf("\n%d %d\n", p.x, p.y);
  int *v = malloc(3 * sizeof *v); v[0] = 7; v[1] = v[0] * 2; v[2] = v[1] % 5;
  printf("%d\n", v[0] + v[1] + v[2]); free(v);
  return 0;
}
