#include <stdio.h>
void fill(int a[], int n) {
    for (int i = 0; i < n; i++) {
        a[i] = i * i;
    }
}
int total(int a[], int n) {
    int s = 0;
    for (int i = 0; i < n; i++) {
        s += a[i];
    }
    return s;
}
int main(void) {
    int v[5] = {1};
    printf("before=%d\n", total(v, 5));
    fill(v, 5);
    int t = total(v, 5);
    printf("after=%d last=%d\n", t, v[4]);
    return 0;
}
