//! `pl2pl vcpp2rust`: Visual C++ 固有の書き方(`stdafx.h`/`pch.h`・`_tmain`/`wmain`・`_TCHAR`・`_T("..")`・
//! `printf_s`/`_tprintf`)を標準 C++ に直してから `c2rust` へ渡す。元を g++ で動かすための小さな互換ヘッダーも持つ。
use regex::Regex;

/// g++ で VC++ の単純なプログラムを動かすための互換ヘッダー(`-I <dir>` で `stdafx.h` として使う)。
pub const SHIM_H: &str = "// pl2pl vcpp 互換ヘッダー(g++ 用)\n#pragma once\n#include <cstdio>\n#include <tchar.h>\n";
/// `tchar.h` が無い環境(Linux の g++)向け。
pub const TCHAR_H: &str = "#pragma once\n#include <cstdio>\ntypedef char _TCHAR;\n#define _T(x) x\n#define _tmain main\n#define _tprintf printf\n#define printf_s printf\n";

/// VC++ 固有の書き方を標準 C++ へ直す(変換の前処理)。
pub fn normalize(src: &str, rep: &mut Vec<String>) -> String {
    let inc = Regex::new(r#"^\s*#include\s*[<"](stdafx\.h|pch\.h|tchar\.h|targetver\.h)[>"]"#).unwrap();
    let main = Regex::new(r"\b(?:int\s+)?(?:_tmain|wmain)\s*\([^)]*\)").unwrap();
    let t = Regex::new(r#"\b_T\s*\(\s*("(?:[^"\\]|\\.)*")\s*\)"#).unwrap();
    let mut out = String::new();
    for l in src.lines() {
        if inc.is_match(l) {
            continue;
        }
        if l.trim_start().starts_with("#pragma once") {
            continue;
        }
        let mut s = main.replace_all(l, "int main()").to_string();
        s = t.replace_all(&s, "$1").to_string();
        s = s.replace("printf_s(", "printf(").replace("_tprintf(", "printf(").replace("wprintf(", "printf(");
        if s.contains("_TCHAR") || s.contains("TCHAR") || s.contains("L\"") {
            rep.push(format!("TODO(vcpp): ワイド文字・TCHAR は未対応: {}", l.trim()));
        }
        out.push_str(&s);
        out.push('\n');
    }
    out
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let n = normalize(src, rep);
    crate::c2rust::convert(&n, name, rep)
}

#[cfg(test)]
mod tests {
    #[test]
    fn vc_specific_parts_become_standard() {
        let mut r = vec![];
        let s = super::normalize("#include \"stdafx.h\"\nint _tmain(int argc, _TCHAR* argv[]) {\n_tprintf(_T(\"a %d\"), 1);\nprintf_s(\"b\");\n}\n", &mut r);
        assert!(!s.contains("stdafx"), "{s}");
        assert!(s.contains("int main() {"), "{s}");
        assert!(s.contains("printf(\"a %d\", 1);"), "{s}");
        assert!(s.contains("printf(\"b\");"), "{s}");
    }
}
