#include <stdio.h>
#include <stdlib.h>
typedef struct Node { int v; struct Node *next; } Node;
static Node *push(Node *h, int v) {
  Node *n = malloc(sizeof(Node));
  n->v = v;
  n->next = h;
  return n;
}
int main() {
  Node *h = NULL;
  for (int i = 1; i <= 5; i++) {
    h = push(h, i * i);
  }
  int s = 0;
  while (h) {
    Node *t = h->next;
    s += h->v;
    free(h);
    h = t;
  }
  printf("%d\n", s);
  return 0;
}
