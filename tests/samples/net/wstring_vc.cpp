#include "stdafx.h"
#include <iostream>
#include <string>

int _tmain(int argc, _TCHAR* argv[]) {
    std::locale::global(std::locale("C.UTF-8"));
    std::wcout.imbue(std::locale());
    std::wstring s = L"日本語";
    std::wcout << s << L" " << s.size() << std::endl;
    std::wcout << L"こんにちは、世界" << std::endl;
    for (int i = 1; i <= 2; i++) {
        std::wcout << L"行" << i << L" ✓" << std::endl;
    }
    return 0;
}
