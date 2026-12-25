//! `pl2pl vcpp2rust`: Visual C++ 固有の書き方(`stdafx.h`/`pch.h`・`_tmain`/`wmain`・`_TCHAR`・`_T("..")`・
//! `printf_s`/`_tprintf`)を標準 C++ に直してから `c2rust` へ渡す。元を g++ で動かすための小さな互換ヘッダーも持つ。
use regex::Regex;

/// g++ で VC++ の単純なプログラムを動かすための互換ヘッダー(`-I <dir>` で `stdafx.h` として使う)。
pub const SHIM_H: &str =
    "// pl2pl vcpp 互換ヘッダー(g++ 用)\n#pragma once\n#include <cstdio>\n#include <tchar.h>\n";
/// `tchar.h` が無い環境(Linux の g++)向け。
pub const TCHAR_H: &str = "#pragma once\n#include <cstdio>\ntypedef char _TCHAR;\n#define _T(x) x\n#define _tmain main\n#define _tprintf printf\n#define printf_s printf\n";

/// VC++ 固有の書き方を標準 C++ へ直す(変換の前処理)。
pub fn normalize(src: &str, rep: &mut Vec<String>) -> String {
    let inc =
        Regex::new(r#"^\s*#include\s*[<"](stdafx\.h|pch\.h|tchar\.h|targetver\.h)[>"]"#).unwrap();
    let main = Regex::new(r"\b(?:int\s+)?(?:_tmain|wmain)\s*\([^)]*\)").unwrap();
    let t = Regex::new(r#"\b_T\s*\(\s*("(?:[^"\\]|\\.)*")\s*\)"#).unwrap();
    // wcslen は UTF-16 の単位数を返すので、UTF-8 にする前に数を確定させる:
    // (1) `wcslen(L"..")` の直書き、(2) 一度だけ文字列で初期化されて書き換えられない変数
    let u16len = |lit: &str| -> usize {
        let mut n = 0;
        let mut it = lit.chars();
        while let Some(c) = it.next() {
            if c == '\\' {
                it.next();
                n += 1;
            } else {
                n += c.len_utf16();
            }
        }
        n
    };
    let lit_len = Regex::new(
        r#"\b(?:wcslen|_tcslen)\s*\(\s*(?:L|_T\s*\()?\s*"((?:[^"\\]|\\.)*)"\s*\)?\s*\)"#,
    )
    .unwrap();
    let decl = Regex::new(r#"\b(?:const\s+)?(?:wchar_t|_TCHAR|TCHAR)\s*\*\s*(?:const\s+)?(\w+)\s*=\s*L"((?:[^"\\]|\\.)*)"\s*;"#).unwrap();
    // 読むだけの `std::wstring s = L"..";` は `const wchar_t* s` と同じ扱いにし、
    // `s.size()`/`s.length()` は UTF-16 の単位数(VC++ の wstring の長さ)に置き換える
    let wsdecl = Regex::new(r#"(?:std::)?wstring\s+(\w+)\s*=\s*L"((?:[^"\\]|\\.)*)"\s*;"#).unwrap();
    let mut src_s = src.to_string();
    for c in wsdecl.captures_iter(src) {
        let v = &c[1];
        let other = Regex::new(&format!(
            r"\b{v}\s*(?:\+=|=[^=]|\[|\.(?:append|push_back|insert|erase|replace|c_str))"
        ))
        .unwrap()
        .find_iter(src)
        .count();
        if other == 1 {
            let n = u16len(&c[2]);
            // 読むだけなので、宣言を消して使う所へ文字列をそのまま置く(c2rust が cout で表示できる形)
            src_s = src_s.replace(&c[0], "");
            src_s = Regex::new(&format!(r"\b{v}\.(?:size|length)\s*\(\s*\)"))
                .unwrap()
                .replace_all(&src_s, n.to_string().as_str())
                .to_string();
            let lit = format!("L\"{}\"", &c[2]);
            src_s = Regex::new(&format!(r"\b{v}\b"))
                .unwrap()
                .replace_all(&src_s, regex::NoExpand(&lit))
                .to_string();
            continue;
        }
        // `s += L"..";` だけで書き換え、使う行がすべて宣言と同じ深さ(分岐・繰り返しの外)なら、
        // 上から順に今の値を文字列として置いていく
        let add = Regex::new(&format!(r#"^\s*{v}\s*\+=\s*L"((?:[^"\\]|\\.)*)"\s*;\s*$"#)).unwrap();
        let uses = Regex::new(&format!(r"\b{v}\b")).unwrap();
        let ind = |l: &str| l.len() - l.trim_start().len();
        let decl_line = src_s
            .lines()
            .find(|l| l.contains(&c[0]))
            .map(|l| l.to_string())
            .unwrap_or_default();
        let lines_v: Vec<&str> = src_s.lines().filter(|l| uses.is_match(l)).collect();
        let only_add = lines_v
            .iter()
            .filter(|l| !l.contains(&c[0]) && !add.is_match(l))
            .all(|l| {
                !Regex::new(&format!(
                    r"\b{v}\s*(?:\+=|=[^=]|\[|\.(?:append|push_back|insert|erase|replace|c_str))"
                ))
                .unwrap()
                .is_match(l)
            });
        let same_depth = lines_v.iter().all(|l| ind(l) == ind(&decl_line));
        if only_add && same_depth && !decl_line.is_empty() {
            let mut cur = c[2].to_string();
            let mut o = String::new();
            for l in src_s.lines() {
                if l.contains(&c[0]) {
                    continue;
                } else if let Some(a) = add.captures(l) {
                    cur.push_str(&a[1]);
                    continue;
                } else if uses.is_match(l) {
                    let n = u16len(&cur);
                    let l2 = Regex::new(&format!(r"\b{v}\.(?:size|length)\s*\(\s*\)"))
                        .unwrap()
                        .replace_all(l, n.to_string().as_str())
                        .to_string();
                    let lit = format!("L\"{cur}\"");
                    o.push_str(&uses.replace_all(&l2, regex::NoExpand(&lit)));
                } else {
                    o.push_str(l);
                }
                o.push('\n');
            }
            src_s = o;
        } else {
            rep.push(format!("TODO(vcpp): 書き換える wstring `{v}` は未対応(分岐・繰り返しの中、または += 以外の変更)"));
        }
    }
    let src = src_s.as_str();
    let mut known: Vec<(String, usize)> = vec![];
    for c in decl.captures_iter(src) {
        let v = &c[1];
        let assigns = Regex::new(&format!(r"\b{v}\s*=[^=]"))
            .unwrap()
            .find_iter(src)
            .count();
        if assigns == 1 {
            known.push((v.to_string(), u16len(&c[2])));
        }
    }
    let src = lit_len
        .replace_all(src, |c: &regex::Captures| u16len(&c[1]).to_string())
        .to_string();
    let mut src = src;
    for (v, n) in &known {
        src = Regex::new(&format!(r"\b(?:wcslen|_tcslen)\s*\(\s*{v}\s*\)"))
            .unwrap()
            .replace_all(&src, n.to_string().as_str())
            .to_string();
    }
    let src = src.as_str();
    let mut out = String::new();
    for l in src.lines() {
        if inc.is_match(l) {
            continue;
        }
        // 画面の文字コード設定(setlocale・_setmode)は、変換後の Rust が常に UTF-8 で出すので不要
        let lt = l.trim_start();
        if lt.starts_with("setlocale(")
            || lt.starts_with("_setmode(")
            || lt.starts_with("std::locale::global(")
            || lt.contains(".imbue(")
            || lt.starts_with("#include <clocale>")
            || lt.starts_with("#include <locale.h>")
            || lt.starts_with("#include <io.h>")
            || lt.starts_with("#include <fcntl.h>")
        {
            continue;
        }
        if l.trim_start().starts_with("#pragma once") {
            continue;
        }
        let mut s = main.replace_all(l, "int main()").to_string();
        s = t.replace_all(&s, "$1").to_string();
        s = s
            .replace("printf_s(", "printf(")
            .replace("_tprintf(", "printf(")
            .replace("wprintf(", "printf(");
        // ワイド文字: 中身が ASCII だけなら普通の文字列として扱う(出力は同じ)
        let wide = Regex::new(r#"\bL("(?:[^"\\]|\\.)*")"#).unwrap();
        let mut non_ascii = false;
        s = wide
            .replace_all(&s, |c: &regex::Captures| {
                if !c[1].is_ascii() {
                    non_ascii = true;
                }
                c[1].to_string()
            })
            .to_string();
        let tw = Regex::new(r"\b(?:_TCHAR|TCHAR|wchar_t)\b").unwrap();
        s = tw.replace_all(&s, "char").to_string();
        // `char* name` は c2rust が読める `char *name` の形にそろえる
        s = Regex::new(r"\bchar\s*\*\s*(\w)")
            .unwrap()
            .replace_all(&s, "char *$1")
            .to_string();
        s = s
            .replace("std::wcout", "std::cout")
            .replace("wcout", "cout")
            .replace("wcslen(", "strlen(")
            .replace("_tcslen(", "strlen(")
            .replace("wcscmp(", "strcmp(")
            .replace("_tcscmp(", "strcmp(");
        // 書式の %ls(ワイド文字列)は狭い文字列になったので %s
        s = s.replace("%ls", "%s");
        // ASCII 以外のワイド文字列は UTF-8 の文字列にする。表示は同じだが、長さ(wcslen)や添字は
        // UTF-16 の文字数と UTF-8 のバイト数で違うので、それらを使う行は報告する
        if non_ascii && (l.contains("wcslen") || l.contains("_tcslen") || l.contains('[')) {
            rep.push(format!(
                "TODO(vcpp): ASCII 以外のワイド文字列の長さ・添字は UTF-16 と UTF-8 で違う: {}",
                l.trim()
            ));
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
    fn wcslen_counts_utf16_units() {
        // VC++ の wchar_t は UTF-16: BMP 外の文字(𝄞)は 2 単位(Linux の g++ は UTF-32 で 1)
        let mut r = vec![];
        let n = super::normalize("int main() {\n const wchar_t* s = L\"日本\";\n int a = wcslen(s);\n int b = wcslen(L\"a𝄞\");\n}\n", &mut r);
        assert!(n.contains("int a = 2;"), "{n}");
        assert!(n.contains("int b = 3;"), "{n}");
    }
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
