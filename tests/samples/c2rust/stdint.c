#include <stdio.h>
#include <stdint.h>
int main(void) {
  uint8_t x = 200;
  uint32_t h = 21661u;
  const char *s = "abc";
  for (int i = 0; s[i]; i++) { h ^= (uint8_t)s[i]; h *= 31u; h %= 1000003; }
  int16_t t = -5;
  printf("%d %u %d\n", x, h, t);
  size_t n = sizeof(s);
  printf("%d\n", (int)n > 0);
  return 0;
}
