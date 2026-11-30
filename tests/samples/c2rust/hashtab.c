#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define NB 8

struct Node {
  char *key;
  int val;
  struct Node *next;
};

static struct Node *buckets[NB];

static unsigned hash(const char *s) {
  unsigned h = 5381;
  while (*s) {
    h = h * 33 + (unsigned char)*s;
    s++;
  }
  return h % NB;
}

static void put(const char *k, int v) {
  unsigned b = hash(k);
  for (struct Node *p = buckets[b]; p; p = p->next) {
    if (strcmp(p->key, k) == 0) { p->val = v; return; }
  }
  struct Node *n = (struct Node *)malloc(sizeof(struct Node));
  n->key = strdup(k);
  n->val = v;
  n->next = buckets[b];
  buckets[b] = n;
}

static int get(const char *k, int *out) {
  for (struct Node *p = buckets[hash(k)]; p; p = p->next)
    if (strcmp(p->key, k) == 0) { *out = p->val; return 1; }
  return 0;
}

int main(void) {
  put("alpha", 1);
  put("beta", 2);
  put("gamma", 3);
  put("alpha", 10);
  int v;
  const char *names[4] = {"alpha", "beta", "delta", "gamma"};
  for (int i = 0; i < 4; i++) {
    if (get(names[i], &v)) printf("%s=%d\n", names[i], v);
    else printf("%s missing\n", names[i]);
  }
  return 0;
}
