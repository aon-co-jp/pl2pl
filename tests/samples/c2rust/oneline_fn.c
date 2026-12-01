#include <stdio.h>
#include <stdlib.h>
typedef struct Node { int v; struct Node *next; } Node;
Node *push(Node *h, int v) { Node *n = (Node*)malloc(sizeof(Node)); n->v = v; n->next = h; return n; }
int main(void) { Node *h = NULL; h = push(h, 3); h = push(h, 4); printf("%d\n", h->v + h->next->v); return 0; }
