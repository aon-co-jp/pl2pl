#include <stdio.h>
#include <stdlib.h>
static int cmp(const void *a, const void *b) { return *(const int *)a - *(const int *)b; }
static int bsearch_i(const int *v, int n, int key) {
  int lo = 0, hi = n - 1;
  while (lo <= hi) {
    int mid = lo + (hi - lo) / 2;
    if (v[mid] == key) return mid;
    if (v[mid] < key) lo = mid + 1; else hi = mid - 1;
  }
  return -1;
}
int main(void) {
  int v[8] = {9, 3, 7, 1, 8, 2, 6, 4};
  qsort(v, 8, sizeof(int), cmp);
  for (int i = 0; i < 8; i++) printf("%d%c", v[i], i == 7 ? '\n' : ' ');
  printf("%d %d\n", bsearch_i(v, 8, 6), bsearch_i(v, 8, 5));
  int total = 0;
  for (int i = 0; i < 8; i += 2) total += v[i];
  printf("%d %ld\n", total, (long)total * 1000000);
  return 0;
}
