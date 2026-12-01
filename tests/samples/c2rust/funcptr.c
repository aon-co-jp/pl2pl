#include <stdio.h>
static int dbl(int x) { return x * 2; }
static int sq(int x) { return x * x; }
static int apply(int (*f)(int), int v) { return f(v); }
int main() {
  printf("%d %d\n", apply(dbl, 4), apply(sq, 5));
  return 0;
}
