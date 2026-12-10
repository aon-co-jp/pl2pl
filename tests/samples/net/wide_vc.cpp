#include "stdafx.h"
#include <cstdio>
#include <cwchar>

int count_up(int n) {
    int s = 0;
    for (int i = 1; i <= n; i++) {
        s += i;
    }
    return s;
}

int _tmain(int argc, _TCHAR* argv[]) {
    wprintf(L"start\n");
    wprintf(L"sum=%d\n", count_up(10));
    int k = 0;
    while (k < 3) {
        wprintf(L"k=%d\n", k);
        k++;
    }
    return 0;
}
