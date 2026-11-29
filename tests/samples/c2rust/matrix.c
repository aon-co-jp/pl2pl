#include <stdio.h>
#define N 3
typedef struct { int r, c; double v[N][N]; } Mat;
static void mul(const Mat *a, const Mat *b, Mat *out) {
  for (int i = 0; i < N; i++)
    for (int j = 0; j < N; j++) {
      double s = 0;
      for (int k = 0; k < N; k++) s += a->v[i][k] * b->v[k][j];
      out->v[i][j] = s;
    }
}
int main(void) {
  Mat a, b, c;
  for (int i = 0; i < N; i++)
    for (int j = 0; j < N; j++) { a.v[i][j] = i + j; b.v[i][j] = (i == j) ? 2.0 : 0.5; }
  mul(&a, &b, &c);
  for (int i = 0; i < N; i++) {
    for (int j = 0; j < N; j++) printf("%6.2f ", c.v[i][j]);
    printf("\n");
  }
  return 0;
}
