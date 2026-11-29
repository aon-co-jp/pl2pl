#include <stdio.h>
#include <stdlib.h>
typedef unsigned int uint;
int gcd(int a, int b) { return b == 0 ? a : gcd(b, a % b); }
int main(void) {
  uint u = 4000000000u;
  long long big = 1LL << 40;
  int *arr = (int *)malloc(5 * sizeof(int));
  for (int i = 0; i < 5; i++) arr[i] = i * i;
  int s = 0;
  for (int i = 0; i < 5; i++) s += arr[i];
  printf("%u %lld %d %d\n", u, big, s, gcd(48, 18));
  free(arr);
  do { s -= 7; } while (s > 0);
  printf("%d %5.1f %c\n", s, 3.14159, 'A' + 2);
  return abs(-3) == 3 ? 0 : 1;
}
