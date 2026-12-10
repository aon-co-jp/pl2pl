#include "stdafx.h"
#include <iostream>
#include <cstdio>
using namespace std;

int square(int x) {
    return x * x;
}

int _tmain(int argc, _TCHAR* argv[]) {
    int total = 0;
    for (int i = 1; i <= 5; i++) {
        total += square(i);
    }
    int n = 3;
    while (n > 0) {
        cout << "n=" << n << endl;
        n--;
    }
    if (total > 50) {
        printf_s("big %d\n", total);
    } else {
        printf("small %d\n", total);
    }
    cout << "sq7=" << square(7) << endl;
    return 0;
}
