#include <stdio.h>
#include <string.h>
#include <ctype.h>
#include <stdlib.h>

#define MAXW 64

typedef struct {
  char word[32];
  int count;
} Entry;

static Entry table[MAXW];
static int nentries = 0;

static int find(const char *w) {
  for (int i = 0; i < nentries; i++)
    if (strcmp(table[i].word, w) == 0) return i;
  return -1;
}

static void add(const char *w) {
  int i = find(w);
  if (i >= 0) { table[i].count++; return; }
  if (nentries < MAXW) {
    strcpy(table[nentries].word, w);
    table[nentries].count = 1;
    nentries++;
  }
}

int main(void) {
  const char *text = "the quick brown fox jumps over the lazy dog the end";
  char buf[32];
  int n = 0;
  for (int i = 0; ; i++) {
    char c = text[i];
    if (isalpha(c)) {
      buf[n++] = tolower(c);
    } else {
      if (n > 0) { buf[n] = 0; add(buf); n = 0; }
      if (c == 0) break;
    }
  }
  for (int i = 0; i < nentries; i++)
    printf("%-6s %d\n", table[i].word, table[i].count);
  printf("total %d\n", nentries);
  return 0;
}
