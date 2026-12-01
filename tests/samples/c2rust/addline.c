#include <stdio.h>
int add(int a,int b) { return a+b; }
static double half(double x) { return x / 2.0; }
int main(void) { printf("%d %.1f\n", add(2, 3), half(7.0)); return 0; }
