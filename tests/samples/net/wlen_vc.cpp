#include "stdafx.h"
#include <clocale>
#include <cwchar>

int _tmain(int argc, _TCHAR* argv[]) {
    setlocale(LC_ALL, "C.UTF-8");
    const wchar_t* name = L"日本語テキスト";
    int a = (int)wcslen(name);
    int b = (int)wcslen(L"ab✓あ");
    wprintf(L"%ls %d %d\n", name, a, b);
    return 0;
}
