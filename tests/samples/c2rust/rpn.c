#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

#define STACK_MAX 32

static double stack[STACK_MAX];
static int sp = 0;

static void push(double v) {
  if (sp >= STACK_MAX) {
    printf("overflow\n");
    return;
  }
  stack[sp++] = v;
}

static double pop(void) {
  if (sp == 0) {
    printf("underflow\n");
    return 0.0;
  }
  return stack[--sp];
}

static void eval(const char *expr) {
  char tok[16];
  int n = 0;
  sp = 0;
  for (int i = 0; ; i++) {
    char c = expr[i];
    if (c != ' ' && c != '\0') {
      tok[n++] = c;
      continue;
    }
    if (n > 0) {
      tok[n] = '\0';
      n = 0;
      if (isdigit(tok[0])) {
        push(atof(tok));
      } else {
        double b = pop();
        double a = pop();
        switch (tok[0]) {
          case '+': push(a + b); break;
          case '-': push(a - b); break;
          case '*': push(a * b); break;
          case '/': push(b != 0.0 ? a / b : 0.0); break;
          default: printf("bad op %c\n", tok[0]);
        }
      }
    }
    if (c == '\0') break;
  }
  printf("%s = %.2f\n", expr, pop());
}

int main(void) {
  eval("3 4 +");
  eval("5 1 2 + 4 * + 3 -");
  eval("10 4 /");
  eval("2 x");
  return 0;
}
