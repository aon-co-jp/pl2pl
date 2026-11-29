#include <stdio.h>
#include <string.h>
int main(void) {
  char a[16] = "hello world";
  char b[16];
  strncpy(b, a, 5);
  b[5] = '\0';
  printf("%s %d\n", b, strncmp(a, "help", 3));
  char *p = strchr(a, 'w');
  printf("%s\n", p);
  char z[8];
  memset(z, 'x', 7);
  z[7] = 0;
  printf("%s %u\n", z, 42u);
  return 0;
}
