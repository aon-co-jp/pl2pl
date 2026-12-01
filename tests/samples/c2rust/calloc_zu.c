#include <stdio.h>
#include <string.h>
#include <stdlib.h>
int main(void) {
  char buf[32]; strcpy(buf, "abc"); strcat(buf, "def");
  int *a = (int*)calloc(4, sizeof(int)); for (int i = 0; i < 4; i++) a[i] = i * i;
  int s = 0; for (int i = 0; i < 4; i++) s += a[i];
  printf("%s %d %zu\n", buf, s, strlen(buf)); free(a);
  return 0; }
