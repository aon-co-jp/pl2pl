#include "stdafx.h"
#include <clocale>
#include <cwchar>

int _tmain(int argc, _TCHAR* argv[]) {
    setlocale(LC_ALL, "C.UTF-8");
    wprintf(L"こんにちは %d\n", 3);
    wprintf(L"%ls と %ls\n", L"日本語", L"Rust");
    for (int i = 1; i <= 2; i++) {
        wprintf(L"第%d回 ✓\n", i);
    }
    return 0;
}
