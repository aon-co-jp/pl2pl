//! `pl2pl c2rust`: 単純な C を Rust へ書き換える。行ごとの変換で、式は型つきの小さな構文解析器で読む。
//! わからない行は黙って捨てず `// TODO(c2rust): 元の行` として残し、レポートにも載せる。
//! 対応: 整数・小数の変数、四則と比較(整数と小数を混ぜた式は C と同じく小数へ暗黙変換)、if / while / for、
//! 関数、printf、固定長の配列(1次元・2次元)、配列を関数に渡す(`int a[]` → `&mut [i32]`)、
//! 単純な構造体(`struct P { int x; double y; };`、変数・初期化・配列・`.`/`->`)、
//! 出力用のポインタ引数(`void f(int *x)` → `x: &mut i32`、呼び出し `f(&v)` → `f(&mut v)`)、break / continue。
//! ポインタ変数(`int *p` → 生ポインタ `*mut i32`、読み書きは `unsafe`)、malloc/calloc/free、
//! 文字列(`char s[N]`・`char *`、strlen/strcpy/strcat/strcmp/atoi、printf の %s・%c・幅指定)、
//! `#define 名前 値`、ファイル入出力(fopen/fprintf/fputs/fgets/fclose)、`int a, b;` の複数宣言、
//! sqrt などの数学関数、`f(a, a[0])` の借用エラー回避(引数を先に一時変数へ)。
//! 追加(2026-12-02): realloc/memcpy/memmove/memcmp/strstr、`char **`(ポインターのポインター)の宣言・キャスト、char* 欄を持つ構造体、文ブロックのマクロ(`SWAP(t, a, b)`)。
//! 未対応(TODO のまま): 複雑なマクロ・scanf の一部など。
use regex::Regex;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
enum T {
    I32,
    I64,
    F32,
    F64,
    Bool,
    Arr(Box<T>, usize),
    Slice(Box<T>),
    St(String),
    Ptr(Box<T>),
    Char,
    File,
    Raw(Box<T>),
    Null,
    Fn(Vec<T>, Option<Box<T>>),
}

fn rs(t: &T) -> String {
    match t {
        T::I32 => "i32".into(),
        T::I64 => "i64".into(),
        T::F32 => "f32".into(),
        T::F64 => "f64".into(),
        T::Bool => "bool".into(),
        T::Arr(e, n) => format!("[{}; {n}]", rs(e)),
        T::Slice(e) => format!("&mut [{}]", rs(e)),
        T::St(s) => s.clone(),
        T::Ptr(e) => format!("&mut {}", rs(e)),
        T::Char => "u8".into(),
        T::File => "CFile".into(),
        T::Raw(e) => format!("*mut {}", rs(e)),
        T::Null => "*mut u8".into(),
        T::Fn(ps, r) => format!(
            "fn({}){}",
            ps.iter().map(rs).collect::<Vec<_>>().join(", "),
            r.as_ref()
                .map(|t| format!(" -> {}", rs(t)))
                .unwrap_or_default()
        ),
    }
}

fn zero(t: &T) -> String {
    match t {
        T::I32 | T::I64 | T::Char => "0".into(),
        T::Raw(_) | T::Null => "std::ptr::null_mut()".into(),
        T::F32 | T::F64 => "0.0".into(),
        T::Bool => "false".into(),
        T::Arr(e, n) => format!("[{}; {n}]", zero(e)),
        T::St(s) if is_raw_struct(t) => "unsafe { std::mem::zeroed() }".into(),
        T::St(s) => format!("{s}::default()"),
        _ => "Default::default()".into(),
    }
}

fn base_ty(t: &str) -> Option<T> {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(s) = t.strip_prefix("struct ") {
        return STRUCTS
            .with(|m| m.borrow().contains_key(s.trim()))
            .then(|| T::St(s.trim().to_string()));
    }
    match t.as_str() {
        "int" | "short" => Some(T::I32),
        "unsigned" | "unsigned int" | "unsigned long" | "unsigned long long" | "unsigned short" => {
            Some(T::I64)
        }
        "long" | "long long" => Some(T::I64),
        "double" => Some(T::F64),
        "float" => Some(T::F32),
        "char" | "unsigned char" => Some(T::Char),
        "FILE" => Some(T::File),
        _ => None,
    }
}

fn is_float(t: &T) -> bool {
    matches!(t, T::F32 | T::F64)
}
fn is_num(t: &T) -> bool {
    matches!(t, T::I32 | T::I64 | T::F32 | T::F64 | T::Bool | T::Char)
}
fn is_int(t: &T) -> bool {
    matches!(t, T::I32 | T::I64 | T::Char)
}

thread_local! {
    static VARS: RefCell<HashMap<String, T>> = Default::default();
    static STRUCTS: RefCell<HashMap<String, Vec<(String, T)>>> = Default::default();
    static FUNCS: RefCell<HashMap<String, (Vec<T>, Option<T>)>> = Default::default();
    static ALIAS: RefCell<HashMap<String, String>> = Default::default();
    static DEFINES: RefCell<HashMap<String, String>> = Default::default();
    static UNSAFE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // 関数の外の変数(`static mut`)。MASTER は全部、ACTIVE は今の関数で局所変数に隠されていないもの
    // 他の構造体(自分を含む)へのポインター欄を持つ構造体と、それに指される構造体(連結リストなど)。
    // これらへのポインターは `&mut` ではなく生ポインター(`*mut`)で表す
    static RAWSTRUCTS: RefCell<std::collections::HashSet<String>> = Default::default();
    static GLOB_MASTER: RefCell<std::collections::HashSet<String>> = Default::default();
    static GLOB_ACTIVE: RefCell<std::collections::HashSet<String>> = Default::default();
}

fn mark() {
    UNSAFE.with(|u| u.set(true));
}
fn take_unsafe() -> bool {
    UNSAFE.with(|u| u.replace(false))
}
fn us(e: String) -> String {
    if take_unsafe() {
        format!(
            "unsafe /* {} */ {{ {e} }}",
            crate::i18n::cm("unsafe_reason", &[])
        )
    } else {
        e
    }
}

/// C の標準関数(文字列・メモリ・ファイル)を、出力の末尾に付ける小さな関数へ対応づける
fn builtins() {
    let c = || T::Raw(Box::new(T::Char));
    let f = || T::Raw(Box::new(T::File));
    let list: Vec<(&str, &str, Vec<T>, Option<T>)> = vec![
        ("strlen", "c_strlen", vec![c()], Some(T::I32)),
        ("isalpha", "c_isalpha", vec![T::I32], Some(T::I32)),
        ("isdigit", "c_isdigit", vec![T::I32], Some(T::I32)),
        ("isalnum", "c_isalnum", vec![T::I32], Some(T::I32)),
        ("isspace", "c_isspace", vec![T::I32], Some(T::I32)),
        ("isupper", "c_isupper", vec![T::I32], Some(T::I32)),
        ("islower", "c_islower", vec![T::I32], Some(T::I32)),
        ("ispunct", "c_ispunct", vec![T::I32], Some(T::I32)),
        ("toupper", "c_toupper", vec![T::I32], Some(T::I32)),
        ("tolower", "c_tolower", vec![T::I32], Some(T::I32)),
        ("strcpy", "c_strcpy", vec![c(), c()], Some(c())),
        ("strcat", "c_strcat", vec![c(), c()], Some(c())),
        ("strcmp", "c_strcmp", vec![c(), c()], Some(T::I32)),
        ("atoi", "c_atoi", vec![c()], Some(T::I32)),
        ("strdup", "c_strdup", vec![c()], Some(c())),
        ("strncpy", "c_strncpy", vec![c(), c(), T::I32], Some(c())),
        ("strncmp", "c_strncmp", vec![c(), c(), T::I32], Some(T::I32)),
        ("strchr", "c_strchr", vec![c(), T::I32], Some(c())),
        ("strrchr", "c_strrchr", vec![c(), T::I32], Some(c())),
        ("memset", "c_memset", vec![c(), T::I32, T::I32], Some(c())),
        ("atof", "c_atof", vec![c()], Some(T::F64)),
        ("atol", "c_atol", vec![c()], Some(T::I64)),
        ("malloc", "c_malloc", vec![T::I32], Some(c())),
        ("calloc", "c_calloc", vec![T::I32, T::I32], Some(c())),
        ("realloc", "c_realloc", vec![c(), T::I32], Some(c())),
        ("memcpy", "c_memcpy", vec![c(), c(), T::I32], Some(c())),
        ("memmove", "c_memmove", vec![c(), c(), T::I32], Some(c())),
        ("memcmp", "c_memcmp", vec![c(), c(), T::I32], Some(T::I32)),
        ("strstr", "c_strstr", vec![c(), c()], Some(c())),
        ("free", "c_free", vec![c()], None),
        ("fopen", "c_fopen", vec![c(), c()], Some(f())),
        ("fclose", "c_fclose", vec![f()], Some(T::I32)),
        ("fgets", "c_fgets", vec![c(), T::I32, f()], Some(c())),
        ("fputs", "c_fputs_p", vec![c(), f()], Some(T::I32)),
    ];
    for (n, a, ps, r) in list {
        FUNCS.with(|m| m.borrow_mut().insert(n.into(), (ps, r)));
        ALIAS.with(|m| m.borrow_mut().insert(n.into(), a.into()));
    }
}

/// 出力の末尾に付ける実行時の小さな関数(C の標準ライブラリの代わり)
const RUNTIME: &str = r#"
// ---- pl2pl c2rust の実行時関数(C の標準ライブラリの代わり) ----
fn c_strlen(p: *mut u8) -> i32 { let mut n = 0; unsafe { while *p.add(n) != 0 { n += 1; } } n as i32 }
fn c_isalpha(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_alphabetic()) as i32 }
fn c_isdigit(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_digit()) as i32 }
fn c_isalnum(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_alphanumeric()) as i32 }
fn c_isspace(c: i32) -> i32 { (c == 32 || (9..=13).contains(&c)) as i32 }
fn c_isupper(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_uppercase()) as i32 }
fn c_islower(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_lowercase()) as i32 }
fn c_ispunct(c: i32) -> i32 { (c >= 0 && c < 128 && (c as u8).is_ascii_punctuation()) as i32 }
fn c_toupper(c: i32) -> i32 { if (97..=122).contains(&c) { c - 32 } else { c } }
fn c_tolower(c: i32) -> i32 { if (65..=90).contains(&c) { c + 32 } else { c } }
fn c_strcpy(d: *mut u8, s: *mut u8) -> *mut u8 { unsafe { let mut i = 0; loop { let c = *s.add(i); *d.add(i) = c; if c == 0 { break; } i += 1; } } d }
fn c_strcat(d: *mut u8, s: *mut u8) -> *mut u8 { let n = c_strlen(d) as usize; c_strcpy(d.wrapping_add(n), s); d }
fn c_strcmp(a: *mut u8, b: *mut u8) -> i32 { unsafe { let mut i = 0; loop { let (x, y) = (*a.add(i), *b.add(i)); if x != y || x == 0 { return x as i32 - y as i32; } i += 1; } } }
fn c_atoi(p: *mut u8) -> i32 { let s = c_str(p).trim_start(); let mut n: i32 = 0; let mut neg = false; for (k, c) in s.chars().enumerate() { if k == 0 && (c == '-' || c == '+') { neg = c == '-'; continue; } match c.to_digit(10) { Some(d) => n = n * 10 + d as i32, None => break } } if neg { -n } else { n } }
fn c_strdup(s: *mut u8) -> *mut u8 { let n = c_strlen(s) as usize; let d = c_malloc((n + 1) as i32); c_strcpy(d, s); d }
fn c_strncpy(d: *mut u8, s: *mut u8, n: i32) -> *mut u8 { unsafe { let mut i = 0usize; let mut end = false; while i < n.max(0) as usize { let c = if end { 0 } else { *s.add(i) }; if c == 0 { end = true; } *d.add(i) = c; i += 1; } } d }
fn c_strncmp(a: *mut u8, b: *mut u8, n: i32) -> i32 { unsafe { let mut i = 0usize; while i < n.max(0) as usize { let (x, y) = (*a.add(i), *b.add(i)); if x != y || x == 0 { return x as i32 - y as i32; } i += 1; } } 0 }
fn c_strchr(s: *mut u8, ch: i32) -> *mut u8 { unsafe { let mut i = 0usize; loop { let c = *s.add(i); if c == ch as u8 { return s.add(i); } if c == 0 { return std::ptr::null_mut(); } i += 1; } } }
fn c_strrchr(s: *mut u8, ch: i32) -> *mut u8 { unsafe { let mut i = 0usize; let mut r = std::ptr::null_mut(); loop { let c = *s.add(i); if c == ch as u8 { r = s.add(i); } if c == 0 { return r; } i += 1; } } }
fn c_memset(d: *mut u8, v: i32, n: i32) -> *mut u8 { unsafe { for i in 0..n.max(0) as usize { *d.add(i) = v as u8; } } d }
fn c_atof(p: *mut u8) -> f64 { let s = c_str(p).trim_start(); let mut end = 0; let b = s.as_bytes(); let mut seen_e = false; let mut seen_dot = false; while end < b.len() { let ch = b[end]; if ch.is_ascii_digit() || ((ch == b'-' || ch == b'+') && (end == 0 || b[end - 1] == b'e' || b[end - 1] == b'E')) { end += 1; } else if ch == b'.' && !seen_dot && !seen_e { seen_dot = true; end += 1; } else if (ch == b'e' || ch == b'E') && !seen_e && end > 0 { seen_e = true; end += 1; } else { break; } } let mut t = &s[..end]; while !t.is_empty() && t.parse::<f64>().is_err() { t = &t[..t.len() - 1]; } t.parse().unwrap_or(0.0) }
fn c_atol(p: *mut u8) -> i64 { let s = c_str(p).trim_start(); let mut n: i64 = 0; let mut neg = false; for (k, c) in s.chars().enumerate() { if k == 0 && (c == '-' || c == '+') { neg = c == '-'; continue; } match c.to_digit(10) { Some(d) => n = n * 10 + d as i64, None => break } } if neg { -n } else { n } }
fn c_altz(v: u32, k: char, w: usize) -> String { let s = c_alt(v, k); if v == 0 || s.len() >= w { return s; } let pl = if k == 'o' { 1 } else { 2 }; format!("{}{}{}", &s[..pl], "0".repeat(w - s.len()), &s[pl..]) }
fn c_alt(v: u32, k: char) -> String { if v == 0 { return "0".to_string(); } match k { 'x' => format!("0x{:x}", v), 'X' => format!("0X{:X}", v), _ => format!("0{:o}", v) } }
thread_local! { static C_SCAN_Q: std::cell::RefCell<std::collections::VecDeque<String>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) }; }
fn c_scan_tok() -> String { loop { if let Some(t) = C_SCAN_Q.with(|q| q.borrow_mut().pop_front()) { return t; } let mut l = String::new(); if std::io::stdin().read_line(&mut l).unwrap_or(0) == 0 { return String::new(); } C_SCAN_Q.with(|q| q.borrow_mut().extend(l.split_whitespace().map(String::from))); } }
fn c_scan_i32() -> i32 { c_scan_tok().parse().unwrap_or(0) }
fn c_scan_i64() -> i64 { c_scan_tok().parse().unwrap_or(0) }
fn c_scan_f64() -> f64 { c_scan_tok().parse().unwrap_or(0.0) }
fn c_scan_f32() -> f32 { c_scan_tok().parse().unwrap_or(0.0) }
fn c_str(p: *mut u8) -> &'static str { unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, c_strlen(p) as usize)) } }
extern "C" { fn malloc(n: usize) -> *mut std::ffi::c_void; fn realloc(p: *mut std::ffi::c_void, n: usize) -> *mut std::ffi::c_void; fn calloc(n: usize, m: usize) -> *mut std::ffi::c_void; fn free(p: *mut std::ffi::c_void); }
fn c_malloc(n: i32) -> *mut u8 { unsafe { malloc(n as usize) as *mut u8 } }
fn c_calloc(n: i32, m: i32) -> *mut u8 { unsafe { calloc(n as usize, m as usize) as *mut u8 } }
fn c_realloc(p: *mut u8, n: i32) -> *mut u8 { unsafe { realloc(p as *mut std::ffi::c_void, n.max(0) as usize) as *mut u8 } }
// Keep the C contracts distinct: memcpy requires non-overlapping ranges,
// while memmove explicitly supports overlap. The surrounding translated C
// pointers still require source-level validation before this unsafe boundary.
fn c_memcpy(d: *mut u8, s: *mut u8, n: i32) -> *mut u8 { if n > 0 { unsafe { std::ptr::copy_nonoverlapping(s, d, n as usize); } } d }
fn c_memmove(d: *mut u8, s: *mut u8, n: i32) -> *mut u8 { if n > 0 { unsafe { std::ptr::copy(s, d, n as usize); } } d }
fn c_memcmp(a: *mut u8, b: *mut u8, n: i32) -> i32 { unsafe { for i in 0..n.max(0) as usize { let (x, y) = (*a.add(i), *b.add(i)); if x != y { return x as i32 - y as i32; } } } 0 }
fn c_strstr(h: *mut u8, n: *mut u8) -> *mut u8 { let (hs, ns) = (c_str(h), c_str(n)); match hs.find(ns) { Some(i) => h.wrapping_add(i), None => std::ptr::null_mut() } }
fn c_free(p: *mut u8) { unsafe { free(p as *mut std::ffi::c_void) } }
struct CFile { r: Option<std::io::BufReader<std::fs::File>>, w: Option<std::fs::File> }
fn c_fopen(path: *mut u8, mode: *mut u8) -> *mut CFile {
    let (p, m) = (c_str(path), c_str(mode));
    let f = if m.starts_with('r') { std::fs::File::open(p).map(|f| CFile { r: Some(std::io::BufReader::new(f)), w: None }) }
        else if m.starts_with('a') { std::fs::OpenOptions::new().append(true).create(true).open(p).map(|f| CFile { r: None, w: Some(f) }) }
        else { std::fs::File::create(p).map(|f| CFile { r: None, w: Some(f) }) };
    match f { Ok(c) => Box::into_raw(Box::new(c)), Err(_) => std::ptr::null_mut() }
}
fn c_fclose(f: *mut CFile) -> i32 { if !f.is_null() { unsafe { drop(Box::from_raw(f)); } } 0 }
fn c_fputs(f: *mut CFile, s: &str) -> i32 { use std::io::Write; match unsafe { (*f).w.as_mut() } { Some(w) => { let _ = w.write_all(s.as_bytes()); 0 } None => -1 } }
fn c_sprintf(d: *mut u8, s: &str) { unsafe { for (i, b) in s.bytes().enumerate() { *d.add(i) = b; } *d.add(s.len()) = 0; } }
fn c_snprintf(d: *mut u8, n: usize, s: &str) { if n == 0 { return; } let len = s.len().min(n - 1); unsafe { for (i, b) in s.bytes().take(len).enumerate() { *d.add(i) = b; } *d.add(len) = 0; } }
fn c_fputs_p(s: *mut u8, f: *mut CFile) -> i32 { c_fputs(f, c_str(s)) }
fn c_fgets(buf: *mut u8, n: i32, f: *mut CFile) -> *mut u8 {
    use std::io::BufRead;
    let r = match unsafe { (*f).r.as_mut() } { Some(r) => r, None => return std::ptr::null_mut() };
    let (mut k, max) = (0usize, (n - 1).max(0) as usize);
    while k < max {
        let b = match r.fill_buf() { Ok(b) if !b.is_empty() => b[0], _ => break };
        r.consume(1);
        unsafe { *buf.add(k) = b; }
        k += 1;
        if b == b'\n' { break; }
    }
    if k == 0 { return std::ptr::null_mut(); }
    unsafe { *buf.add(k) = 0; }
    buf
}
"#;

/// C の文字列リテラル(引用符なし)の中身のバイト数(エスケープは1バイト)
/// バイト文字列リテラル(`b"..."`)は ASCII だけなので、ASCII 以外は UTF-8 のバイトを `\xNN` にする
fn bytes_lit(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c.is_ascii() {
            o.push(c);
        } else {
            let mut b = [0u8; 4];
            for x in c.encode_utf8(&mut b).bytes() {
                o.push_str(&format!("\\x{x:02x}"));
            }
        }
    }
    o
}

fn unescape_len(s: &str) -> usize {
    let mut n = 0;
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            it.next();
            n += 1;
        } else {
            n += c.len_utf8();
        }
    }
    n
}

fn is_raw_struct(t: &T) -> bool {
    matches!(t, T::St(n) if RAWSTRUCTS.with(|r| r.borrow().contains(n)))
}
fn var(n: &str) -> Option<T> {
    let r = VARS.with(|v| v.borrow().get(n).cloned());
    if r.is_some() && GLOB_ACTIVE.with(|g| g.borrow().contains(n)) {
        mark(); // `static mut` の読み書きは unsafe
    }
    r
}
fn set_var(n: &str, t: T) {
    GLOB_ACTIVE.with(|g| g.borrow_mut().remove(n)); // 局所変数が同じ名前の大域変数を隠す
    VARS.with(|v| v.borrow_mut().insert(n.to_string(), t));
}
fn reset_globals_for_function() {
    let m = GLOB_MASTER.with(|g| g.borrow().clone());
    GLOB_ACTIVE.with(|g| *g.borrow_mut() = m);
}

fn is_lit_int(e: &str) -> bool {
    crate::util::rxc(r"^-?\d+$").unwrap().is_match(e)
}
fn is_lit_float(e: &str) -> bool {
    crate::util::rxc(r"^-?\d+\.\d+$").unwrap().is_match(e)
}

/// 型を合わせる(C の暗黙の変換に相当)
fn coerce(e: &str, from: &T, to: &T) -> Option<String> {
    if from == to {
        return Some(e.to_string());
    }
    match (from, to) {
        (T::Null, T::Raw(_)) => return Some("std::ptr::null_mut()".into()),
        (T::Arr(a, _) | T::Slice(a), T::Raw(b)) if a == b => {
            return Some(format!("{e}.as_mut_ptr()"))
        }
        (T::Ptr(a), T::Raw(b)) if a == b => return Some(format!("({e} as *mut {})", rs(b))),
        (T::Ptr(a), T::Raw(b)) if matches!((&**a, &**b), (T::Ptr(x), T::Raw(y)) if x == y) => {
            return Some(format!("({e} as *mut {} as *mut {})", rs(a), rs(b)))
        }
        (T::Raw(_), T::Raw(b)) => return Some(format!("({e} as *mut {})", rs(b))),
        (T::Raw(a), T::Ptr(b)) if a == b => {
            mark();
            return Some(format!("&mut *{e}"));
        }
        _ => {}
    }
    let e = if *from == T::Bool {
        format!("(({e}) as i32)")
    } else {
        e.to_string()
    };
    let from = if *from == T::Bool { &T::I32 } else { from };
    if from == to {
        return Some(e);
    }
    Some(match (from, to) {
        (T::I32 | T::I64, T::F32 | T::F64) if is_lit_int(&e) => format!("{e}.0"),
        (T::F64, T::F32) if is_lit_float(&e) => e,
        (T::I32, T::I64) if is_lit_int(&e) => e,
        (T::I32 | T::I64, T::Char) if is_lit_int(&e) => e,
        (a, b) if is_num(a) && is_num(b) && *b != T::Bool => format!("(({e}) as {})", rs(b)),
        _ => return None,
    })
}

fn to_bool(e: &str, t: &T) -> Option<String> {
    Some(match t {
        T::Bool => e.to_string(),
        T::F32 | T::F64 => format!("({e} != 0.0)"),
        T::I32 | T::I64 | T::Char => format!("({e} != 0)"),
        T::Raw(_) => format!("!({e}).is_null()"),
        _ => return None,
    })
}

fn toks(s: &str) -> Option<Vec<String>> {
    let c: Vec<char> = s.chars().collect();
    let mut v = vec![];
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || (ch == '.' && i + 1 < c.len() && c[i + 1].is_ascii_digit()) {
            let st = i;
            while i < c.len()
                && (c[i].is_ascii_alphanumeric()
                    || c[i] == '.'
                    || ((c[i] == '+' || c[i] == '-') && (c[i - 1] == 'e' || c[i - 1] == 'E')))
            {
                i += 1;
            }
            let mut n: String = c[st..i].iter().collect();
            if n.starts_with("0x") || n.starts_with("0X") {
                // 16進数: i32 に収まるものだけ(それより大きいものは符号なしの意味が変わるので未対応のまま)
                let digits = n[2..].trim_end_matches(|x: char| "uUlL".contains(x));
                match i64::from_str_radix(digits, 16) {
                    Ok(val) if val <= i32::MAX as i64 => {
                        v.push(format!("0x{digits}"));
                        continue;
                    }
                    _ => return None,
                }
            }
            let fl = n.contains('.')
                || n.contains('e')
                || n.contains('E')
                || n.ends_with('f')
                || n.ends_with('F');
            let long_suffix = !fl && n.ends_with(['l', 'L', 'U', 'u']) && n.contains(['l', 'L']);
            n = n
                .trim_end_matches(|x: char| "fFlLuU".contains(x))
                .to_string();
            let too_big = !fl
                && n.parse::<i64>()
                    .map(|x| x > i32::MAX as i64)
                    .unwrap_or(false);
            if (long_suffix || too_big) && !fl {
                v.push(format!("{n}i64")); // long の定数
                continue;
            }
            if fl {
                if n.starts_with('.') {
                    n.insert(0, '0');
                }
                if n.ends_with('.') {
                    n.push('0');
                }
                if !n.contains('.') && !n.contains('e') && !n.contains('E') {
                    n.push_str(".0");
                }
                v.push(format!("#{n}")); // 小数の目印
            } else {
                v.push(n);
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            let st = i;
            i += 1;
            while i < c.len() && c[i] != ch {
                if c[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            if i >= c.len() {
                return None;
            }
            i += 1;
            v.push(c[st..i].iter().collect());
            continue;
        }
        if ch.is_alphabetic() || ch == '_' {
            let st = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            v.push(c[st..i].iter().collect());
            continue;
        }
        if i + 1 < c.len() {
            let two: String = c[i..i + 2].iter().collect();
            if [
                "->", "&&", "||", "<=", ">=", "==", "!=", "++", "--", "<<", ">>",
            ]
            .contains(&two.as_str())
            {
                v.push(two);
                i += 2;
                continue;
            }
        }
        if "+-*/%<>!&|^~()[].,?:".contains(ch) {
            v.push(ch.to_string());
            i += 1;
            continue;
        }
        return None;
    }
    Some(v)
}

struct Px {
    t: Vec<String>,
    i: usize,
}

fn prec(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

/// 二項演算。整数と小数が混ざれば小数へ、i32 と i64 が混ざれば i64 へそろえる。
fn bin(op: &str, l: (String, T), r: (String, T)) -> Option<(String, T)> {
    if op == "&&" || op == "||" {
        return Some((
            format!("{} {op} {}", to_bool(&l.0, &l.1)?, to_bool(&r.0, &r.1)?),
            T::Bool,
        ));
    }
    let isp = |t: &T| matches!(t, T::Raw(_) | T::Null);
    if isp(&l.1) || isp(&r.1) {
        return match (op, &l.1, &r.1) {
            ("+" | "-", T::Raw(_), x) if is_int(x) => Some((
                format!(
                    "{}.wrapping_offset({}(({}) as isize))",
                    l.0,
                    if op == "-" { "-" } else { "" },
                    r.0
                ),
                l.1.clone(),
            )),
            ("+", x, T::Raw(_)) if is_int(x) => Some((
                format!("{}.wrapping_offset((({}) as isize))", r.0, l.0),
                r.1.clone(),
            )),
            ("-", T::Raw(_), T::Raw(_)) => {
                mark();
                Some((format!("({}.offset_from({}) as i32)", l.0, r.0), T::I32))
            }
            ("==" | "!=", _, T::Null) => Some((
                format!("{}({}).is_null()", if op == "!=" { "!" } else { "" }, l.0),
                T::Bool,
            )),
            ("==" | "!=", T::Null, _) => Some((
                format!("{}({}).is_null()", if op == "!=" { "!" } else { "" }, r.0),
                T::Bool,
            )),
            ("==" | "!=" | "<" | ">" | "<=" | ">=", T::Raw(_), T::Raw(_)) => {
                Some((format!("{} {op} {}", l.0, r.0), T::Bool))
            }
            _ => None,
        };
    }
    if !is_num(&l.1) || !is_num(&r.1) {
        return None;
    }
    if matches!(op, "&" | "|" | "^" | "<<" | ">>") {
        let (li, ri) = (
            matches!(l.1, T::I32 | T::I64 | T::Char),
            matches!(r.1, T::I32 | T::I64 | T::Char),
        );
        if !li || !ri {
            return None;
        }
        let target = if op == "<<" || op == ">>" {
            if l.1 == T::I64 {
                T::I64
            } else {
                T::I32
            }
        } else if l.1 == T::I64 || r.1 == T::I64 {
            T::I64
        } else {
            T::I32
        };
        let a = coerce(&l.0, &l.1, &target)?;
        let b = if op == "<<" || op == ">>" {
            format!("(({}) as u32)", r.0)
        } else {
            coerce(&r.0, &r.1, &target)?
        };
        return Some((format!("({a} {op} {b})"), target));
    }
    let cmp = matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=");
    if l.1 == T::Char && r.1 == T::Char && cmp {
        return Some((format!("{} {op} {}", l.0, r.0), T::Bool));
    }
    let target = if is_float(&l.1) || is_float(&r.1) {
        if l.1 == T::F64 || r.1 == T::F64 || !(is_float(&l.1) && is_float(&r.1)) {
            T::F64
        } else {
            T::F32
        }
    } else if l.1 == T::I64 || r.1 == T::I64 {
        T::I64
    } else {
        T::I32
    };
    let (a, b) = (coerce(&l.0, &l.1, &target)?, coerce(&r.0, &r.1, &target)?);
    Some((format!("{a} {op} {b}"), if cmp { T::Bool } else { target }))
}

impl Px {
    fn peek(&self) -> Option<&str> {
        self.t.get(self.i).map(|s| s.as_str())
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == Some(s) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expr(&mut self, minp: u8) -> Option<(String, T)> {
        let mut l = self.unary()?;
        while let Some(op) = self.peek().map(|s| s.to_string()) {
            let Some(p) = prec(&op) else { break };
            if p < minp {
                break;
            }
            self.i += 1;
            let r = self.expr(p + 1)?;
            l = bin(&op, l, r)?;
        }
        // 三項演算子 `c ? a : b`(数値どうし、または同じ型どうし)
        if minp == 0 && self.peek() == Some("?") {
            self.i += 1;
            let a = self.expr(0)?;
            if !self.eat(":") {
                return None;
            }
            let b = self.expr(0)?;
            let c = to_bool(&l.0, &l.1)?;
            let t = if a.1 == b.1 {
                a.1.clone()
            } else if is_num(&a.1) && is_num(&b.1) {
                if is_float(&a.1) || is_float(&b.1) {
                    T::F64
                } else if a.1 == T::I64 || b.1 == T::I64 {
                    T::I64
                } else {
                    T::I32
                }
            } else {
                return None;
            };
            let (x, y) = (coerce(&a.0, &a.1, &t)?, coerce(&b.0, &b.1, &t)?);
            return Some((format!("(if {c} {{ {x} }} else {{ {y} }})"), t));
        }
        Some(l)
    }
    fn unary(&mut self) -> Option<(String, T)> {
        if self.eat("-") {
            let (e, t) = self.unary()?;
            return Some((format!("-{e}"), t));
        }
        if self.eat("+") {
            return self.unary();
        }
        if self.eat("!") {
            let (e, t) = self.unary()?;
            return Some((format!("!{}", to_bool(&e, &t)?), T::Bool));
        }
        if self.eat("~") {
            let (e, t) = self.unary()?;
            return if matches!(t, T::I32 | T::I64) {
                Some((format!("(!({e}))"), t))
            } else {
                None
            };
        }
        if self.eat("*") {
            let (e, t) = self.unary()?;
            return match t {
                T::Ptr(inner) => Some((format!("*{e}"), *inner)),
                T::Raw(inner) => {
                    mark();
                    Some((format!("(*{e})"), *inner))
                }
                _ => None,
            };
        }
        if self.eat("&") {
            let (e, t) = self.unary()?;
            return Some((format!("&mut {e}"), T::Ptr(Box::new(t))));
        }
        // キャスト (double)x
        if self.peek() == Some("(") {
            let save = self.i;
            self.i += 1;
            let mut words = vec![];
            while let Some(w) = self.peek() {
                if w == ")" {
                    break;
                }
                words.push(w.to_string());
                self.i += 1;
            }
            if self.eat(")") {
                let nstar = words.iter().rev().take_while(|w| *w == "*").count();
                let ct = if nstar > 0 {
                    base_ty(&words[..words.len() - nstar].join(" "))
                        .map(|b| (0..nstar).fold(b, |a, _| T::Raw(Box::new(a))))
                } else {
                    base_ty(&words.join(" ")).filter(is_num)
                };
                if let Some(ct) = ct {
                    let (e, t) = self.unary()?;
                    return Some((coerce(&e, &t, &ct)?, ct));
                }
            }
            self.i = save;
        }
        self.postfix()
    }
    fn postfix(&mut self) -> Option<(String, T)> {
        let (mut e, mut t) = self.primary()?;
        loop {
            if self.eat("[") {
                let (ix, it) = self.expr(0)?;
                if !self.eat("]") || !matches!(it, T::I32 | T::I64) {
                    return None;
                }
                if let T::Raw(el) = t {
                    mark();
                    e = format!("(*{e}.wrapping_offset(({ix}) as isize))");
                    t = *el;
                    continue;
                }
                t = match t {
                    T::Arr(el, _) | T::Slice(el) => *el,
                    _ => return None,
                };
                e = if is_lit_int(&ix) {
                    format!("{e}[{ix}]")
                } else {
                    format!("{e}[({ix}) as usize]")
                };
            } else if self.peek() == Some(".") || self.peek() == Some("->") {
                let arrow = self.peek() == Some("->");
                self.i += 1;
                let f = self.t.get(self.i)?.clone();
                self.i += 1;
                let sname = match (&t, arrow) {
                    (T::St(s), false) => s.clone(),
                    (T::Ptr(b), true) => match &**b {
                        T::St(s) => s.clone(),
                        _ => return None,
                    },
                    (T::Raw(b), true) => match &**b {
                        T::St(s) => {
                            mark();
                            e = format!("(*{e})");
                            s.clone()
                        }
                        _ => return None,
                    },
                    _ => return None,
                };
                t = STRUCTS.with(|m| {
                    m.borrow()
                        .get(&sname)
                        .and_then(|fs| fs.iter().find(|(n, _)| *n == f).map(|x| x.1.clone()))
                })?;
                e = format!("{e}.{f}");
            } else if self.peek() == Some("(") && matches!(t, T::Fn(..)) {
                // 構造体の欄・配列の要素になった関数ポインターの呼び出し: s.f(a, b)・tab[i](a)
                let T::Fn(ps, r) = t.clone() else { return None };
                self.i += 1;
                let mut args = vec![];
                if !self.eat(")") {
                    loop {
                        let a = self.expr(0)?;
                        let pt = ps.get(args.len())?;
                        args.push(coerce(&a.0, &a.1, pt)?);
                        if self.eat(")") {
                            break;
                        }
                        if !self.eat(",") {
                            return None;
                        }
                    }
                }
                if args.len() != ps.len() {
                    return None;
                }
                e = format!("({e})({})", args.join(", "));
                t = r.map(|b| *b).unwrap_or(T::I32);
            } else {
                return Some((e, t));
            }
        }
    }
    fn primary(&mut self) -> Option<(String, T)> {
        let tk = self.t.get(self.i)?.clone();
        self.i += 1;
        if tk == "(" {
            let (e, t) = self.expr(0)?;
            return self.eat(")").then(|| (format!("({e})"), t));
        }
        if let Some(f) = tk.strip_prefix('#') {
            return Some((f.to_string(), T::F64));
        }
        if tk.chars().next()?.is_ascii_digit() {
            let ty = if tk.ends_with("i64") { T::I64 } else { T::I32 };
            return Some((tk, ty));
        }
        if let Some(body) = tk.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
            return Some((
                format!("(b\"{}\\0\".as_ptr() as *mut u8)", bytes_lit(body)),
                T::Raw(Box::new(T::Char)),
            ));
        }
        if tk.starts_with('\'') {
            return Some((format!("b{tk}"), T::Char));
        }
        if tk == "NULL" {
            return Some(("std::ptr::null_mut()".into(), T::Null));
        }
        if tk == "sizeof" {
            if !self.eat("(") {
                return None;
            }
            let save = self.i;
            let mut words = vec![];
            while let Some(w) = self.peek() {
                if w == ")" {
                    break;
                }
                words.push(w.to_string());
                self.i += 1;
            }
            let nstar = words.iter().rev().take_while(|w| *w == "*").count();
            let bt = if nstar > 0 {
                base_ty(&words[..words.len() - nstar].join(" "))
                    .map(|b| (0..nstar).fold(b, |a, _| T::Raw(Box::new(a))))
            } else {
                base_ty(&words.join(" "))
            };
            if let Some(bt) = bt {
                if self.eat(")") {
                    return Some((
                        format!("(std::mem::size_of::<{}>() as i32)", rs(&bt)),
                        T::I32,
                    ));
                }
            }
            self.i = save;
            let (e, _) = self.expr(0)?;
            return self
                .eat(")")
                .then(|| (format!("(std::mem::size_of_val(&{e}) as i32)"), T::I32));
        }
        let math1 = [
            "sqrt", "fabs", "floor", "ceil", "sin", "cos", "tan", "exp", "log", "log10", "round",
        ];
        if (math1.contains(&tk.as_str()) || tk == "pow" || tk == "abs")
            && self.peek() == Some("(")
            && !FUNCS.with(|m| m.borrow().contains_key(&tk))
        {
            self.i += 1;
            let a = self.expr(0)?;
            if tk == "pow" {
                if !self.eat(",") {
                    return None;
                }
                let b = self.expr(0)?;
                if !self.eat(")") {
                    return None;
                }
                return Some((
                    format!(
                        "f64::powf({}, {})",
                        coerce(&a.0, &a.1, &T::F64)?,
                        coerce(&b.0, &b.1, &T::F64)?
                    ),
                    T::F64,
                ));
            }
            if !self.eat(")") {
                return None;
            }
            if tk == "abs" {
                return Some((
                    format!("i32::abs({})", coerce(&a.0, &a.1, &T::I32)?),
                    T::I32,
                ));
            }
            let m = if tk == "fabs" { "abs" } else { tk.as_str() };
            return Some((
                format!("f64::{m}({})", coerce(&a.0, &a.1, &T::F64)?),
                T::F64,
            ));
        }
        if !(tk.chars().next()?.is_alphabetic() || tk.starts_with('_')) {
            return None;
        }
        if self.eat("(") {
            let (ps, ret) = match FUNCS.with(|m| m.borrow().get(&tk).cloned()) {
                Some(x) => x,
                None => match var(&tk)? {
                    T::Fn(ps, r) => (ps, r.map(|b| *b)),
                    _ => return None,
                },
            };
            let mut args = vec![];
            if !self.eat(")") {
                loop {
                    let a = self.expr(0)?;
                    let pt = ps.get(args.len())?;
                    args.push(match (pt, &a.1) {
                        (T::Slice(_), T::Arr(..)) => format!("&mut {}", a.0),
                        (T::Slice(_), T::Slice(_)) => a.0.clone(),
                        (T::Ptr(_), T::Ptr(_)) => a.0.clone(),
                        (T::St(x), T::St(y)) if x == y => a.0.clone(),
                        _ => coerce(&a.0, &a.1, pt)?,
                    });
                    if self.eat(")") {
                        break;
                    }
                    if !self.eat(",") {
                        return None;
                    }
                }
            }
            if args.len() != ps.len() {
                return None;
            }
            let fname = ALIAS
                .with(|m| m.borrow().get(&tk).cloned())
                .unwrap_or(tk.clone());
            // `f(&mut a, a[0])` は Rust の借用の規則で通らないので、ほかの引数を先に一時変数へ移す
            if args.iter().any(|a| a.starts_with("&mut ")) && args.len() > 1 {
                let mut pre = String::new();
                let mut fin = vec![];
                for (k, a) in args.iter().enumerate() {
                    if a.starts_with("&mut ") || is_lit_int(a) || is_lit_float(a) {
                        fin.push(a.clone());
                    } else {
                        pre.push_str(&format!("let _a{k} = {a}; "));
                        fin.push(format!("_a{k}"));
                    }
                }
                if !pre.is_empty() {
                    return Some((
                        format!("{{ {pre}{fname}({}) }}", fin.join(", ")),
                        ret.unwrap_or(T::I32),
                    ));
                }
            }
            return Some((
                format!("{fname}({})", args.join(", ")),
                ret.unwrap_or(T::I32),
            ));
        }
        if var(&tk).is_none() {
            if let Some((ps, r)) = FUNCS.with(|m| m.borrow().get(&tk).cloned()) {
                return Some((tk.clone(), T::Fn(ps, r.map(Box::new))));
            }
        }
        let t = var(&tk)?;
        // 大域変数は `G_名前`(Rust は let で static を隠せないので、名前を分ける)
        let nm = if GLOB_ACTIVE.with(|g| g.borrow().contains(&tk)) {
            format!("G_{tk}")
        } else {
            tk.clone()
        };
        Some((nm, t))
    }
}

/// 式を Rust へ。(文字列, 型)
fn ex(s: &str) -> Option<(String, T)> {
    let mut p = Px {
        t: toks(s.trim())?,
        i: 0,
    };
    let r = p.expr(0)?;
    (p.i == p.t.len()).then_some(r)
}

fn ex_to(s: &str, to: &T) -> Option<String> {
    let (e, t) = ex(s)?;
    coerce(&e, &t, to)
}

fn cond(s: &str) -> Option<String> {
    let (e, t) = ex(s)?;
    to_bool(&e, &t)
}

/// printf の書式を Rust の `{}` へ(%d %f %s %c %u、幅・左寄せ・精度)。
fn fmt(args: &str) -> Option<String> {
    let parts = split_args(args);
    let f = parts.first()?.trim();
    if !(f.starts_with('"') && f.ends_with('"') && f.len() >= 2) {
        return None;
    }
    let spec =
        crate::util::rxc(r"%([-#]*)(\d*)(\.\d+)?(?:ll|l|hh|h|z|j|t)?([dfscuixXo])|%%").unwrap();
    let body = &f[1..f.len() - 1];
    let esc = |x: &str| x.replace('{', "{{").replace('}', "}}");
    let (mut out, mut last, mut k, mut vals) = (String::new(), 0, 0, vec![]);
    for c in spec.captures_iter(body) {
        let m = c.get(0).unwrap();
        out.push_str(&esc(&body[last..m.start()]));
        last = m.end();
        if m.as_str() == "%%" {
            out.push('%');
            continue;
        }
        let a = parts.get(k + 1)?;
        k += 1;
        let (e, t) = ex(a.trim())?;
        let letter = &c[4];
        vals.push(match letter {
            "s" => match &t {
                T::Arr(el, _) | T::Slice(el) if **el == T::Char => {
                    format!("c_str({e}.as_mut_ptr())")
                }
                T::Raw(el) if **el == T::Char => format!("c_str({e})"),
                _ => return None,
            },
            "c" => format!("(({e}) as u8 as char)"),
            "x" | "X" | "o"
                if c[1].contains('#')
                    && c[2].starts_with('0')
                    && c[2].len() > 1
                    && !c[1].contains('-') =>
            {
                format!("c_altz(({e}) as u32, '{letter}', {})", &c[2][1..])
            }
            "x" | "X" | "o" if c[1].contains('#') => format!("c_alt(({e}) as u32, '{letter}')"),
            _ if t == T::Bool => format!("(({e}) as i32)"),
            _ => e,
        });
        let alt = c[1].contains('#') && matches!(letter, "x" | "X" | "o");
        let (minus, w, pr) = (
            c[1].contains('-'),
            &c[2],
            c.get(3).map(|x| x.as_str()).unwrap_or(""),
        );
        let align = if minus {
            "<"
        } else if !w.is_empty() && (letter == "s" || letter == "c" || alt) {
            ">"
        } else {
            ""
        };
        let ty = if alt {
            ""
        } else {
            match letter {
                "x" => "x",
                "X" => "X",
                "o" => "o",
                _ => "",
            }
        };
        let zalt = alt && w.starts_with('0') && w.len() > 1 && !minus;
        let sp = if zalt {
            String::new()
        } else {
            format!("{align}{w}{pr}{ty}")
        };
        out.push_str(&if sp.is_empty() {
            "{}".to_string()
        } else {
            format!("{{:{sp}}}")
        });
    }
    out.push_str(&esc(&body[last..]));
    if k != parts.len() - 1 {
        return None;
    }
    Some(if vals.is_empty() {
        format!("\"{out}\"")
    } else {
        format!("\"{out}\", {}", vals.join(", "))
    })
}

/// カンマで分ける(括弧・波括弧・引用符の中は分けない)
fn split_args(s: &str) -> Vec<String> {
    let (mut v, mut d, mut q, mut sq, mut cur) = (vec![], 0i32, false, false, String::new());
    let mut prev = ' ';
    for c in s.chars() {
        if c == '"' && prev != '\\' && !sq {
            q = !q;
        }
        if c == '\'' && prev != '\\' && !q {
            sq = !sq;
        }
        if !q && !sq {
            if c == '(' || c == '{' || c == '[' {
                d += 1;
            }
            if c == ')' || c == '}' || c == ']' {
                d -= 1;
            }
            if c == ',' && d == 0 {
                v.push(std::mem::take(&mut cur));
                prev = c;
                continue;
            }
        }
        cur.push(c);
        prev = c;
    }
    if !cur.trim().is_empty() {
        v.push(cur);
    }
    v
}

/// 初期化子(`{...}` の入れ子、構造体、ふつうの式)を型に合わせて Rust へ
fn init(text: &str, t: &T) -> Option<String> {
    let s = text.trim();
    match t {
        T::Arr(el, n) if **el == T::Char && s.starts_with('"') => {
            let body = s.strip_prefix('"')?.strip_suffix('"')?;
            let len = unescape_len(body);
            if len > *n {
                return None;
            }
            Some(format!(
                "{{ let mut b = [0u8; {n}]; b[..{len}].copy_from_slice(b\"{}\"); b }}",
                bytes_lit(body)
            ))
        }
        T::Arr(el, n) if s.starts_with('{') => {
            let inner = s.strip_prefix('{')?.strip_suffix('}')?;
            let items: Vec<String> = split_args(inner)
                .iter()
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            if items.len() > *n {
                return None;
            }
            if items.is_empty() {
                return Some(zero(t));
            }
            let mut v: Vec<String> = items.iter().map(|x| init(x, el)).collect::<Option<_>>()?;
            while v.len() < *n {
                v.push(zero(el));
            }
            Some(format!("[{}]", v.join(", ")))
        }
        T::St(sn) if s.starts_with('{') => {
            let inner = s.strip_prefix('{')?.strip_suffix('}')?;
            let items: Vec<String> = split_args(inner)
                .iter()
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            let fs = STRUCTS.with(|m| m.borrow().get(sn).cloned())?;
            if items.len() > fs.len() {
                return None;
            }
            let parts: Vec<String> = fs
                .iter()
                .enumerate()
                .map(|(k, (fname, ft))| {
                    Some(format!(
                        "{fname}: {}",
                        match items.get(k) {
                            Some(x) => init(x, ft)?,
                            None => zero(ft),
                        }
                    ))
                })
                .collect::<Option<_>>()?;
            Some(format!("{sn} {{ {} }}", parts.join(", ")))
        }
        _ => {
            let (e, et) = ex(s)?;
            if et == *t {
                Some(e)
            } else {
                coerce(&e, &et, t)
            }
        }
    }
}

/// `[2][3]`・`[N]`(#define)を寸法の並びへ(空は None)
fn dims(s: &str) -> Option<Vec<Option<usize>>> {
    crate::util::rxc(r"\[\s*(\w*)\s*\]")
        .unwrap()
        .captures_iter(s)
        .map(|c| {
            let w = &c[1];
            if w.is_empty() {
                Some(None)
            } else if let Ok(n) = w.parse() {
                Some(Some(n))
            } else {
                DEFINES
                    .with(|d| d.borrow().get(w).and_then(|v| v.trim().parse().ok()))
                    .map(Some)
            }
        })
        .collect()
}

fn wrap(base: T, ds: &[Option<usize>]) -> Option<T> {
    let mut t = base;
    for d in ds.iter().rev() {
        t = T::Arr(Box::new(t), (*d)?);
    }
    Some(t)
}

const TYPES: &str = r"struct\s+\w+|long\s+long|unsigned\s+int|unsigned\s+char|int|long|double|float|short|unsigned|char|FILE";

/// 関数の引数 1 つ: (名前, 型)
fn fnptr(p: &str) -> Option<(String, T)> {
    let re = crate::util::rxc(&format!(
        r"^({TYPES}|void)\s*\(\s*\*\s*(\w+)\s*\)\s*\(([^)]*)\)$"
    ))
    .unwrap();
    let c = re.captures(p.trim())?;
    let ret = if &c[1] == "void" {
        None
    } else {
        Some(Box::new(base_ty(&c[1])?))
    };
    let ps = c[3].trim();
    let mut v = vec![];
    if !(ps.is_empty() || ps == "void") {
        for a in split_args(ps) {
            let a = a.trim();
            // 名前の無い型だけ(`int`)も、名前つき(`int x`)も受ける
            v.push(match base_ty(a) {
                Some(t) => t,
                None => param(a)?.1,
            });
        }
    }
    Some((c[2].to_string(), T::Fn(v, ret)))
}

fn param(p: &str) -> Option<(String, T)> {
    if let Some(r) = fnptr(p) {
        return Some(r);
    }
    let re = crate::util::rxc(&format!(
        r"^({TYPES})(?:\s+|\s*(\*)\s*)(\w+)((?:\s*\[\s*\w*\s*\])*)$"
    ))
    .unwrap();
    let re2 = crate::util::rxc(&format!(r"^({TYPES})\s*\*\s*\*\s*(\w+)$")).unwrap();
    if let Some(c) = re2.captures(p.trim()) {
        let b = base_ty(&c[1])?;
        if matches!(b, T::I32 | T::I64 | T::F64 | T::F32 | T::Char | T::St(_)) {
            return Some((c[2].to_string(), T::Raw(Box::new(T::Raw(Box::new(b))))));
        }
        return None;
    }
    let c = re.captures(p.trim())?;
    let b = base_ty(&c[1])?;
    let ds = dims(&c[4])?;
    let t = if c.get(2).is_some() {
        if !ds.is_empty() {
            return None;
        }
        if matches!(b, T::Char | T::File) || is_raw_struct(&b) {
            T::Raw(Box::new(b))
        } else {
            T::Ptr(Box::new(b))
        }
    } else if ds.is_empty() {
        b
    } else {
        T::Slice(Box::new(wrap(b, &ds[1..])?))
    };
    Some((c[3].to_string(), t))
}

/// `a = b;` を (左辺, 演算子, 右辺) へ。`==` などは代入ではない。
fn split_assign(l: &str) -> Option<(String, String, String)> {
    let b = l.strip_suffix(';')?.as_bytes();
    let mut d = 0i32;
    for k in 0..b.len() {
        match b[k] {
            b'(' | b'[' => d += 1,
            b')' | b']' => d -= 1,
            b'=' if d == 0 => {
                if k + 1 < b.len() && b[k + 1] == b'=' {
                    return None;
                }
                let pc = if k > 0 { b[k - 1] } else { b' ' };
                let shift = k >= 2 && matches!(pc, b'<' | b'>') && b[k - 2] == pc;
                if !shift && matches!(pc, b'=' | b'!' | b'<' | b'>') {
                    return None;
                }
                let (lhs_end, op) = if shift {
                    (k - 2, format!("{}{}", pc as char, pc as char))
                } else if matches!(pc, b'+' | b'-' | b'*' | b'/' | b'%' | b'&' | b'|' | b'^') {
                    (k - 1, (pc as char).to_string())
                } else {
                    (k, String::new())
                };
                let s = std::str::from_utf8(b).ok()?;
                return Some((
                    s[..lhs_end].trim().to_string(),
                    op,
                    s[k + 1..].trim().to_string(),
                ));
            }
            _ => {}
        }
    }
    None
}

fn assign(l: &str) -> Option<String> {
    let (lhs, op, rhs) = split_assign(l)?;
    let (ls, lt) = ex(&lhs)?;
    let (rs_, rt) = ex(&rhs)?;
    if op.is_empty() {
        return Some(format!(
            "{ls} = {};",
            init(&rhs, &lt).or_else(|| coerce(&rs_, &rt, &lt))?
        ));
    }
    if lt == rt {
        return Some(format!("{ls} {op}= {rs_};"));
    }
    // 型が違う複合代入は C と同じく「計算してから左辺の型へ戻す」
    let (e, t) = bin(&op, (ls.clone(), lt.clone()), (rs_, rt))?;
    Some(format!("{ls} = {};", coerce(&e, &t, &lt)?))
}

/// 宣言 1 つ(`int x = 1;`・`int *p = &v;`・`char s[] = "ab";`・`struct P ps[3];` など)
fn decl_one(l: &str) -> Option<String> {
    let re = crate::util::rxc(&format!(
        r"^({TYPES})(?:\s+|\s*(\*)\s*)(\w+)((?:\s*\[\s*\w*\s*\])*)\s*(?:=\s*(.+))?;$"
    ))
    .unwrap();
    // `T **p = ...;` はポインターのポインター(生ポインターの生ポインター)
    let re2 =
        crate::util::rxc(&format!(r"^({TYPES})\s*\*\s*\*\s*(\w+)\s*(?:=\s*(.+))?;$")).unwrap();
    if let Some(c) = re2.captures(l) {
        let b = base_ty(&c[1])?;
        let t = T::Raw(Box::new(T::Raw(Box::new(b))));
        take_unsafe();
        let v = match c.get(3) {
            Some(x) => {
                let (e, et) = ex(x.as_str())?;
                coerce(&e, &et, &t)?
            }
            None => zero(&t),
        };
        let v = us(v);
        set_var(&c[2], t.clone());
        return Some(format!("let mut {}: {} = {v};", &c[2], rs(&t)));
    }
    let c = re.captures(l)?;
    let mut b = base_ty(&c[1])?;
    let mut ds = dims(&c[4])?;
    let ix = c.get(5).map(|m| m.as_str().trim().to_string());
    if c.get(2).is_some() {
        // `T *a[N]` は生ポインターの配列
        b = T::Raw(Box::new(b));
    } else if b == T::File {
        return None;
    }
    if ds.first() == Some(&None) {
        let it = ix.as_ref()?;
        ds[0] = Some(
            match it.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
                Some(q) => unescape_len(q) + 1,
                None => split_args(it.strip_prefix('{')?.strip_suffix('}')?)
                    .iter()
                    .filter(|x| !x.trim().is_empty())
                    .count(),
            },
        );
    }
    let t = wrap(b, &ds)?;
    take_unsafe();
    let v = match &ix {
        Some(x) => init(x, &t)?,
        None => zero(&t),
    };
    let v = us(v);
    set_var(&c[3], t.clone());
    Some(format!("let mut {}: {} = {v};", &c[3], rs(&t)))
}

/// `//` から後ろを捨てる(文字列の中の `//` は残す)
fn strip_comment(l: &str) -> &str {
    let b = l.as_bytes();
    let mut q: u8 = 0;
    let mut k = 0;
    while k < b.len() {
        let c = b[k];
        if q != 0 {
            if c == b'\\' {
                k += 1;
            } else if c == q {
                q = 0;
            }
        } else if c == b'"' || c == b'\'' {
            q = c;
        } else if c == b'/' && k + 1 < b.len() && b[k + 1] == b'/' {
            return &l[..k];
        }
        k += 1;
    }
    l
}

/// `/* ... */` を取り除く(文字列の中は残す。改行は保って行番号を変えない)。
/// 丸括弧が閉じていない行は、閉じるまで次の行をつないで1行にする(複数行にまたがる printf や関数呼び出し)。
fn join_multiline(src: &str) -> String {
    fn open_parens(t: &str) -> i32 {
        let (mut q, mut esc, mut d) = (None::<char>, false, 0i32);
        for ch in t.chars() {
            if let Some(qc) = q {
                if esc {
                    esc = false
                } else if ch == '\\' {
                    esc = true
                } else if ch == qc {
                    q = None
                }
                continue;
            }
            match ch {
                '"' | '\'' => q = Some(ch),
                '(' => d += 1,
                ')' => d -= 1,
                _ => {}
            }
        }
        d
    }
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    let mut d = 0i32;
    for line in src.lines() {
        let t = line.trim();
        if d == 0 && (t.starts_with('#') || t.is_empty()) {
            out.push(line.to_string());
            continue;
        }
        if d == 0 {
            cur = line.to_string();
        } else {
            cur.push(' ');
            cur.push_str(t);
        }
        d += open_parens(t);
        if d <= 0 {
            d = 0;
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.join("\n")
}

/// 関数の中の `static int n = 0;` を、ファイル全体の変数 `関数名_n` に移す(Rust の関数内 static は値が変えられないため)。
fn hoist_static_locals(src: &str) -> String {
    let st = crate::util::rxc(&format!(
        r"^static\s+((?:{TYPES}))\s+(\w+)\s*(=\s*[^;]+)?;$"
    ))
    .unwrap();
    let head = crate::util::rxc(&format!(r"^(?:{TYPES}|void)(?:\s+|\s*\*\s*)(\w+)\s*\(")).unwrap();
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<String> = vec![];
    let mut k = 0;
    while k < lines.len() {
        let t = lines[k].trim();
        if let Some(h) = head.captures(t) {
            if t.ends_with('{') || (k + 1 < lines.len() && lines[k + 1].trim() == "{") {
                let fname = h[1].to_string();
                // 本体の範囲
                let mut d = 0i32;
                let mut e = k;
                let mut seen = false;
                while e < lines.len() {
                    let n =
                        lines[e].matches('{').count() as i32 - lines[e].matches('}').count() as i32;
                    d += n;
                    if lines[e].contains('{') {
                        seen = true;
                    }
                    if seen && d <= 0 {
                        break;
                    }
                    e += 1;
                }
                let e = e.min(lines.len() - 1);
                let mut hoisted: Vec<String> = vec![];
                let mut names: Vec<(String, String)> = vec![];
                let mut body: Vec<String> = vec![];
                for l in &lines[k..=e] {
                    if let Some(c) = st.captures(l.trim()) {
                        let nn = format!("{fname}_{}", &c[2]);
                        hoisted.push(format!(
                            "{} {nn}{};",
                            &c[1],
                            c.get(3)
                                .map(|m| format!(" {}", m.as_str()))
                                .unwrap_or_default()
                        ));
                        names.push((c[2].to_string(), nn));
                    } else {
                        body.push(l.to_string());
                    }
                }
                for (o, n) in &names {
                    let re = crate::util::rxc(&format!(r"\b{}\b", regex::escape(o))).unwrap();
                    for b in body.iter_mut() {
                        *b = re.replace_all(b, n.as_str()).into_owned();
                    }
                }
                out.extend(hoisted);
                out.extend(body);
                k = e + 1;
                continue;
            }
        }
        out.push(lines[k].to_string());
        k += 1;
    }
    out.join("\n")
}

/// qsort の比較関数 `int cmp(const void *a, const void *b)` の `void *` を、本体の `*(const T *)a` から分かる型へ直す。
fn rewrite_void_cmp(src: &str) -> String {
    let head = crate::util::rxc(r"^(int)\s+(\w+)\s*\(\s*(?:const\s+)?void\s*\*\s*(\w+)\s*,\s*(?:const\s+)?void\s*\*\s*(\w+)\s*\)\s*\{?\s*$").unwrap();
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    for (k, l) in lines.iter().enumerate() {
        let Some(c) = head.captures(l.trim()) else {
            continue;
        };
        let (a, b) = (c[3].to_string(), c[4].to_string());
        let cast = crate::util::rxc(&format!(
            r"\*?\s*\(\s*(?:const\s+)?(struct\s+\w+|\w+)\s*\*\s*\)\s*{}\b",
            regex::escape(&a)
        ))
        .unwrap();
        let mut end = k;
        let mut d = 0i32;
        while end < lines.len() {
            d += lines[end].matches('{').count() as i32 - lines[end].matches('}').count() as i32;
            if d <= 0 && lines[end].contains('}') {
                break;
            }
            end += 1;
        }
        let end = end.min(lines.len() - 1);
        let body = lines[k..=end].join("\n");
        let Some(m) = cast.captures(&body) else {
            continue;
        };
        let ty = m[1].split_whitespace().collect::<Vec<_>>().join(" ");
        out[k] = l
            .replacen(&format!("void *{a}"), &format!("{ty} *{a}"), 1)
            .replacen("const ", "", 1);
        out[k] = out[k]
            .replace(&format!("void *{b}"), &format!("{ty} *{b}"))
            .replace("const ", "");
        for j in k + 1..=end {
            let mut t = out[j].clone();
            for v in [&a, &b] {
                let tyre = regex::escape(&ty).replace(' ', r"\s+");
                let re = crate::util::rxc(&format!(
                    r"\*\s*\(\s*(?:const\s+)?{tyre}\s*\*\s*\)\s*{}\b",
                    regex::escape(v)
                ))
                .unwrap();
                t = re.replace_all(&t, format!("*{v}").as_str()).into_owned();
                let re = crate::util::rxc(&format!(
                    r"\(\s*(?:const\s+)?{tyre}\s*\*\s*\)\s*{}\b",
                    regex::escape(v)
                ))
                .unwrap();
                t = re.replace_all(&t, v.as_str()).into_owned();
            }
            out[j] = t;
        }
    }
    out.join("\n")
}

/// `int *v = malloc(3 * sizeof(*v));`(宣言中の変数に対する `sizeof *v`)を `sizeof(int)` に直す。
/// 宣言の途中では `v` の型がまだ分からないため、宣言の型名をここで当てはめる。
fn rewrite_sizeof_deref(src: &str) -> String {
    let decl =
        crate::util::rxc(r"^(\s*(?:(?:unsigned|long|struct|const)\s+)*\w+)\s*\*\s*(\w+)\s*=(.*)$")
            .unwrap();
    src.lines()
        .map(|l| match decl.captures(l) {
            Some(c) => {
                let (ty, name) = (c[1].trim().to_string(), c[2].to_string());
                let re = crate::util::rxc(&format!(
                    r"sizeof\s*(?:\(\s*\*\s*{n}\s*\)|\*\s*{n}\b)",
                    n = regex::escape(&name)
                ))
                .unwrap();
                if re.is_match(&c[3]) {
                    let rest = re
                        .replace_all(
                            &c[3],
                            format!(
                                "sizeof({})",
                                ty.trim_start_matches(|ch: char| ch.is_whitespace())
                            )
                            .as_str(),
                        )
                        .into_owned();
                    format!("{} *{} ={}", &c[1], name, rest)
                } else {
                    l.to_string()
                }
            }
            None => l.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 構造体の欄 `int x, y` / `char *a, *b` を、1欄ずつ(`int x`・`int y`)に分ける。1つだけならそのまま。
fn split_fields(f: &str) -> Vec<String> {
    let f = f.trim();
    if f.contains('(') || !f.contains(',') {
        return vec![f.to_string()];
    }
    let re =
        crate::util::rxc(r"^((?:unsigned\s+|long\s+|struct\s+|const\s+)*\w+)\s+(.+)$").unwrap();
    match re.captures(f) {
        Some(c) => c[2]
            .split(',')
            .map(|d| format!("{} {}", &c[1], d.trim()))
            .collect(),
        None => vec![f.to_string()],
    }
}

/// 1 行の `struct P { char name[16]; int age; };` を、欄ごとの行に開く。
fn expand_oneline_struct(src: &str) -> String {
    let re = crate::util::rxc(r"^(\s*struct\s+\w+)\s*\{(.*)\}\s*;\s*$").unwrap();
    let mut out: Vec<String> = vec![];
    for l in src.lines() {
        if let Some(c) = re.captures(l) {
            out.push(format!("{} {{", &c[1]));
            for f in c[2].split(';').map(|x| x.trim()).filter(|x| !x.is_empty()) {
                for g in split_fields(f) {
                    out.push(format!("    {g};"));
                }
            }
            out.push("};".to_string());
        } else {
            out.push(l.to_string());
        }
    }
    out.join("\n")
}

fn strip_block_comments(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let (mut o, mut i, mut q) = (String::new(), 0, false);
    while i < b.len() {
        let c = b[i];
        if q {
            o.push(c);
            if c == '\\' && i + 1 < b.len() {
                o.push(b[i + 1]);
                i += 1;
            } else if c == '"' {
                q = false;
            }
        } else if c == '"' {
            q = true;
            o.push(c);
        } else if c == '/' && i + 1 < b.len() && b[i + 1] == '*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                if b[i] == '\n' {
                    o.push('\n');
                }
                i += 1;
            }
            i += 1;
            o.push(' ');
        } else {
            o.push(c);
        }
        i += 1;
    }
    o
}

/// 引数つきマクロ `#define SQ(x) ((x)*(x))` を、呼び出し箇所へ文字列として展開する
/// (引数は括弧で包む。定義の行は空行にして行番号を保つ。マクロの中で別のマクロは呼べるが、自己再帰は展開しない)。
fn expand_fn_macros(src: &str) -> String {
    let def = crate::util::rxc(r"^\s*#define\s+(\w+)\(([^)]*)\)\s+(.+)$").unwrap();
    let mut macros: Vec<(String, Vec<String>, String)> = vec![];
    let mut lines: Vec<String> = vec![];
    for l in src.lines() {
        if let Some(c) = def.captures(l) {
            let ps = c[2]
                .split(',')
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect();
            macros.push((c[1].to_string(), ps, c[3].trim().to_string()));
            lines.push(String::new());
        } else {
            lines.push(l.to_string());
        }
    }
    if macros.is_empty() {
        return src.to_string();
    }
    let expand = |text: &str| -> String {
        let mut s = text.to_string();
        for _ in 0..6 {
            let mut changed = false;
            for (name, ps, body) in &macros {
                let mut out = String::new();
                let mut rest = s.as_str();
                while let Some(pos) = rest.find(name.as_str()) {
                    let before_ok = rest[..pos]
                        .chars()
                        .last()
                        .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                    let after = &rest[pos + name.len()..];
                    if before_ok && after.starts_with('(') {
                        // 対応する閉じ括弧を探す
                        let (mut d, mut end) = (0i32, None);
                        for (i, c) in after.char_indices() {
                            if c == '(' {
                                d += 1;
                            } else if c == ')' {
                                d -= 1;
                                if d == 0 {
                                    end = Some(i);
                                    break;
                                }
                            }
                        }
                        if let Some(e) = end {
                            let args = split_args(&after[1..e]);
                            if args.len() == ps.len() {
                                let mut b = body.clone();
                                for (p, a) in ps.iter().zip(&args) {
                                    let re =
                                        crate::util::rxc(&format!(r"\b{}\b", regex::escape(p)))
                                            .unwrap();
                                    let at = a.trim();
                                    // 型の引数(`char *`・`int`)は括弧で包まない(宣言になるため)
                                    let is_type = crate::util::rxc(&format!(
                                        r"^(?:const\s+)?(?:{TYPES})(?:\s*\*)*$"
                                    ))
                                    .unwrap()
                                    .is_match(at);
                                    let rep = if is_type {
                                        at.to_string()
                                    } else {
                                        format!("({at})")
                                    };
                                    b = re.replace_all(&b, regex::NoExpand(&rep)).to_string();
                                }
                                out.push_str(&rest[..pos]);
                                let blk = b.starts_with('{') && b.ends_with('}');
                                if blk {
                                    // 文のブロックのマクロ(`{ t tmp = a; ... }`)は、式の括弧で包まずそのまま置き、直後の `;` は捨てる
                                    // 行頭に単独で置かれたブロックは、そのまま `{` では扱えないので `if (1) { ... }` にする
                                    if out.trim().is_empty() && rest[..pos].trim().is_empty() {
                                        out.push_str("if (1) ");
                                    }
                                    out.push_str(&b);
                                    rest =
                                        after[e + 1..].strip_prefix(';').unwrap_or(&after[e + 1..]);
                                } else {
                                    out.push_str(&format!("({b})"));
                                    rest = &after[e + 1..];
                                }
                                changed = true;
                                continue;
                            }
                        }
                    }
                    out.push_str(&rest[..pos + name.len()]);
                    rest = after;
                }
                out.push_str(rest);
                s = out;
            }
            if !changed {
                break;
            }
        }
        s
    };
    let mut res = lines
        .iter()
        .map(|l| expand(l))
        .collect::<Vec<_>>()
        .join("\n");
    if src.ends_with('\n') {
        res.push('\n');
    }
    res
}

/// 1行に収まった `if (x) { a; b; }`・`do { i++; } while (c);`・`int f(int v) { return v; }` を、複数行に開く
/// (本体は1行ずつ変換するため)。初期化子の `= { ... }` や struct・enum には触らない。
fn split_one_liners(src: &str) -> String {
    fn open_close(l: &str) -> Option<(usize, usize)> {
        let (mut q, mut esc, mut d, mut first) = (None::<char>, false, 0i32, None);
        for (i, ch) in l.char_indices() {
            if let Some(qc) = q {
                if esc {
                    esc = false
                } else if ch == '\\' {
                    esc = true
                } else if ch == qc {
                    q = None
                }
                continue;
            }
            match ch {
                '"' | '\'' => q = Some(ch),
                '{' => {
                    if d == 0 {
                        first = Some(i);
                    }
                    d += 1;
                }
                '}' => {
                    d -= 1;
                    if d == 0 {
                        return first.map(|f| (f, i));
                    }
                }
                _ => {}
            }
        }
        None
    }
    fn stmts(inner: &str) -> Vec<String> {
        let (mut v, mut cur, mut d, mut q, mut esc) =
            (vec![], String::new(), 0i32, None::<char>, false);
        let chars: Vec<char> = inner.chars().collect();
        for (idx, &ch) in chars.iter().enumerate() {
            cur.push(ch);
            if let Some(qc) = q {
                if esc {
                    esc = false
                } else if ch == '\\' {
                    esc = true
                } else if ch == qc {
                    q = None
                }
                continue;
            }
            match ch {
                '"' | '\'' => q = Some(ch),
                '(' | '[' | '{' => d += 1,
                ')' | ']' | '}' => {
                    d -= 1;
                    // `while (..) { .. } return a;` のように、制御構文の `}` で文が終わる場合は、そこで区切る
                    // (後ろが else / while で続くとき、初期化子 `= {..}` のときは区切らない)
                    if ch == '}' && d == 0 {
                        let head = cur.trim_start();
                        let ctl = ["while", "for", "if", "switch", "else", "do"]
                            .iter()
                            .any(|k| {
                                head.starts_with(k)
                                    && !head[k.len()..]
                                        .starts_with(|c: char| c.is_alphanumeric() || c == '_')
                            });
                        let rest: String = chars[idx + 1..].iter().collect();
                        let rest = rest.trim_start();
                        let cont = rest.starts_with("else")
                            || rest.starts_with("while")
                            || rest.starts_with(';');
                        if ctl && !cont && !rest.is_empty() {
                            v.push(cur.trim().to_string());
                            cur.clear();
                        }
                    }
                }
                ';' if d == 0 => {
                    v.push(cur.trim().to_string());
                    cur.clear();
                }
                _ => {}
            }
        }
        if !cur.trim().is_empty() {
            v.push(cur.trim().to_string());
        }
        v
    }
    fn one(l: &str, out: &mut Vec<String>, depth: usize) {
        let t = l.trim();
        // `case X: 文; 文;` / `default: 文;` を、ラベルの行と文の行に分ける
        {
            let lab = crate::util::rxc(r"^(case\s+[^:]+?|default)\s*:\s*(\S.*)$").unwrap();
            if let Some(c) = lab.captures(t) {
                out.push(format!("{}:", c[1].trim()));
                for st in stmts(&c[2]) {
                    one(&st, out, depth + 1);
                }
                return;
            }
        }
        // `} else 文;`(波括弧なしの else)
        if let Some(r) = t.strip_prefix("} else ") {
            let r = r.trim();
            if !r.is_empty()
                && !r.starts_with('{')
                && !r.starts_with("if")
                && !r.starts_with("//")
                && depth < 6
            {
                out.push("} else {".to_string());
                one(r, out, depth + 1);
                out.push("}".to_string());
                return;
            }
        }
        // 波括弧なしの `for (...) 文;`・`if (...) 文;`・`while (...) 文;` は波括弧つきに直す
        for kw in ["for", "while", "if", "} else if"] {
            if let Some(r) = t.strip_prefix(kw) {
                let r = r.trim_start();
                if r.starts_with('(') {
                    let (mut d, mut end) = (0i32, None);
                    for (i, ch) in r.char_indices() {
                        match ch {
                            '(' => d += 1,
                            ')' => {
                                d -= 1;
                                if d == 0 {
                                    end = Some(i);
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some(e) = end {
                        let rest = r[e + 1..].trim();
                        // `if (c) 文; else 文;` を1行に書いたもの
                        if kw == "if"
                            && !rest.starts_with('{')
                            && rest.contains("else")
                            && depth < 6
                        {
                            let ss = stmts(rest);
                            if ss.len() == 2
                                && ss[0].ends_with(';')
                                && ss[1].starts_with("else ")
                                && !ss[1].starts_with("else {")
                                && !ss[0].contains('{')
                            {
                                out.push(format!("{kw} {} {{", &r[..=e]));
                                one(&ss[0], out, depth + 1);
                                out.push("} else {".to_string());
                                one(ss[1].trim_start_matches("else").trim(), out, depth + 1);
                                out.push("}".to_string());
                                return;
                            }
                        }
                        if !rest.is_empty()
                            && !rest.starts_with('{')
                            && rest != ";"
                            && !rest.contains(" else")
                            && !rest.starts_with("//")
                            && depth < 6
                        {
                            out.push(format!("{kw} {} {{", &r[..=e]));
                            one(rest, out, depth + 1);
                            out.push("}".to_string());
                            return;
                        }
                    }
                }
            }
        }
        // `return 0; }` のように、文のあとに単独の閉じ括弧が付いた行は、文と `}` に分ける
        if depth < 6
            && t.ends_with('}')
            && !t.starts_with('}')
            && !t.contains('{')
            && !t.contains("//")
            && !t.starts_with('#')
            && net(t) == -1
        {
            let body = t[..t.len() - 1].trim_end();
            if body.ends_with(';') {
                for st in stmts(body) {
                    one(&st, out, depth + 1);
                }
                out.push("}".to_string());
                return;
            }
        }
        if depth < 6 && !t.starts_with('#') && !t.contains("//") && !t.starts_with("typedef") {
            let (pre, t2) = if let Some(r) = t.strip_prefix('}') {
                ("} ", r.trim_start())
            } else {
                ("", t)
            };
            if let Some((a, b)) = open_close(t2) {
                let core = t2[..a].trim_end();
                if core.ends_with(')') || core.ends_with("else") || core == "do" {
                    out.push(format!("{pre}{core} {{"));
                    for st in stmts(&t2[a + 1..b]) {
                        one(&st, out, depth + 1);
                    }
                    let tail = t2[b + 1..].trim();
                    one(format!("}} {tail}").trim_end(), out, depth + 1);
                    return;
                }
            }
        }
        // 1行に文が複数ある(`a(); b();`)ときは1文ずつの行にする
        // (波括弧は、`= {1, 2}` のような初期化子の中だけにある場合は許す)
        let only_init_braces = {
            let cs: Vec<char> = t.chars().collect();
            cs.iter().enumerate().all(|(i, &c)| {
                c != '{'
                    || cs[..i]
                        .iter()
                        .rev()
                        .find(|x| !x.is_whitespace())
                        .is_some_and(|p| matches!(p, '=' | ',' | '{'))
            })
        };
        if depth < 6 && only_init_braces && !t.starts_with('#') && !t.starts_with('}') {
            let kws = [
                "for", "while", "if", "else", "do", "case", "switch", "default", "return",
            ];
            let first = t
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .next()
                .unwrap_or("");
            if !kws.contains(&first) {
                let ss = stmts(t);
                if ss.len() > 1 && ss.iter().all(|x| x.ends_with(';')) {
                    for st in ss {
                        out.push(st);
                    }
                    return;
                }
            }
        }
        out.push(t.to_string());
    }
    fn net(t: &str) -> i32 {
        let (mut q, mut esc, mut d) = (None::<char>, false, 0i32);
        for ch in t.chars() {
            if let Some(qc) = q {
                if esc {
                    esc = false
                } else if ch == '\\' {
                    esc = true
                } else if ch == qc {
                    q = None
                }
                continue;
            }
            match ch {
                '"' | '\'' => q = Some(ch),
                '{' => d += 1,
                '}' => d -= 1,
                _ => {}
            }
        }
        d
    }
    /// `for (...)`・`while (...)`・`if (...)`・`else if (...)`・`else` だけの行(本体が次の行から始まる)なら、その見出し
    fn header_only(t: &str) -> Option<String> {
        if t == "else" {
            return Some("else".to_string());
        }
        for kw in ["for", "while", "if", "else if"] {
            if let Some(r) = t.strip_prefix(kw) {
                let r = r.trim_start();
                if !r.starts_with('(') {
                    continue;
                }
                let mut d = 0i32;
                for (i, ch) in r.char_indices() {
                    match ch {
                        '(' => d += 1,
                        ')' => {
                            d -= 1;
                            if d == 0 {
                                return if i + 1 == r.len() {
                                    Some(format!("{kw} {r}"))
                                } else {
                                    None
                                };
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        None
    }
    /// k 行目から始まる「文 1 つ」の終わり(その次の行の番号)。波括弧の塊・見出しだけの行の本体・else の続きを含む
    fn unit_end(lines: &[String], k: usize) -> usize {
        if k >= lines.len() {
            return lines.len();
        }
        let t = lines[k].trim();
        let mut j;
        if header_only(t).is_some() {
            j = unit_end(lines, k + 1);
        } else {
            let n = net(t);
            j = k + 1;
            if n > 0 {
                let mut d = n;
                while j < lines.len() && d > 0 {
                    d += net(&lines[j]);
                    j += 1;
                }
            }
        }
        while j < lines.len() && lines[j].trim().starts_with("else") {
            j = unit_end(lines, j);
        }
        j
    }
    fn split_top(s: &str, sep: char) -> Vec<String> {
        let (mut v, mut cur, mut d, mut q, mut esc) =
            (vec![], String::new(), 0i32, None::<char>, false);
        for ch in s.chars() {
            if let Some(qc) = q {
                cur.push(ch);
                if esc {
                    esc = false
                } else if ch == '\\' {
                    esc = true
                } else if ch == qc {
                    q = None
                }
                continue;
            }
            match ch {
                '"' | '\'' => {
                    q = Some(ch);
                    cur.push(ch);
                }
                '(' | '[' | '{' => {
                    d += 1;
                    cur.push(ch);
                }
                ')' | ']' | '}' => {
                    d -= 1;
                    cur.push(ch);
                }
                c if c == sep && d == 0 => {
                    v.push(cur.trim().to_string());
                    cur.clear();
                }
                _ => cur.push(ch),
            }
        }
        v.push(cur.trim().to_string());
        v
    }
    /// 一般形の `for (初期化; 条件; 更新)` を、`初期化; while (条件) { 本体; 更新; }` に開く。
    /// 単純な形(`for (i = a; i < b; i++)`)は後の変換が Rust の for にするので、ここでは開かない。
    /// 本体に `continue;` があるときは更新を飛ばしてしまうので開かない(false を返す)。
    /// `lines[bs..be]` が本体の繰り返しより後で、`var` の値が読まれるか。
    /// 次に現れるのが、同じ深さの `for (var = ...` なら値は上書きされる。関数の中で宣言が無い(大域変数)ときは「読まれる」とする。
    fn used_after_loop(lines: &[String], bs: usize, be: usize, var: &str) -> bool {
        let strings = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).unwrap();
        let net = |l: &str| {
            let l = strings.replace_all(l, "");
            l.matches('{').count() as i32 - l.matches('}').count() as i32
        };
        let (mut depth, mut start) = (0, 0);
        for (i, l) in lines[..bs].iter().enumerate() {
            depth += net(l);
            if depth == 0 {
                start = i + 1;
            }
        }
        let declared = crate::util::rxc(&format!(r"\b(?:int|long)\b[^;()]*\b{var}\b")).unwrap();
        if !lines[start..bs].iter().any(|l| declared.is_match(l)) {
            return true;
        }
        // 波括弧つきの本体なら、閉じ括弧の行を飛ばす
        let braced =
            bs > 0 && net(&lines[bs - 1]) > 0 && lines.get(be).is_some_and(|l| l.trim() == "}");
        let after = if braced { be + 1 } else { be };
        if braced {
            depth -= 1;
        }
        let word = crate::util::rxc(&format!(r"\b{var}\b")).unwrap();
        let reset = crate::util::rxc(&format!(r"^\s*for\s*\(\s*{var}\s*=([^;=]+);")).unwrap();
        let level = depth;
        for l in &lines[after..] {
            if word.is_match(&strings.replace_all(l, "")) {
                return !(depth == level
                    && reset.captures(l).is_some_and(|c| !word.is_match(&c[1])));
            }
            depth += net(l);
            if depth <= 0 {
                break;
            }
        }
        false
    }
    fn for_general(
        inner: &str,
        lines: &[String],
        bs: usize,
        be: usize,
        out: &mut Vec<String>,
        brace: &mut i32,
    ) -> bool {
        let simple = crate::util::rxc(r"^\s*(int\s+|long\s+)?(\w+)\s*=\s*[^;]+;\s*\w+\s*(?:<=|<)\s*[^;]+;\s*\w+(?:\+\+|\s*\+=\s*1)\s*$").unwrap();
        // 単純な形でも、外で宣言した変数をループの後で使うときは `while` に開く(Rust の `for` では値が残らない)
        let keeps_value = simple
            .captures(inner)
            .map(|c| c.get(1).is_none() && used_after_loop(lines, bs, be, &c[2]));
        if keeps_value == Some(false) {
            return false;
        }
        let parts = split_top(inner, ';');
        let has_cont = lines[bs..be].iter().any(|l| l.contains("continue"));
        let nested = lines[bs..be].iter().any(|l| {
            let t = l.trim();
            ["for", "while", "do"].iter().any(|k| {
                t.strip_prefix(k)
                    .is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
            })
        });
        if parts.len() != 3 || (has_cont && nested) {
            if keeps_value == Some(true) {
                out.push("// TODO(c2rust): このループの変数は、終了後の値が C と違います / the loop variable differs from C after this loop".to_string());
            }
            return false;
        }
        if !parts[0].is_empty() {
            one(&format!("{};", parts[0]), out, 0);
        }
        let cond = if parts[1].is_empty() {
            "1"
        } else {
            parts[1].as_str()
        };
        one(&format!("while ({cond}) {{"), out, 0);
        if has_cont {
            // `continue;` は更新を飛ばすので、直前に更新を複製する
            let mut v: Vec<String> = vec![];
            for (idx, l) in lines[..be].iter().enumerate() {
                if idx >= bs && l.trim() == "continue;" {
                    for st in split_top(&parts[2], ',') {
                        if !st.is_empty() {
                            v.push(format!("{st};"));
                        }
                    }
                }
                v.push(l.clone());
            }
            // 本体の範囲(bs..)は、複製で行が増えた分だけ後ろへずれる
            let added = v.len() - lines[..be].len();
            proc_range(&v, bs, be + added, out, brace);
        } else {
            proc_range(lines, bs, be, out, brace);
        }
        for st in split_top(&parts[2], ',') {
            if !st.is_empty() {
                one(&format!("{st};"), out, 0);
            }
        }
        out.push("}".to_string());
        true
    }
    fn proc_range(lines: &[String], a: usize, b: usize, out: &mut Vec<String>, brace: &mut i32) {
        let mut k = a;
        while k < b {
            let raw = lines[k].as_str();
            let t0 = raw.trim();
            // 関数の外の `static`(ファイル内だけの変数・関数)は、1ファイルの変換では付けなくてよい
            let l2: String =
                if *brace == 0 && t0.starts_with("static ") && !t0.starts_with("static inline") {
                    t0["static ".len()..].to_string()
                } else {
                    raw.to_string()
                };
            let t = l2.trim();
            if let Some(h) = header_only(t) {
                let e = unit_end(lines, k + 1).min(b);
                if let Some(inner) = h
                    .strip_prefix("for")
                    .map(|r| r.trim())
                    .and_then(|r| r.strip_prefix('('))
                    .and_then(|r| r.strip_suffix(')'))
                {
                    if !(k + 1 < b && lines[k + 1].trim() == "{")
                        && for_general(inner, lines, k + 1, e, out, brace)
                    {
                        k = e;
                        continue;
                    }
                }
                let (hdr_end, next) = if k + 1 < b && lines[k + 1].trim() == "{" {
                    (k + 2, true)
                } else {
                    (k + 1, false)
                };
                if next {
                    // Allman 流儀: 見出しの次の行が `{` だけ
                    if h.starts_with("else") && out.last().map(|x| x == "}").unwrap_or(false) {
                        out.pop();
                        one(&format!("}} {h} {{"), out, 0);
                    } else {
                        one(&format!("{h} {{"), out, 0);
                    }
                    *brace += 1;
                    k = hdr_end;
                    continue;
                }
                if h.starts_with("else") && out.last().map(|x| x == "}").unwrap_or(false) {
                    out.pop();
                    one(&format!("}} {h} {{"), out, 0);
                } else {
                    one(&format!("{h} {{"), out, 0);
                }
                proc_range(lines, k + 1, e, out, brace);
                out.push("}".to_string());
                k = e;
                continue;
            }
            if t.starts_with("for") && t.ends_with('{') {
                if let Some(inner) = t
                    .strip_prefix("for")
                    .map(|r| r.trim())
                    .and_then(|r| r.strip_prefix('('))
                    .and_then(|r| r.strip_suffix('{'))
                    .map(|r| r.trim_end())
                    .and_then(|r| r.strip_suffix(')'))
                {
                    let e = unit_end(lines, k).min(b);
                    if e >= k + 2
                        && lines[e - 1].trim() == "}"
                        && net(t) == 1
                        && for_general(inner, lines, k + 1, e - 1, out, brace)
                    {
                        k = e;
                        continue;
                    }
                }
            }
            *brace += net(t);
            if k + 1 < b
                && lines[k + 1].trim() == "{"
                && !t.ends_with('{')
                && !t.is_empty()
                && !t.ends_with(';')
            {
                // Allman 流儀の関数・見出し: `int main(void)` の次の行が `{` だけ
                one(&format!("{t} {{"), out, 0);
                *brace += 1;
                k += 2;
                continue;
            }
            if t.starts_with("else") && out.last().map(|x| x == "}").unwrap_or(false) {
                out.pop();
                one(&format!("}} {t}"), out, 0);
            } else {
                one(t, out, 0);
            }
            k += 1;
        }
    }
    let lines: Vec<String> = src.lines().map(|s| s.to_string()).collect();
    let mut out: Vec<String> = vec![];
    let mut brace = 0i32;
    proc_range(&lines, 0, lines.len(), &mut out, &mut brace);
    out.join("\n")
}

/// `enum Color { RED, GREEN = 5, BLUE };`(と `typedef enum {...} Name;`)を、`#define` の定数に開き、
/// `enum Color` / `Name` の型名は `int` に置き換える。値は整数だけ(式のものは開かず、そのまま残す)。
fn expand_enums(src: &str) -> String {
    let re = crate::util::rxc(r"(?s)(typedef\s+)?enum\s*(\w*)\s*\{([^}]*)\}\s*(\w*)\s*;").unwrap();
    let mut out = src.to_string();
    let mut names: Vec<String> = vec![];
    let mut defs = vec![];
    for c in re.captures_iter(src) {
        let mut next: i64 = 0;
        let mut lines = vec![];
        let mut ok = true;
        for item in c[3].split(',') {
            let it = item.trim();
            if it.is_empty() {
                continue;
            }
            let (nm, val) = match it.split_once('=') {
                Some((n, v)) => match v.trim().parse::<i64>() {
                    Ok(x) => (n.trim().to_string(), x),
                    Err(_) => {
                        ok = false;
                        break;
                    }
                },
                None => (it.to_string(), next),
            };
            if !nm.chars().all(|ch| ch.is_alphanumeric() || ch == '_') {
                ok = false;
                break;
            }
            lines.push(format!("#define {nm} {val}"));
            next = val + 1;
        }
        if !ok || lines.is_empty() {
            continue;
        }
        defs.push((
            c.get(0).unwrap().as_str().to_string(),
            lines.join(
                "
",
            ),
        ));
        if !c[2].is_empty() {
            names.push(format!("enum {}", &c[2]));
        }
        if c.get(1).is_some() && !c[4].is_empty() {
            names.push(c[4].to_string());
        }
    }
    for (whole, repl) in defs {
        out = out.replacen(&whole, &repl, 1);
    }
    for n in names {
        let pat = if let Some(x) = n.strip_prefix("enum ") {
            format!(r"\benum\s+{}\b", regex::escape(x))
        } else {
            format!(r"\b{}\b", regex::escape(&n))
        };
        if let Ok(r) = crate::util::rxc(&pat) {
            out = r.replace_all(&out, "int").into_owned();
        }
    }
    out
}

/// `typedef struct [Tag] { ... } Name;` を `struct Name { ... };` に直し、型名 `Name`(と `struct Tag`)は `struct Name` と書く。
fn expand_typedef_structs(src: &str) -> String {
    let re = crate::util::rxc(r"(?s)typedef\s+struct\s*(\w*)\s*\{(.*?)\}\s*(\w+)\s*;").unwrap();
    let mut out = src.to_string();
    let mut defs: Vec<String> = vec![];
    let mut found: Vec<(String, String, String)> = vec![];
    for c in re.captures_iter(src) {
        found.push((c[1].to_string(), c[3].to_string(), c[2].to_string()));
    }
    for (k, c) in re.captures_iter(src).enumerate() {
        out = out.replacen(
            c.get(0).unwrap().as_str(),
            &format!("\u{1}STRUCT{k}\u{1}"),
            1,
        );
    }
    for (_, name, body) in &found {
        let mut d = format!("struct {name} {{\n");
        for f in body.split(';') {
            if !f.trim().is_empty() {
                for g in split_fields(f) {
                    d.push_str(&format!("{g};\n"));
                }
            }
        }
        d.push_str("};");
        defs.push(d);
    }
    for (k, d) in defs.iter().enumerate() {
        out = out.replace(&format!("\u{1}STRUCT{k}\u{1}"), d);
    }
    for (tag, name, _) in &found {
        if !tag.is_empty() && tag != name {
            if let Ok(r) = crate::util::rxc(&format!(r"\bstruct\s+{}\b", regex::escape(tag))) {
                out = r
                    .replace_all(&out, format!("struct {name}").as_str())
                    .into_owned();
            }
        }
        if let Ok(r) = crate::util::rxc(&format!(r"(struct\s+)?\b{}\b", regex::escape(name))) {
            out = r
                .replace_all(&out, format!("struct {name}").as_str())
                .into_owned();
        }
    }
    out
}

/// 関数の引数 `double *v` が本体で `v[i]` のように添字で使われているときは、配列の引数 `double v[]` に直す
/// (Rust の `&mut f64` では添字が使えない)。`const` は意味を持たないので外す。
fn rewrite_ptr_params(src: &str) -> String {
    let cst = crate::util::rxc(r"\bconst\s+").unwrap();
    let src = cst.replace_all(src, "").into_owned();
    let head = crate::util::rxc(&format!(
        r"^(?:{TYPES}|void)(?:\s+|\s*\*\s*)\w+\s*\(([^)]*)\)\s*\{{$"
    ))
    .unwrap();
    let lines: Vec<String> = src.lines().map(|s| s.to_string()).collect();
    let mut out = lines.clone();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if let Some(c) = head.captures(t) {
            // 本体の終わり
            let mut d = 0i32;
            let mut j = i;
            loop {
                d += lines[j].matches('{').count() as i32 - lines[j].matches('}').count() as i32;
                if d <= 0 || j + 1 >= lines.len() {
                    break;
                }
                j += 1;
            }
            let body = lines[i + 1..=j.min(lines.len() - 1)].join("\n");
            let params = c[1].to_string();
            let pre = crate::util::rxc(&format!(r"^({TYPES})\s*\*\s*(\w+)$")).unwrap();
            let newp: Vec<String> = params
                .split(',')
                .map(|p| {
                    let p = p.trim();
                    match pre.captures(p) {
                        Some(m)
                            if !m[1].contains("char")
                                && !m[1].starts_with("struct")
                                && crate::util::rxc(&format!(
                                    r"\b{}\s*\[",
                                    regex::escape(&m[2])
                                ))
                                .unwrap()
                                .is_match(&body) =>
                        {
                            format!("{} {}[]", &m[1], &m[2])
                        }
                        _ => p.to_string(),
                    }
                })
                .collect();
            let np = newp.join(", ");
            if np
                != params
                    .split(',')
                    .map(|p| p.trim())
                    .collect::<Vec<_>>()
                    .join(", ")
            {
                out[i] = lines[i].replacen(&params, &np, 1);
            }
        }
        i += 1;
    }
    out.join("\n")
}

/// 書式が文字列リテラルでない printf を、リテラルの形へ直す。
/// 1) `printf(c ? "a" : "b", x)` は if / else に分ける。
/// 2) 一度だけ宣言され代入もアドレス取得もされない `char *f = "..";` は、`printf(f, x)` に文字列を埋め込む。
fn literal_printf_formats(src: &str) -> String {
    let lit = r#""(?:[^"\\\n]|\\.)*""#;
    let tern = crate::util::rxc(&format!(r"(?m)^([ \t]*)printf\s*\(\s*([^?\n;,\x22]+?)\s*\?\s*({lit})\s*:\s*({lit})\s*((?:,[^\n]*)?)\)\s*;[ \t]*$")).unwrap();
    let mut out = tern
        .replace_all(src, |m: &regex::Captures| {
            let (i, c, a, b, rest) = (&m[1], &m[2], &m[3], &m[4], &m[5]);
            format!("{i}if ({c}) {{\n{i}    printf({a}{rest});\n{i}}} else {{\n{i}    printf({b}{rest});\n{i}}}")
        })
        .into_owned();
    // `fmt = c ? "a" : "b";` は if の代入に分ける
    let pick = crate::util::rxc(&format!(r"(?m)^([ \t]*)((?:(?:static\s+)?(?:const\s+)?char\s*\*\s*(?:const\s+)?)?)(\w+)\s*=\s*([^?\n;,=\x22][^?\n;,\x22]*?)\s*\?\s*({lit})\s*:\s*({lit})\s*;[ \t]*$")).unwrap();
    out = pick
        .replace_all(&out, |m: &regex::Captures| {
            let (i, d, n, c, a, b) = (&m[1], &m[2], &m[3], &m[4], &m[5], &m[6]);
            if d.is_empty() {
                format!(
                    "{i}if ({c}) {{\n{i}    {n} = {a};\n{i}}} else {{\n{i}    {n} = {b};\n{i}}}"
                )
            } else {
                format!("{i}{d}{n} = {b};\n{i}if ({c}) {{\n{i}    {n} = {a};\n{i}}}")
            }
        })
        .into_owned();
    // 文字列の表を書式にする `printf(tbl[i], ...)` は、添字ごとの分岐にする
    let table = crate::util::rxc(&format!(r"\bchar\s*\*\s*(?:const\s+)?(\w+)\s*\[\s*\w*\s*\]\s*=\s*\{{\s*({lit}(?:\s*,\s*{lit})*)\s*,?\s*\}}\s*;")).unwrap();
    let tables: Vec<(String, String)> = table
        .captures_iter(&out)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    let one = crate::util::rxc(lit).unwrap();
    for (name, items) in tables {
        let texts: Vec<&str> = one.find_iter(&items).map(|m| m.as_str()).collect();
        let written = crate::util::rxc(&format!(r"\b{name}\s*\[[^\]\n]*\]\s*=[^=]")).unwrap();
        if written.is_match(&table.replace_all(&out, "")) {
            continue;
        }
        let call = crate::util::rxc(&format!(
            r"\bprintf\s*\(\s*{name}\s*\[\s*((?:\w|\s|[-+*/%()])+?)\s*\]\s*((?:,[^;\n]*)?)\)\s*;"
        ))
        .unwrap();
        out = call
            .replace_all(&out, |m: &regex::Captures| {
                if m[1].contains("++")
                    || m[1].contains("--")
                    || crate::util::rxc(r"[A-Za-z_]\w*\s*\(")
                        .unwrap()
                        .is_match(&m[1])
                {
                    return m[0].to_string();
                }
                let arms: Vec<String> = texts
                    .iter()
                    .enumerate()
                    .map(|(k, t)| {
                        let head = if k + 1 == texts.len() {
                            String::new()
                        } else {
                            format!("if ({} == {k}) ", &m[1])
                        };
                        format!("{head}{{\nprintf({t}{});\n}}", &m[2])
                    })
                    .collect();
                if texts.len() == 1 {
                    format!("printf({}{});", texts[0], &m[2])
                } else {
                    arms.join(" else ")
                }
            })
            .into_owned();
    }
    let decl = crate::util::rxc(&format!(
        r"(?m)^[ \t]*(?:static\s+)?(?:const\s+)?char\s*\*\s*(?:const\s+)?(\w+)\s*=\s*({lit})\s*;"
    ))
    .unwrap();
    let found: Vec<(String, String)> = decl
        .captures_iter(&out)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect();
    for (name, text) in found {
        let declared =
            crate::util::rxc(&format!(r"\bchar\b[^;(){{}}\n]*\*\s*(?:const\s+)?{name}\b")).unwrap();
        let assigned = crate::util::rxc(&format!(r"(?:\b{name}\s*(?:\+\+|--|[-+]?=(?:[^=]|$))|(?:\+\+|--)\s*{name}\b|(?:^|[^&])&\s*{name}\b)")).unwrap();
        if declared.find_iter(&out).count() != 1 {
            continue;
        }
        if assigned.find_iter(&out).count() != 1 {
            out = tagged_printf_format(&out, &name, lit);
            continue;
        }
        let call =
            crate::util::rxc(&format!(r"(?m)^([ \t]*)printf\s*\(\s*{name}\s*([,)])")).unwrap();
        out = call
            .replace_all(&out, |m: &regex::Captures| {
                format!("{}printf({}{}", &m[1], text, &m[2])
            })
            .into_owned();
    }
    out
}

/// 文字列リテラルだけを代入し直す書式変数は、番号の int に置き換えて printf を分岐させる。
fn tagged_printf_format(src: &str, name: &str, lit: &str) -> String {
    let set = crate::util::rxc(&format!(
        r"(?:(?:\bstatic\s+)?(?:\bconst\s+)?\bchar\s*\*\s*(?:const\s+)?)?\b{name}\s*=\s*({lit})\s*;"
    ))
    .unwrap();
    let call =
        crate::util::rxc(&format!(r"\bprintf\s*\(\s*{name}\s*((?:,[^;\n]*)?)\)\s*;")).unwrap();
    let all = crate::util::rxc(&format!(r"\b{name}\b")).unwrap();
    if all.find_iter(src).count() != set.find_iter(src).count() + call.find_iter(src).count() {
        return src.to_string();
    }
    let mut texts: Vec<String> = Vec::new();
    let out = set
        .replace_all(src, |m: &regex::Captures| {
            let k = texts.iter().position(|t| t == &m[1]).unwrap_or_else(|| {
                texts.push(m[1].to_string());
                texts.len() - 1
            });
            let ty = if m[0].starts_with(name) { "" } else { "int " };
            format!("{ty}{name} = {k};")
        })
        .into_owned();
    call.replace_all(&out, |m: &regex::Captures| {
        let arms: Vec<String> = texts
            .iter()
            .enumerate()
            .map(|(k, t)| {
                let head = if k + 1 == texts.len() {
                    String::new()
                } else {
                    format!("if ({name} == {k}) ")
                };
                format!("{head}{{\nprintf({t}{});\n}}", &m[1])
            })
            .collect();
        // 裸のブロックは使わない(if の連なりは1つの文になる)
        if texts.len() == 1 {
            format!("printf({}{});", texts[0], &m[1])
        } else {
            arms.join(" else ")
        }
    })
    .into_owned()
}

/// `void f(char *b, size_t n, const char *fmt, ...)` のように vsnprintf / vsprintf へ渡すだけの関数は、呼び出し側の snprintf / sprintf へ展開する。
fn inline_vsnprintf_wrappers(src: &str) -> String {
    let def = crate::util::rxc(r"(?m)^void\s+(\w+)\s*\(\s*char\s*\*\s*(\w+)\s*,\s*(?:size_t\s+(\w+)\s*,\s*)?(?:const\s+)?char\s*\*\s*(\w+)\s*,\s*\.\.\.\s*\)\s*\{[ \t]*\r?\n((?:[^}\n][^\n]*\n|\n)*)\}[ \t]*(?:\r?\n|$)").unwrap();
    let mut out = src.to_string();
    for c in def.captures_iter(src) {
        let (name, buf, fmt) = (&c[1], &c[2], &c[4]);
        let size = c.get(3).map(|m| m.as_str());
        let want = match size {
            Some(n) => format!("vsnprintf({buf},{n},{fmt},"),
            None => format!("vsprintf({buf},{fmt},"),
        };
        let body: Vec<String> = c[5]
            .lines()
            .map(|l| l.replace(char::is_whitespace, ""))
            .filter(|t| {
                !(t.is_empty()
                    || t.starts_with("va_list")
                    || t.starts_with("va_start")
                    || t.starts_with("va_end"))
            })
            .collect();
        if body.len() != 1 || !body[0].starts_with(&want) {
            continue;
        }
        let rest = out.replacen(&c[0], "", 1);
        // 先頭の引数(バッファと、あれば大きさ)。sizeof(a) のような1段の括弧は許す
        let arg = r"((?:[^,;()\n]|\([^()\n]*\))+),\s*";
        let lead = if size.is_some() {
            format!("{arg}{arg}")
        } else {
            arg.to_string()
        };
        let call = crate::util::rxc(&format!(
            r#"(?m)^([ \t]*){name}\s*\(\s*{lead}("(?:[^"\\\n]|\\.)*"[^\n]*)\)\s*;"#
        ))
        .unwrap();
        let uses = crate::util::rxc(&format!(r"\b{name}\s*\(")).unwrap();
        if uses.find_iter(&rest).count() != call.find_iter(&rest).count() {
            continue;
        }
        out = call
            .replace_all(&rest, |m: &regex::Captures| match size {
                Some(_) => format!("{}snprintf({}, {}, {});", &m[1], &m[2], &m[3], &m[4]),
                None => format!("{}sprintf({}, {});", &m[1], &m[2], &m[3]),
            })
            .into_owned();
    }
    out
}

/// `void f(const char *fmt, ...)` が `va_start` / `vprintf(fmt, ap)` / `va_end` と、`fmt` を使わない `printf` 文だけの
/// ラッパーのとき、書式が文字列リテラルの呼び出し `f("..", a)` を `printf("..", a)` に展開して関数を消す。
/// 条件に合わない呼び出しが1つでもあれば何も変えない。
fn inline_vprintf_wrappers(src: &str) -> String {
    let def = crate::util::rxc(r"(?m)^void\s+(\w+)\s*\(\s*(?:const\s+)?char\s*\*\s*(\w+)\s*,\s*\.\.\.\s*\)\s*\{[ \t]*\r?\n((?:[^}\n][^\n]*\n|\n)*)\}[ \t]*(?:\r?\n|$)").unwrap();
    let mut out = src.to_string();
    'wrapper: for c in def.captures_iter(src) {
        let (name, fmt) = (&c[1], &c[2]);
        let forward = crate::util::rxc(&format!(
            r"^(?:vprintf\s*\(|vfprintf\s*\(\s*(stdout|stderr)\s*,)\s*{fmt}\s*,\s*\w+\s*\)\s*;$"
        ))
        .unwrap();
        let mut err = false;
        let (mut pre, mut post, mut seen) = (String::new(), String::new(), false);
        for l in c[3].lines() {
            let t = l.trim();
            if t.is_empty()
                || t.starts_with("va_list ")
                || t.starts_with("va_start")
                || t.starts_with("va_end")
            {
                continue;
            }
            if let Some(f) = forward.captures(t).filter(|_| !seen) {
                seen = true;
                err = f.get(1).is_some_and(|s| s.as_str() == "stderr");
            } else if (t.starts_with("printf(")
                || t.starts_with("fprintf(stdout,")
                || t.starts_with("fprintf(stderr,"))
                && t.ends_with(");")
            {
                let dst = if seen { &mut post } else { &mut pre };
                dst.push_str(t);
                dst.push('\n');
            } else {
                continue 'wrapper;
            }
        }
        if !seen {
            continue;
        }
        let rest = out.replacen(&c[0], "", 1);
        let call = crate::util::rxc(&format!(
            r#"(?m)^([ \t]*){name}\s*\(\s*("(?:[^"\\\n]|\\.)*"[^\n]*)\)\s*;"#
        ))
        .unwrap();
        let uses = crate::util::rxc(&format!(r"\b{name}\s*\(")).unwrap();
        // 先行宣言や式中の呼び出しが残る形は対象外
        if uses.find_iter(&rest).count() != call.find_iter(&rest).count() {
            continue;
        }
        out = call
            .replace_all(&rest, |m: &regex::Captures| {
                let head = if err { "fprintf(stderr, " } else { "printf(" };
                format!("{}{pre}{head}{});\n{post}", &m[1], &m[2])
            })
            .into_owned();
    }
    out
}

/// 可変長引数の関数 `T f(int n, ...)`(`va_list`/`va_start`/`va_arg`/`va_end`)を、
/// 末尾の引数を配列 `T *__va` にまとめる形へ書き換える。呼び出し側は、余分な引数を直前の行の配列 `__vaN` に集める。
/// 要素の型は関数内の最初の `va_arg(ap, T)` から決める(1つの関数で1種類の型だけ)。
fn rewrite_variadic(src: &str) -> String {
    let def = crate::util::rxc(
        r"^(\s*)((?:[A-Za-z_]\w*[\s\*]+)+)([A-Za-z_]\w*)\s*\(([^()]*?)\s*,\s*\.\.\.\s*\)\s*\{\s*$",
    )
    .unwrap();
    let vaarg = crate::util::rxc(r"va_arg\s*\(\s*\w+\s*,\s*([A-Za-z_][\w ]*?)\s*\)").unwrap();
    let lines: Vec<&str> = src.lines().collect();
    let mut fns: HashMap<String, (usize, String)> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        if let Some(c) = def.captures(l) {
            let mut ty = "int".to_string();
            for m in lines[i + 1..].iter() {
                if def.is_match(m) {
                    break;
                }
                if let Some(a) = vaarg.captures(m) {
                    ty = a[1].to_string();
                    break;
                }
            }
            let nfixed = split_args(&c[4]).len();
            fns.insert(c[3].to_string(), (nfixed, ty));
        }
    }
    if fns.is_empty() {
        return src.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    let mut cur: Option<String> = None;
    let mut copies: Vec<String> = Vec::new();
    let vaname = crate::util::rxc(r"va_arg\s*\(\s*(\w+)").unwrap();
    let vacopy = crate::util::rxc(r"va_copy\s*\(\s*(\w+)\s*,").unwrap();
    let (mut nva, mut ncall) = (0usize, 0usize);
    let mut depth: i32 = 0;
    for l in lines.iter() {
        let ind: String = l.chars().take_while(|c| c.is_whitespace()).collect();
        if let Some(c) = def.captures(l) {
            let name = c[3].to_string();
            let ty = fns[&name].1.clone();
            out.push(format!(
                "{}{}{}({}, {} *__va) {{",
                &c[1], &c[2], name, &c[4], ty
            ));
            out.push(format!("{}    int __vi = 0;", &c[1]));
            copies.clear();
            cur = Some(name);
            depth = 1;
            continue;
        }
        let t = l.trim();
        if cur.is_some() {
            depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            if depth <= 0 {
                cur = None;
            } else if t.starts_with("va_copy") {
                if let Some(c) = vacopy.captures(t) {
                    let n = c[1].to_string();
                    out.push(format!("{ind}int __vi_{n} = __vi;"));
                    copies.push(n);
                }
                continue;
            } else if t.starts_with("va_list ")
                || t.starts_with("va_start")
                || t.starts_with("va_end")
            {
                continue;
            } else if let Some(a) = vaarg.captures(l) {
                nva += 1;
                let v = format!("__vv{nva}");
                let ty = a[1].to_string();
                let idx = match vaname.captures(l) {
                    Some(c) if copies.contains(&c[1].to_string()) => format!("__vi_{}", &c[1]),
                    _ => "__vi".to_string(),
                };
                out.push(format!("{ind}{ty} {v} = __va[{idx}];"));
                out.push(format!("{ind}{idx}++;"));
                out.push(vaarg.replace_all(l, v.as_str()).to_string());
                continue;
            }
            out.push(l.to_string());
            continue;
        }
        // 呼び出し側
        let mut line = l.to_string();
        let mut hoists: Vec<String> = Vec::new();
        'again: loop {
            for (name, (nf, ty)) in fns.iter() {
                let re = crate::util::rxc(&format!(r"\b{}\s*\(", regex::escape(name))).unwrap();
                let mut from = 0;
                while let Some(m) = re.find_at(&line, from) {
                    let open = m.end() - 1;
                    let b = line.as_bytes();
                    let (mut d, mut j) = (0i32, open);
                    while j < b.len() {
                        match b[j] {
                            b'(' => d += 1,
                            b')' => {
                                d -= 1;
                                if d == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                        j += 1;
                    }
                    if j >= b.len() {
                        break;
                    }
                    let inner = line[open + 1..j].to_string();
                    let args = split_args(&inner);
                    if args.len() >= *nf && !inner.contains("__va") {
                        ncall += 1;
                        let extra: Vec<String> =
                            args[*nf..].iter().map(|x| x.trim().to_string()).collect();
                        let v = format!("__va{ncall}");
                        let init = if extra.is_empty() {
                            "0".to_string()
                        } else {
                            extra.join(", ")
                        };
                        hoists.push(format!("{ind}{ty} {v}[] = {{{init}}};"));
                        let mut fixed: Vec<String> =
                            args[..*nf].iter().map(|x| x.trim().to_string()).collect();
                        fixed.push(v);
                        line = format!("{}({}){}", &line[..open], fixed.join(", "), &line[j + 1..]);
                        continue 'again;
                    }
                    from = j + 1;
                }
            }
            break;
        }
        let tl = l.trim_start();
        if !hoists.is_empty() && (tl.starts_with("} else") || tl.starts_with("else")) {
            // else if の条件の中の呼び出し: 配列は連鎖の先頭の `if` の前に置く
            let mut at = None;
            for (k, o) in out.iter().enumerate().rev() {
                let oi: String = o.chars().take_while(|c| c.is_whitespace()).collect();
                if oi == ind && o.trim_start().starts_with("if") {
                    at = Some(k);
                    break;
                }
            }
            if let Some(k) = at {
                for (n, h) in hoists.drain(..).enumerate() {
                    out.insert(k + n, h);
                }
            }
        }
        out.extend(hoists);
        out.push(line);
    }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let src_owned = split_index_incr(&simplify_unsigned(&mask_unsigned32(&rewrite_ptr_params(
        &rewrite_variadic(&inline_vsnprintf_wrappers(&inline_vprintf_wrappers(
            &literal_printf_formats(&rewrite_void_cmp(&rewrite_sizeof_deref(
                &hoist_static_locals(&split_one_liners(&split_one_liners(&join_multiline(
                    &expand_oneline_struct(&expand_enums(&expand_typedef_structs(
                        &expand_fn_macros(&strip_block_comments(src)),
                    ))),
                )))),
            ))),
        ))),
    ))));
    // unsigned は i64 で持つので折り返しが起きない。黙って違う値にならないようレポートに出す
    if crate::util::rxc(r"\b(unsigned|uint(8|16|32|64)_t|size_t)\b")
        .unwrap()
        .is_match(src)
    {
        rep.push(format!("{name}: unsigned の折り返しは 32 ビット変数への代入だけ再現する(式の途中・unsigned long・配列などは未対応)。結果を確認してください / unsigned wraparound is reproduced only on assignment to 32-bit variables; check the results"));
    }
    let src: &str = &src_owned;
    let func = crate::util::rxc(&format!(
        r"^({TYPES}|void)(?:\s+|\s*(\*)\s*)(\w+)\s*\(((?:[^()]|\([^()]*\))*)\)\s*\{{?\s*$"
    ))
    .unwrap();
    let multi = crate::util::rxc(&format!(r"^({TYPES})\s+(.+);$")).unwrap();
    let define = crate::util::rxc(r"^#define\s+(\w+)\s+(.+)$").unwrap();
    let sdef = crate::util::rxc(r"^struct\s+(\w+)\s*\{$").unwrap();
    let forl = crate::util::rxc(r"^for\s*\(\s*(?:int|long)?\s*(\w+)\s*=\s*([^;]+);\s*(\w+)\s*(<=|<)\s*([^;]+);\s*(\w+)(\+\+|\s*\+=\s*1)\s*\)\s*\{$").unwrap();
    let ifl = crate::util::rxc(r"^(\}\s*else\s+)?if\s*\((.*)\)\s*\{$").unwrap();
    let whl = crate::util::rxc(r"^while\s*\((.*)\)\s*\{$").unwrap();
    let call = crate::util::rxc(r"^(printf|puts)\s*\((.*)\)\s*;$").unwrap();
    let fpr = crate::util::rxc(r"^fprintf\s*\((.*)\)\s*;$").unwrap();
    let fnptr_arr = crate::util::rxc(
        r"^(\w+)\s*\(\s*\*\s*(\w+)\s*\[\s*(\w+)\s*\]\s*\)\s*\(([^)]*)\)\s*=\s*\{(.*)\}\s*;$",
    )
    .unwrap();
    let fnptr_decl = crate::util::rxc(r"^(.+?\)\s*\([^)]*\))\s*=\s*(.+);$").unwrap();
    let qsort_re = crate::util::rxc(r"^qsort\s*\((.*)\)\s*;$").unwrap();
    let sprintf_re = crate::util::rxc(r"^(?:sn|s)printf\s*\((.*)\)\s*;$").unwrap();
    let scanf_re = crate::util::rxc(r"^scanf\s*\((.*)\)\s*;$").unwrap();
    let cout = crate::util::rxc(r"^(?:std::)?cout\s*<<\s*(.*);$").unwrap();
    let incp = crate::util::rxc(r"^(.+?)\s*(\+\+|--)\s*;$").unwrap();
    let incq = crate::util::rxc(r"^(\+\+|--)\s*(.+);$").unwrap();
    let callst = crate::util::rxc(r"^\w+\s*\(.*\)\s*;$").unwrap();
    VARS.with(|v| v.borrow_mut().clear());
    GLOB_MASTER.with(|g| g.borrow_mut().clear());
    RAWSTRUCTS.with(|g| g.borrow_mut().clear());
    GLOB_ACTIVE.with(|g| g.borrow_mut().clear());
    STRUCTS.with(|v| v.borrow_mut().clear());
    FUNCS.with(|v| v.borrow_mut().clear());
    ALIAS.with(|v| v.borrow_mut().clear());
    DEFINES.with(|v| v.borrow_mut().clear());
    take_unsafe();
    builtins();
    let ret_of = |c: &regex::Captures| -> Option<T> {
        if &c[1] == "void" || &c[3] == "main" {
            return None;
        }
        let b = base_ty(&c[1])?;
        Some(if c.get(2).is_some() {
            T::Raw(Box::new(b))
        } else {
            b
        })
    };
    // 先に #define・構造体・関数の形を集める(定義の順番によらず呼べるように)
    {
        let mut cur: Option<(String, Vec<(String, T)>)> = None;
        let field = crate::util::rxc(&format!(
            r"^({TYPES})(?:\s+|\s*(\*)\s*)(\w+)((?:\s*\[\s*\w+\s*\])*)\s*;$"
        ))
        .unwrap();
        for raw in src.lines() {
            let l = strip_comment(raw).trim();
            if let Some(c) = define.captures(l) {
                DEFINES.with(|d| {
                    d.borrow_mut()
                        .insert(c[1].to_string(), c[2].trim().to_string())
                });
                continue;
            }
            if let Some(c) = sdef.captures(l) {
                cur = Some((c[1].to_string(), vec![]));
                STRUCTS.with(|m| m.borrow_mut().insert(c[1].to_string(), vec![]));
                continue;
            }
            if let Some((n, fs)) = cur.as_mut() {
                if l.starts_with('}') {
                    let (n, fs) = (n.clone(), std::mem::take(fs));
                    STRUCTS.with(|m| m.borrow_mut().insert(n, fs));
                    cur = None;
                } else if let Some((fnm, ft)) =
                    fnptr(l.trim_end_matches(';')).filter(|_| l.ends_with(';'))
                {
                    fs.push((fnm, ft));
                } else if let Some(c) = field.captures(l) {
                    if c.get(2).is_some() {
                        // ポインター欄(`struct Node *next;`・`char *name;`)は生ポインター。構造体を指すものがある構造体は「連結型」
                        if let Some(b) = base_ty(&c[1]) {
                            // char* など struct 以外を指す欄でも、Default を持てないので生ポインター構造体として扱う
                            RAWSTRUCTS.with(|r| r.borrow_mut().insert(n.clone()));
                            if let T::St(sn) = &b {
                                RAWSTRUCTS.with(|r| r.borrow_mut().insert(n.clone()));
                                RAWSTRUCTS.with(|r| r.borrow_mut().insert(sn.clone()));
                            }
                            fs.push((c[3].to_string(), T::Raw(Box::new(b))));
                        }
                    } else if let Some(t) = base_ty(&c[1]).and_then(|b| wrap(b, &dims(&c[4])?)) {
                        fs.push((c[3].to_string(), t));
                    }
                }
                continue;
            }
            if let Some(c) = func.captures(l) {
                let ps = c[4].trim();
                let pv: Option<Vec<T>> = if ps.is_empty() || ps == "void" {
                    Some(vec![])
                } else {
                    split_args(ps)
                        .iter()
                        .map(|p| param(p).map(|x| x.1))
                        .collect()
                };
                if let Some(pv) = pv {
                    FUNCS.with(|m| m.borrow_mut().insert(c[3].to_string(), (pv, ret_of(&c))));
                    ALIAS.with(|m| m.borrow_mut().remove(&c[3]));
                }
            }
        }
    }
    let mut out = format!("// {}\n#![allow(unused_mut, unused_variables, unused_parens, unused_assignments, unused_unsafe, dead_code, non_snake_case, non_upper_case_globals)]\n// 元の C を 1 行ずつ写した結果の書き方の癖だけを許す(意味・安全性に関わる lint は許さない)\n#![allow(clippy::needless_return, clippy::manual_range_contains, clippy::print_with_newline, clippy::suspicious_else_formatting, clippy::possible_missing_else, clippy::double_parens, clippy::needless_late_init)]\n\n", crate::i18n::cm("hdr", &[("tool", "c2rust")]));
    let mut in_main = false;
    let mut ret_ty: Option<T> = None;
    let mut stack: Vec<bool> = vec![];
    let mut dos: Vec<usize> = vec![];
    // switch: (switch の波括弧の深さ, 腕が開いているか, たまったラベル, 直前が break/return か, default があるか, 腕の深さ)
    let mut sws: Vec<(usize, bool, Vec<String>, bool, bool, usize, bool)> = vec![];
    let sw_re = crate::util::rxc(r"^switch\s*\((.*)\)\s*\{$").unwrap();
    let case_re = crate::util::rxc(r"^case\s+(.+?)\s*:$").unwrap();
    let dowhile = crate::util::rxc(r"^\}\s*while\s*\((.*)\)\s*;$").unwrap();
    let mut in_struct = false;
    let mut todo = 0;
    let mut skip_fn = 0i32;
    let mut todo_close: Vec<usize> = vec![];
    let mut if_false: Vec<usize> = vec![];
    for (i, raw) in src.lines().enumerate() {
        let l = strip_comment(raw).trim();
        if l.is_empty() || l.starts_with("#include") || l.starts_with("using namespace") {
            continue;
        }
        take_unsafe();
        if skip_fn > 0 {
            out.push_str(&format!("// TODO(c2rust): {l}\n"));
            skip_fn += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            todo += 1;
            continue;
        }
        let ind = "    ".repeat(stack.len());
        if let Some(c) = define.captures(l) {
            if let Some((e, t)) = ex(&c[2]).filter(|(_, t)| is_num(t)) {
                set_var(&c[1], t.clone());
                out.push_str(&format!("{ind}const {}: {} = {e};\n", &c[1], rs(&t)));
                continue;
            }
        }
        if let Some(c) = sdef.captures(l) {
            if let Some(fs) = STRUCTS.with(|m| m.borrow().get(&c[1]).cloned()) {
                let has_fn = fs.iter().any(|(_, t)| matches!(t, T::Fn(..)));
                let has_raw = fs.iter().any(|(_, t)| matches!(t, T::Raw(_)));
                let derive = if has_raw || has_fn {
                    "#[derive(Clone, Copy, Debug)]"
                } else {
                    "#[derive(Clone, Copy, Default, Debug)]"
                };
                out.push_str(&format!("{derive}\nstruct {} {{\n", &c[1]));
                for (n, t) in fs.iter() {
                    out.push_str(&format!("    {n}: {},\n", rs(t)));
                }
                out.push_str("}\n\n");
                if has_fn && !has_raw {
                    // 関数ポインターは Default を持たないので、呼ぶと止まる空の関数で埋める
                    out.push_str(&format!(
                        "impl Default for {} {{\n    fn default() -> Self {{\n        {} {{\n",
                        &c[1], &c[1]
                    ));
                    for (n, t) in fs.iter() {
                        if matches!(t, T::Fn(..)) {
                            out.push_str(&format!(
                                "            {n}: |{}| panic!(\"null function pointer\"),\n",
                                vec!["_"; if let T::Fn(p, _) = t { p.len() } else { 0 }].join(", ")
                            ));
                        } else {
                            out.push_str(&format!("            {n}: Default::default(),\n"));
                        }
                    }
                    out.push_str("        }\n    }\n}\n\n");
                }
                in_struct = true;
                continue;
            }
        }
        if in_struct {
            if l.starts_with('}') {
                in_struct = false;
            }
            continue;
        }
        if let Some(c) = func.captures(l) {
            let ps = c[4].trim();
            let pv: Option<Vec<(String, T)>> = if ps.is_empty() || ps == "void" {
                Some(vec![])
            } else {
                split_args(ps).iter().map(|p| param(p)).collect()
            };
            if pv.is_none() && stack.is_empty() && l.ends_with('{') {
                out.push_str(&format!("// TODO(c2rust): {l}\n"));
                skip_fn = 1;
                todo += 1;
                continue;
            }
            if let Some(pv) = pv {
                let is_main = &c[3] == "main";
                let rt = ret_of(&c);
                let r = rt
                    .as_ref()
                    .map(|t| format!(" -> {}", rs(t)))
                    .unwrap_or_default();
                reset_globals_for_function();
                let args: Vec<String> = pv
                    .iter()
                    .map(|(n, t)| {
                        set_var(n, t.clone());
                        if matches!(t, T::Slice(_) | T::Ptr(_)) {
                            format!("{n}: {}", rs(t))
                        } else {
                            format!("mut {n}: {}", rs(t))
                        }
                    })
                    .collect();
                // 保守のため、元の C のどこから来たかを関数の前に残す(行番号と元の宣言)
                out.push_str(&format!(
                    "{ind}/// {}\n",
                    crate::i18n::cm(
                        "c_fn_doc",
                        &[
                            ("line", &(i + 1).to_string()),
                            ("src", l.trim_end_matches('{').trim())
                        ]
                    )
                ));
                out.push_str(&format!("{ind}fn {}({}){r} {{\n", &c[3], args.join(", ")));
                stack.push(is_main);
                in_main = is_main;
                ret_ty = rt;
                continue;
            }
        }
        // ---- switch / case / default ----
        if let Some(c) = sw_re.captures(l) {
            if let Some((e, t)) =
                ex(c[1].trim()).filter(|(_, t)| matches!(t, T::I32 | T::I64 | T::Char))
            {
                out.push_str(&format!(
                    "{ind}match {e} {{
"
                ));
                stack.push(false);
                sws.push((stack.len(), false, vec![], false, false, 0, t == T::Char));
                continue;
            }
        }
        if let Some(sw) = sws.last_mut() {
            let is_default = l == "default:";
            let case_c = case_re.captures(l);
            let at_block = stack.len() == sw.0 || (sw.1 && stack.len() == sw.5);
            if at_block && (is_default || case_c.is_some()) {
                if sw.1 {
                    if !sw.3 {
                        out.push_str(&format!(
                            "{}// TODO(c2rust): 前の case が break なしで次へ抜ける(fallthrough)
",
                            "    ".repeat(stack.len())
                        ));
                        todo += 1;
                    }
                    stack.pop();
                    out.push_str(&format!(
                        "{}}}
",
                        "    ".repeat(stack.len())
                    ));
                    sw.1 = false;
                }
                if is_default {
                    sw.2.push("_".to_string());
                    sw.4 = true;
                } else if let Some(c) = case_c {
                    let lab = c[1].trim();
                    let lab = if lab.starts_with('\'') {
                        if sw.6 {
                            format!("b{lab}")
                        } else {
                            match lab {
                                "'\\n'" => "10".to_string(),
                                "'\\t'" => "9".to_string(),
                                "'\\0'" => "0".to_string(),
                                _ if lab.chars().count() == 3 => {
                                    (lab.chars().nth(1).unwrap() as u32).to_string()
                                }
                                _ => {
                                    out.push_str(&format!(
                                        "{}// TODO(c2rust): case {lab}\n",
                                        "    ".repeat(stack.len())
                                    ));
                                    todo += 1;
                                    "_".to_string()
                                }
                            }
                        }
                    } else {
                        lab.to_string()
                    };
                    sw.2.push(lab);
                }
                continue;
            }
            // ラベルのあとの最初の文: 腕を開く
            if !sw.1 && !sw.2.is_empty() && l != "}" && stack.len() == sw.0 {
                let pats = if sw.2.iter().any(|x| x == "_") {
                    "_".to_string()
                } else {
                    sw.2.join(" | ")
                };
                sw.2.clear();
                out.push_str(&format!(
                    "{}{pats} => {{
",
                    "    ".repeat(stack.len())
                ));
                stack.push(false);
                sw.1 = true;
                sw.5 = stack.len();
                sw.3 = false;
            }
            if sw.1 && stack.len() == sw.5 && (l == "break;") {
                sw.3 = true;
                continue;
            }
            if sw.1 && stack.len() == sw.5 && l != "break;" && l != "}" {
                sw.3 = l.starts_with("return");
            }
            if l == "}" && ((!sw.1 && stack.len() == sw.0) || (sw.1 && stack.len() == sw.5)) {
                // switch の終わり
                if sw.1 {
                    stack.pop();
                    out.push_str(&format!(
                        "{}}}
",
                        "    ".repeat(stack.len())
                    ));
                }
                if !sw.4 {
                    out.push_str(&format!(
                        "{}_ => {{}}
",
                        "    ".repeat(stack.len())
                    ));
                }
                stack.pop();
                out.push_str(&format!(
                    "{}}}
",
                    "    ".repeat(stack.len())
                ));
                sws.pop();
                continue;
            }
        }
        if l == "do {" || l == "do{" {
            out.push_str(&format!(
                "{ind}loop {{
"
            ));
            stack.push(false);
            dos.push(stack.len());
            continue;
        }
        if let Some(c) = dowhile.captures(l) {
            if dos.last() == Some(&stack.len()) {
                if let Some(e) = cond(c[1].trim()).map(us) {
                    dos.pop();
                    out.push_str(&format!(
                        "{ind}if !({e}) {{ break; }}
"
                    ));
                    stack.pop();
                    out.push_str(&format!(
                        "{}}}
",
                        "    ".repeat(stack.len())
                    ));
                    continue;
                }
            }
        }
        if l == "}" && todo_close.last() == Some(&stack.len()) {
            todo_close.pop();
            stack.pop();
            if if_false.last() == Some(&(stack.len() + 1)) {
                if_false.pop();
                out.push_str(&format!("{}}}\n", "    ".repeat(stack.len())));
                continue;
            }
            out.push_str(&format!(
                "{}// TODO(c2rust): }}\n",
                "    ".repeat(stack.len())
            ));
            continue;
        }
        if l == "}" {
            stack.pop();
            out.push_str(&format!("{}}}\n", "    ".repeat(stack.len())));
            continue;
        }
        if l.starts_with("} else {") || l == "else {" {
            out.push_str(&format!(
                "{}}} else {{\n",
                "    ".repeat(stack.len().saturating_sub(1))
            ));
            continue;
        }
        let mut emit: Option<String> = None;
        let mut wrapped = false;
        if let Some(c) = forl.captures(l) {
            if c[1] == c[3] && c[1] == c[6] {
                set_var(&c[1], T::I32);
                let a = ex_to(c[2].trim(), &T::I32).map(us);
                let b = ex_to(c[5].trim(), &T::I32).map(us);
                if let (Some(a), Some(b)) = (a, b) {
                    out.push_str(&format!(
                        "{ind}for {} in {a}..{}{b} {{\n",
                        &c[1],
                        if &c[4] == "<=" { "=" } else { "" }
                    ));
                    stack.push(false);
                    continue;
                }
            }
        }
        if let Some(c) = ifl.captures(l) {
            if let Some(e) = cond(c[2].trim()).map(us) {
                let pre = if c.get(1).is_some() {
                    format!("{}}} else ", "    ".repeat(stack.len().saturating_sub(1)))
                } else {
                    ind.clone()
                };
                out.push_str(&format!("{pre}if {e} {{\n"));
                if c.get(1).is_none() {
                    stack.push(false);
                }
                continue;
            }
        }
        if let Some(c) = whl.captures(l) {
            let cd = c[1].trim();
            if crate::util::rxc(r"^[1-9]\d*$").unwrap().is_match(cd) {
                emit = Some("loop {".into());
            } else if let Some(e) = cond(cd).map(us) {
                emit = Some(format!("while {e} {{"));
            }
            if let Some(e) = emit {
                out.push_str(&format!("{ind}{e}\n"));
                stack.push(false);
                continue;
            }
        }
        if let Some(c) = call.captures(l) {
            emit = if &c[1] == "puts" {
                let a = c[2].trim();
                if a.starts_with('"') && a.ends_with('"') {
                    Some(format!("println!({a});"))
                } else {
                    match ex(a) {
                        Some((e, T::Arr(el, _))) | Some((e, T::Slice(el))) if *el == T::Char => {
                            Some(format!("println!(\"{{}}\", c_str({e}.as_mut_ptr()));"))
                        }
                        Some((e, T::Raw(el))) if *el == T::Char => {
                            Some(format!("println!(\"{{}}\", c_str({e}));"))
                        }
                        _ => None,
                    }
                }
            } else {
                fmt(&c[2]).map(|f| format!("print!({f});"))
            };
        } else if let Some(c) = fpr.captures(l) {
            let parts = split_args(&c[1]);
            if parts.len() >= 2 {
                let fl = parts[0].trim();
                let rest = parts[1..].join(",");
                emit = fmt(&rest).and_then(|f| match fl {
                    "stdout" => Some(format!("print!({f});")),
                    "stderr" => Some(format!("eprint!({f});")),
                    _ => match ex(fl) {
                        Some((e, T::Raw(el))) if *el == T::File => {
                            Some(format!("c_fputs({e}, &format!({f}));"))
                        }
                        _ => None,
                    },
                });
            }
        } else if let Some(c) = fnptr_arr.captures(l) {
            // int (*tab[2])(int, int) = {add, mul};  →  let mut tab: [fn(i32, i32) -> i32; 2] = [add, mul];
            let n: Option<usize> = c[3]
                .parse()
                .ok()
                .or_else(|| ex(&c[3]).and_then(|x| x.0.parse().ok()));
            if let (Some((nm, T::Fn(ps, r))), Some(n)) =
                (fnptr(&format!("{} (*{})({})", &c[1], &c[2], &c[4])), n)
            {
                let ft = T::Fn(ps, r);
                let items: Vec<String> = split_args(&c[5])
                    .iter()
                    .filter_map(|a| ex(a.trim()).and_then(|(e, t)| coerce(&e, &t, &ft)))
                    .collect();
                if items.len() == n {
                    emit = Some(format!(
                        "let mut {nm}: [{}; {n}] = [{}];",
                        rs(&ft),
                        items.join(", ")
                    ));
                    set_var(&nm, T::Arr(Box::new(ft), n));
                }
            }
        } else if let Some(c) = fnptr_decl.captures(l) {
            // int (*g)(int) = sq;  →  let mut g: fn(i32) -> i32 = sq;
            if let (Some((n, t)), Some((e, _))) = (fnptr(&c[1]), ex(c[2].trim())) {
                emit = Some(format!("let mut {n}: {} = {e};", rs(&t)));
                set_var(&n, t);
            }
        } else if let Some(c) = qsort_re.captures(l) {
            // qsort(v, n, sizeof(T), cmp);  →  v[..n].sort_by(...) で比較関数を呼ぶ
            let parts = split_args(&c[1]);
            if parts.len() == 4 && FUNCS.with(|m| m.borrow().contains_key(parts[3].trim())) {
                if let (Some((arr, at)), Some((n, _))) = (ex(parts[0].trim()), ex(parts[1].trim()))
                {
                    if matches!(&at, T::Arr(el, _) | T::Slice(el) if matches!(**el, T::I32 | T::I64 | T::F64 | T::F32 | T::St(_)))
                    {
                        let cf = parts[3].trim();
                        emit = Some(format!("{arr}[..({n}) as usize].sort_by(|x, y| {{ let mut x = *x; let mut y = *y; ({cf}(&mut x, &mut y) as i64).cmp(&0) }});"));
                    }
                }
            }
        } else if let Some(c) = sprintf_re.captures(l) {
            // sprintf(buf, "...", 引数...) → c_sprintf(buf, &format!(...))
            let mut parts = split_args(&c[1]);
            let limit = if l.trim_start().starts_with("snprintf") && parts.len() >= 3 {
                Some(parts.remove(1))
            } else {
                None
            };
            if parts.len() >= 2 {
                let rest = parts[1..].join(",");
                emit = fmt(&rest).and_then(|f| {
                    // snprintf は大きさで切り詰める(大きさを式にできないときは TODO に残す)
                    let (func, size) = match &limit {
                        Some(n) => ("c_snprintf", format!("({}) as usize, ", ex(n.trim())?.0)),
                        None => ("c_sprintf", String::new()),
                    };
                    match ex(parts[0].trim()) {
                        Some((e, T::Arr(el, _))) | Some((e, T::Slice(el))) if *el == T::Char => {
                            Some(format!("{func}({e}.as_mut_ptr(), {size}&format!({f}));"))
                        }
                        Some((e, T::Raw(el))) if *el == T::Char => {
                            Some(format!("{func}({e}, {size}&format!({f}));"))
                        }
                        _ => None,
                    }
                });
            }
        } else if let Some(c) = scanf_re.captures(l) {
            // scanf("%d %lf", &a, &b); → 変数へ代入(`&名前` だけ。空白区切りの数値)
            let parts = split_args(&c[1]);
            let f = parts
                .first()
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let spec = crate::util::rxc(r"%(?:ll|l|h)?([dfi])").unwrap();
            let specs: Vec<(String, bool)> = spec
                .captures_iter(&f)
                .map(|m| (m[1].to_string(), m[0].starts_with("%l")))
                .collect();
            if f.starts_with('"') && specs.len() == parts.len() - 1 && !specs.is_empty() {
                let mut stmts = vec![];
                for ((letter, long), a) in specs.iter().zip(&parts[1..]) {
                    let a = a.trim();
                    let Some(name) = a
                        .strip_prefix('&')
                        .map(str::trim)
                        .filter(|n| n.chars().all(|ch| ch.is_alphanumeric() || ch == '_'))
                    else {
                        stmts.clear();
                        break;
                    };
                    let f_name = match (ex(name).map(|x| x.1), letter.as_str(), long) {
                        (Some(T::I32), "d" | "i", false) => "c_scan_i32",
                        (Some(T::I64), "d" | "i", _) => "c_scan_i64",
                        (Some(T::F64), "f", true) => "c_scan_f64",
                        (Some(T::F32), "f", false) => "c_scan_f32",
                        _ => {
                            stmts.clear();
                            break;
                        }
                    };
                    stmts.push(format!("{name} = {f_name}();"));
                }
                if !stmts.is_empty() {
                    emit = Some(stmts.join(" "));
                }
            }
        } else if let Some(c) = cout.captures(l) {
            let (mut f, mut a, mut nl, mut ok) = (String::new(), vec![], false, true);
            for it in c[1].split("<<").map(str::trim) {
                if it == "endl" || it == "std::endl" {
                    nl = true;
                } else if it.starts_with('"') && it.ends_with('"') && it.len() >= 2 {
                    f.push_str(&it[1..it.len() - 1].replace('{', "{{").replace('}', "}}"));
                } else if let Some((e, _)) = ex(it) {
                    f.push_str("{}");
                    a.push(e);
                } else {
                    ok = false;
                }
            }
            if nl {
                f.push('\n');
            }
            if ok {
                emit = Some(format!(
                    "print!(\"{f}\"{});",
                    a.iter().map(|x| format!(", {x}")).collect::<String>()
                ));
            }
        } else if (l == "break;" || l == "continue;") && !(l == "continue;" && !dos.is_empty()) {
            emit = Some(l.to_string());
        } else if let Some(c) = multi.captures(l) {
            let parts = split_args(&c[2]);
            wrapped = true;
            emit = if parts.len() > 1 {
                parts
                    .iter()
                    .map(|p| decl_one(&format!("{} {};", &c[1], p.trim())))
                    .collect::<Option<Vec<_>>>()
                    .map(|v| v.join(&format!("\n{ind}")))
            } else {
                decl_one(l)
            };
            // 関数の外の宣言は `static mut`(使うたびに unsafe)
            if stack.is_empty() {
                if let Some(e) = emit.take() {
                    let mut names = vec![];
                    for ln in e.lines() {
                        if let Some(r) = ln.trim_start().strip_prefix("let mut ") {
                            if let Some(n) = r.split(':').next() {
                                names.push(n.trim().to_string());
                            }
                        }
                    }
                    for n in &names {
                        GLOB_MASTER.with(|g| g.borrow_mut().insert(n.clone()));
                        GLOB_ACTIVE.with(|g| g.borrow_mut().insert(n.clone()));
                    }
                    let fixed: Vec<String> = e
                        .lines()
                        .map(|ln| match ln.trim_start().strip_prefix("let mut ") {
                            Some(r) => {
                                // static の初期値は const でなければならないので、構造体の `::default()` は zeroed にする
                                let re = crate::util::rxc(r"\w+::default\(\)").unwrap();
                                format!(
                                    "static mut G_{}",
                                    re.replace_all(r, "unsafe { std::mem::zeroed() }")
                                )
                            }
                            None => ln.to_string(),
                        })
                        .collect();
                    emit = Some(fixed.join(&format!("\n{ind}")));
                }
            }
        } else if let Some(r) = l
            .strip_prefix("return")
            .filter(|r| r.starts_with(' ') || r.starts_with(';'))
        {
            let r = r.trim().trim_end_matches(';').trim();
            wrapped = true;
            emit = if r.is_empty() || (in_main && r == "0") {
                Some("return;".into())
            } else if in_main {
                // main の終了コード(0 以外)を捨てない: process::exit に渡す / keep a non-zero exit code of main
                init(r, &T::I32).map(|e| format!("std::process::exit({});", us(e)))
            } else {
                ret_ty
                    .as_ref()
                    .and_then(|t| init(r, t))
                    .map(|e| format!("return {};", us(e)))
            };
        } else if let Some(a) = assign(l) {
            emit = Some(a);
        } else if let Some(c) = incp
            .captures(l)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .or_else(|| {
                incq.captures(l)
                    .map(|c| (c[2].to_string(), c[1].to_string()))
            })
        {
            let plus = c.1 == "++";
            emit = ex(&c.0).and_then(|(e, t)| match t {
                T::Raw(_) => Some(format!(
                    "{e} = {e}.wrapping_offset({});",
                    if plus { "1" } else { "-1" }
                )),
                t if is_num(&t) => Some(format!(
                    "{e} {}= {};",
                    if plus { "+" } else { "-" },
                    if is_float(&t) { "1.0" } else { "1" }
                )),
                _ => None,
            });
        } else if callst.is_match(l) {
            emit = ex(l.trim_end_matches(';')).map(|(e, _)| format!("{e};"));
        }
        if let Some(e) = emit {
            let e = if wrapped {
                take_unsafe();
                e
            } else {
                us(e)
            };
            out.push_str(&format!("{ind}{e}\n"));
            continue;
        }
        todo += 1;
        out.push_str(&format!("{ind}// TODO(c2rust): {l}\n"));
        rep.push(format!("{name}:{}: 未対応 `{l}`", i + 1));
        if l.ends_with('{') {
            // 変換できなかったブロックの開き。対応する `}` も TODO として残す(括弧の数を崩さない)
            if !l.starts_with('}') && !l.starts_with("else") {
                out.push_str(&format!(
                    "{ind}if false {{ // 本体は実行しない(変換できなかった開き)\n"
                ));
                if_false.push(stack.len() + 1);
            }
            stack.push(false);
            todo_close.push(stack.len());
        }
    }
    let mut out = annotate_hotspots(&out);
    let rt_used = [
        "c_strlen(",
        "c_strcpy(",
        "c_strcat(",
        "c_strcmp(",
        "c_atoi(",
        "c_str(",
        "c_malloc(",
        "c_calloc(",
        "c_realloc(",
        "c_memcpy(",
        "c_memmove(",
        "c_memcmp(",
        "c_strstr(",
        "c_free(",
        "c_fopen(",
        "c_fclose(",
        "c_fputs",
        "c_fgets(",
        "CFile",
        "c_scan_",
        "c_alt(",
        "c_altz(",
        "c_sprintf(",
        "c_snprintf(",
    ];
    if rt_used.iter().any(|k| out.contains(k)) {
        out.push_str(RUNTIME);
    }
    if todo > 0 {
        rep.push(format!(
            "{name}: 未対応の行 {todo} 個(TODO(c2rust) として残しました)"
        ));
    }
    let base = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .rsplit_once('.')
        .map(|x| x.0)
        .unwrap_or("prog");
    vec![(format!("{base}.rs"), out)]
}

/// `a[i++] = e;` / `a[i--] = e;`(添字の後置増減)を `a[i] = e;` と `i++;` の2行に、
/// `... a[--i] ...;`(前置)を `i--;` と `... a[i] ...;` の2行に分ける。
fn split_index_incr(src: &str) -> String {
    let re =
        crate::util::rxc(r"^(\s*)(\w+(?:\.\w+|->\w+)*)\[(\w+)(\+\+|--)\]\s*=\s*(.+);\s*$").unwrap();
    let pre = crate::util::rxc(r"^(\s*).*\[(--|\+\+)(\w+)\]").unwrap();
    let pre_strip = crate::util::rxc(r"\[(?:--|\+\+)(\w+)\]").unwrap();
    // `if (++k > 4) {` / `if (--n == 0) {` の前置増減は、先に `k++;` を1行出して条件から外す(if の条件は1回だけ評価されるので同じ意味)
    let pre_if = crate::util::rxc(r"^(\s*)if\s*\(\s*(\+\+|--)(\w+)(.*)$").unwrap();
    let post_deref = crate::util::rxc(r"\*(\w+)\+\+").unwrap();
    let mut out: Vec<String> = vec![];
    for l in src.lines() {
        if let Some(c) = pre_if.captures(l) {
            out.push(format!("{}{}{};", &c[1], &c[3], &c[2]));
            out.push(format!("{}if ({}{}", &c[1], &c[3], &c[4]));
            continue;
        }
        // 文の中の `*p++`(1回だけ)は、`*p` にして文のあとへ `p++;` を出す(`h = h * 33 + (unsigned char)*s++;` など)
        let t = l.trim_start();
        let simple = t.ends_with(';')
            && !l.contains('{')
            && !["for", "while", "if", "return", "else", "switch", "do"]
                .iter()
                .any(|k| t.starts_with(k));
        if simple && post_deref.find_iter(l).count() == 1 {
            let c = post_deref.captures(l).unwrap();
            let indent: String = l.chars().take_while(|c| c.is_whitespace()).collect();
            out.push(post_deref.replace(l, "*$1").into_owned());
            out.push(format!("{}{}++;", indent, &c[1]));
            continue;
        }
        if let Some(c) = re.captures(l) {
            out.push(format!("{}{}[{}] = {};", &c[1], &c[2], &c[3], &c[5]));
            out.push(format!("{}{}{};", &c[1], &c[3], &c[4]));
        } else if let Some(c) = pre.captures(l).filter(|_| {
            !l.contains('{') && l.trim_end().ends_with(';') && !l.trim_start().starts_with("for")
        }) {
            out.push(format!("{}{}{};", &c[1], &c[3], &c[2]));
            out.push(pre_strip.replace(l, "[$1]").into_owned());
        } else {
            out.push(l.to_string());
        }
    }
    out.join("\n")
}

/// 32ビットの `unsigned` のスカラー変数は、代入の行で下位32ビットに丸めて C の折り返しを再現する。
/// (式の途中の値、`unsigned long`、配列・構造体の要素・引数・戻り値は対象外。)
fn mask_unsigned32(src: &str) -> String {
    // `unsigned int` は `unsigned` に揃え、`unsigned a = 1, b;` と `x -= 1; y++;` は1行1文に分ける(括弧・文字列の無い行だけ)
    // 行頭の宣言だけ(`typedef unsigned int X;` は後段の別名処理が必要とするので触らない)
    let src = crate::util::rxc(r"(?m)^([ \t]*)unsigned[ \t]+int\b")
        .unwrap()
        .replace_all(src, "${1}unsigned")
        .into_owned();
    let multi = crate::util::rxc(r#"(?m)^([ \t]*)(unsigned|uint32_t)[ \t]+([^;(){}\[\]"'*\n]+,[^;(){}\[\]"'*\n]*(?:\*[^;(){}\[\]"'\n]*)?);[ \t]*$"#).unwrap();
    let src = multi
        .replace_all(&src, |c: &regex::Captures| {
            c[3].split(',')
                .map(|d| format!("{}{} {};", &c[1], &c[2], d.trim()))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .into_owned();
    let stmts =
        crate::util::rxc(r#"(?m)^([ \t]*)([^;(){}"'#/\n]+;(?:[ \t]*[^;(){}"'#/\n]+;)+)[ \t]*$"#)
            .unwrap();
    let src = stmts
        .replace_all(&src, |c: &regex::Captures| {
            c[2].split(';')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!("{}{s};", &c[1]))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .into_owned();
    let src = src.as_str();
    let decl = crate::util::rxc(
        r"(?m)^[ \t]*(?:unsigned(?:[ \t]+int)?|uint32_t)[ \t]+(\w+)[ \t]*(?:=[^;,\n]*)?;",
    )
    .unwrap();
    let mut names: Vec<String> = decl.captures_iter(src).map(|c| c[1].to_string()).collect();
    names.sort();
    names.dedup();
    // `printf("%u", u - v)` の `%u` の引数も丸める(文字列を含まず括弧が2段までの引数の並びだけ)
    let call = crate::util::rxc(r#"\bprintf\s*\(\s*("(?:[^"\\\n]|\\.)*")\s*,((?:[^()"';\n]|\((?:[^()"';\n]|\([^()"';\n]*\))*\))*)\)\s*;"#).unwrap();
    let spec = crate::util::rxc(r"%[-+ #0-9.*]*(?:hh|h|ll|l|z)?([a-zA-Z%])").unwrap();
    let mut out = call
        .replace_all(src, |m: &regex::Captures| {
            let kinds: Vec<bool> = spec
                .captures_iter(&m[1])
                .filter(|c| &c[1] != "%")
                .map(|c| {
                    c.get(0).unwrap().as_str().ends_with('u')
                        && !c[0].contains('l')
                        && !c[0].contains('*')
                })
                .collect();
            // 括弧の外のカンマだけで引数を分ける
            let (mut parts, mut depth, mut start) = (Vec::new(), 0i32, 0usize);
            for (i, ch) in m[2].char_indices() {
                match ch {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    ',' if depth == 0 => {
                        parts.push(m[2][start..i].to_string());
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            parts.push(m[2][start..].to_string());
            let args: Vec<String> = parts
                .iter()
                .map(|a| a.trim())
                .enumerate()
                .map(|(k, a)| {
                    let uses = names.iter().any(|n| {
                        crate::util::rxc(&format!(r"(^|[^.\w]){n}($|[^\w\[.])"))
                            .unwrap()
                            .is_match(a)
                    });
                    if uses && kinds.get(k) == Some(&true) && a.contains(['-', '+', '*', '~', '<'])
                    {
                        format!("({a}) & 4294967295")
                    } else {
                        a.to_string()
                    }
                })
                .collect();
            format!("printf({}, {});", &m[1], args.join(", "))
        })
        .into_owned();
    for n in names {
        // 同じ名前が別の型でも宣言されていれば触らない
        let other = crate::util::rxc(&format!(
            r"\b(?:char|int|long|short|float|double|int\d+_t|size_t)[ \t\*]+{n}\b"
        ))
        .unwrap();
        if other
            .find_iter(&out)
            .any(|m| !out[..m.start()].trim_end().ends_with("unsigned"))
        {
            continue;
        }
        let set = crate::util::rxc(&format!(r"(?m)^([ \t]*(?:(?:unsigned(?:[ \t]+int)?|uint32_t)[ \t]+)?){n}[ \t]*(<<|[-+*|^])?=[ \t]*([^=;\n][^;,\n]*);[ \t]*$")).unwrap();
        out = set
            .replace_all(&out, |m: &regex::Captures| match m.get(2) {
                Some(op) => format!(
                    "{}{n} = ({n} {} ({})) & 4294967295;",
                    &m[1],
                    op.as_str(),
                    &m[3]
                ),
                None => format!("{}{n} = ({}) & 4294967295;", &m[1], &m[3]),
            })
            .into_owned();
        let step = crate::util::rxc(&format!(
            r"(?m)^([ \t]*)(?:{n}[ \t]*(\+\+|--)|(\+\+|--)[ \t]*{n})[ \t]*;[ \t]*$"
        ))
        .unwrap();
        out = step
            .replace_all(&out, |m: &regex::Captures| {
                let op = m.get(2).or(m.get(3)).map_or("+", |x| &x.as_str()[..1]);
                format!("{}{n} = ({n} {op} 1) & 4294967295;", &m[1])
            })
            .into_owned();
    }
    out
}

/// 数値の `typedef unsigned int uint;` を取り除いて名前を元の型に置き換え、整数定数の `u`/`U` 接尾辞と printf の `%u` を符号つきの書き方に直す。
/// (unsigned は I64 で持つので、32ビットを超えない範囲では C と同じ値になる。折り返しは再現しない。)
fn simplify_unsigned(src: &str) -> String {
    let td = crate::util::rxc(r"^\s*typedef\s+((?:unsigned\s+|signed\s+)?(?:int|long\s+long|long|short|char|double|float))\s+(\w+)\s*;\s*$").unwrap();
    let mut aliases: Vec<(Regex, String)> = [
        "int8_t:int",
        "int16_t:int",
        "int32_t:int",
        "int64_t:long long",
        "uint8_t:unsigned char",
        "uint16_t:unsigned",
        "uint32_t:unsigned",
        "uint64_t:unsigned",
        "size_t:unsigned",
        "ssize_t:long long",
    ]
    .iter()
    .map(|p| {
        let (n, t) = p.split_once(':').unwrap();
        (
            crate::util::rxc(&format!(r"\b{n}\b")).unwrap(),
            t.to_string(),
        )
    })
    .collect();
    let mut lines: Vec<String> = vec![];
    for l in src.lines() {
        if let Some(c) = td.captures(l) {
            aliases.push((
                crate::util::rxc(&format!(r"\b{}\b", regex::escape(&c[2]))).unwrap(),
                c[1].to_string(),
            ));
            lines.push(String::new());
        } else {
            lines.push(l.to_string());
        }
    }
    let suffix = crate::util::rxc(r"\b(\d+)[uU](?:[lL]{1,2})?\b").unwrap();
    let pct = crate::util::rxc(r"%(\d*)(l{0,2})u").unwrap();
    // `unsigned long` / `unsigned long long` / `unsigned short` は `unsigned`(I64 で持つ)へ寄せる
    let ulong = crate::util::rxc(r"\bunsigned\s+(?:long\s+long|long|short)\b").unwrap();
    lines
        .into_iter()
        .map(|mut l| {
            for (re, to) in &aliases {
                l = re.replace_all(&l, to.as_str()).into_owned();
            }
            l = ulong.replace_all(&l, "unsigned").into_owned();
            // `%08u` の `08u` を数値の接尾辞と取り違えないよう、書式を先に直す
            l = pct.replace_all(&l, "%${1}${2}d").into_owned();
            suffix.replace_all(&l, "$1").into_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 難所(ヒープ確保・ポインター演算・グローバル変数)の行の末尾に、`--lang` で選んだ言語の注意書きを付ける。
/// 生成した本体だけが対象(あとで足すランタイム部分には付けない)。
fn annotate_hotspots(code: &str) -> String {
    let (heap, ptr, glob) = (
        crate::i18n::cm("note_heap", &[]),
        crate::i18n::cm("note_ptr", &[]),
        crate::i18n::cm("note_global", &[]),
    );
    code.lines()
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("//") || l.contains("//") {
                return l.to_string();
            }
            let note = if t.starts_with("static mut G_") {
                &glob
            } else if l.contains("c_malloc(") || l.contains("c_calloc(") {
                &heap
            } else if l.contains(".wrapping_offset(") {
                &ptr
            } else {
                return l.to_string();
            };
            format!("{l} // {note}")
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    fn conv(s: &str) -> (String, Vec<String>) {
        let mut r = vec![];
        let o = convert(s, "t.c", &mut r);
        (o[0].1.clone(), r)
    }

    #[test]
    fn split_index_incr_prefix_if() {
        let o = super::split_index_incr(
            "    if (++k > 4) {
    }",
        );
        assert!(
            o.starts_with(
                "    k++;
    if (k > 4) {"
            ),
            "{o}"
        );
    }

    #[test]
    fn todo_block_opener_does_not_run_body() {
        let src = "int main(void){\n int a = 1;\n while (weird_fn(a) > 0) {\n  a = 99;\n }\n return 0;\n}\n";
        let (r, rep) = conv(src);
        assert!(!rep.is_empty());
        assert!(r.contains("if false {"), "{r}");
        assert!(!r.contains("// TODO(c2rust): }"), "{r}");
    }

    #[test]
    fn unsigned_long_decl_and_deref_postinc() {
        let src = "int main(void){\n unsigned long h = 5381;\n const char *s = \"ab\";\n while (*s) { h = h * 33 + (unsigned char)*s++; }\n return 0;\n}\n";
        let (r, rep) = conv(src);
        assert!(!r.contains("// TODO(c2rust):"), "{r}");
        assert!(rep.len() == 1 && rep[0].contains("unsigned"), "{rep:?}");
        assert!(r.contains("let mut h: i64 = 5381;"), "{r}");
    }

    #[test]
    fn prefix_incr_in_if_condition() {
        let (t, r) = conv(
            "int main() {
  int k = 0;
  for (;;) {
    if (++k > 4) break;
    if (k == 2) continue;
    printf(\"k%d \", k);
  }
  return 0;
}
",
        );
        assert!(!t.contains("// TODO(c2rust):") && r.is_empty(), "{t}{r:?}");
        assert!(t.contains("k += 1;") && t.contains("if k > 4 {"), "{t}");
    }
    #[test]
    fn fn_macro_and_ternary() {
        let (t, r) = conv("#define SQ(x) ((x) * (x))\nint main(void) {\n  int n = 3;\n  int m = n > 2 ? SQ(n) : 0; /* c */\n  printf(\"%x\\n\", m);\n  return 0;\n}\n");
        assert!(t.contains("if n > 2"), "{t}");
        assert!(t.contains("{:x}"), "{t}");
        assert!(!t.contains("// TODO(c2rust):"), "{t}{r:?}");
        assert!(!t.contains("SQ("), "{t}");
    }
    #[test]
    fn basic() {
        let (t, r) = conv("#include <stdio.h>\nint main(void) {\n  int s = 0;\n  for (int i = 1; i <= 3; i++) {\n    s += i;\n  }\n  printf(\"sum=%d %.1f\\n\", s, 2.5);\n  return 0;\n}\n");
        assert!(t.contains("fn main() {"), "{t}");
        assert!(t.contains("for i in 1..=3 {"), "{t}");
        assert!(t.contains("print!(\"sum={} {:.1}\\n\", s, 2.5);"), "{t}");
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn unsupported_kept() {
        let (t, r) = conv("int main() {\n  int *p = 0;\n}\n");
        assert!(t.contains("TODO(c2rust)") && !r.is_empty());
    }
    #[test]
    fn arrays_break_continue() {
        let (t, r) = conv("int main() {\n  int a[5] = {3, 1, 4};\n  double w[3];\n  int i = 0;\n  a[1] = a[i + 2] * 2;\n  w[1] = w[0] + 1;\n  while (1) {\n    i++;\n    if (i > 3) {\n      break;\n    }\n    continue;\n  }\n  return 0;\n}\n");
        assert!(t.contains("let mut a: [i32; 5] = [3, 1, 4, 0, 0];"), "{t}");
        assert!(t.contains("let mut w: [f64; 3] = [0.0; 3];"), "{t}");
        assert!(t.contains("a[1] = a[(i + 2) as usize] * 2;"), "{t}");
        assert!(t.contains("w[1] = w[0] + 1.0;"), "{t}");
        assert!(t.contains("loop {"), "{t}");
        assert!(t.contains("break;") && t.contains("continue;"), "{t}");
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn implicit_promotion() {
        let (t, r) = conv("int main() {\n  int k = 3;\n  double x = k * 1.5;\n  double y = k / 2 + x;\n  int n = x;\n  n += x;\n  double z = k;\n  return 0;\n}\n");
        assert!(t.contains("let mut x: f64 = ((k) as f64) * 1.5;"), "{t}");
        // k / 2 は整数の割り算のまま、その後で小数へ
        assert!(t.contains("let mut y: f64 = ((k / 2) as f64) + x;"), "{t}");
        assert!(t.contains("let mut n: i32 = ((x) as i32);"), "{t}");
        assert!(t.contains("n = ((((n) as f64) + x) as i32);"), "{t}");
        assert!(t.contains("let mut z: f64 = ((k) as f64);"), "{t}");
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn array_params_2d_struct_ptr() {
        let src = "struct P {\n  int x;\n  double y;\n};\nint sum(int a[], int n) {\n  int s = 0;\n  for (int i = 0; i < n; i++) {\n    s += a[i];\n  }\n  return s;\n}\nvoid inc(int *x) {\n  *x = *x + 1;\n}\nvoid mv(struct P *p) {\n  p->x += 1;\n}\nint main() {\n  int a[3] = {1, 2, 3};\n  int m[2][2] = {{1, 2}, {3}};\n  struct P p = {1, 2.5};\n  struct P ps[2];\n  int v = 0;\n  inc(&v);\n  mv(&p);\n  ps[1].y = p.x * 0.5;\n  m[1][1] = sum(a, 3);\n  return 0;\n}\n";
        let (t, r) = conv(src);
        assert!(t.contains("struct P {\n    x: i32,\n    y: f64,\n}"), "{t}");
        assert!(
            t.contains("fn sum(a: &mut [i32], mut n: i32) -> i32 {"),
            "{t}"
        );
        assert!(t.contains("fn inc(x: &mut i32) {"), "{t}");
        assert!(t.contains("*x = *x + 1;"), "{t}");
        assert!(t.contains("p.x += 1;"), "{t}");
        assert!(
            t.contains("let mut m: [[i32; 2]; 2] = [[1, 2], [3, 0]];"),
            "{t}"
        );
        assert!(t.contains("let mut p: P = P { x: 1, y: 2.5 };"), "{t}");
        assert!(t.contains("let mut ps: [P; 2] = [P::default(); 2];"), "{t}");
        assert!(t.contains("inc(&mut v);"), "{t}");
        assert!(t.contains("ps[1].y = ((p.x) as f64) * 0.5;"), "{t}");
        assert!(t.contains("m[1][1] = sum(&mut a, 3);"), "{t}");
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn pointers_strings_files_macros() {
        let src = "#define N 4\nint f(int a[], int x) {\n  return a[0] + x;\n}\nint main() {\n  int a, b = 2, c[N];\n  int *p = &b;\n  *p = 5;\n  int *m = malloc(N * sizeof(int));\n  m[1] = 3;\n  free(m);\n  char s[8] = \"hi\";\n  strcat(s, \"!\");\n  printf(\"%s %c %5d\\n\", s, s[0], strlen(s));\n  double r = sqrt(2.0) + pow(2, 3);\n  int g = f(c, c[0]);\n  FILE *fp = fopen(\"o.txt\", \"w\");\n  fprintf(fp, \"%d\\n\", g);\n  fclose(fp);\n  return 0;\n}\n";
        let (t, r) = conv(src);
        assert!(t.contains("const N: i32 = 4;"), "{t}");
        assert!(
            t.contains(
                "let mut a: i32 = 0;\n    let mut b: i32 = 2;\n    let mut c: [i32; 4] = [0; 4];"
            ),
            "{t}"
        );
        assert!(
            t.contains("let mut p: *mut i32 = (&mut b as *mut i32);"),
            "{t}"
        );
        assert!(t.contains("{ (*p) = 5; }"), "{t}");
        assert!(t.contains("let mut m: *mut i32 = (c_malloc(N * (std::mem::size_of::<i32>() as i32)) as *mut i32);"), "{t}");
        assert!(
            t.contains("{ (*m.wrapping_offset((1) as isize)) = 3; }"),
            "{t}"
        );
        assert!(t.contains("c_free((m as *mut u8));"), "{t}");
        assert!(t.contains("let mut s: [u8; 8] = { let mut b = [0u8; 8]; b[..2].copy_from_slice(b\"hi\"); b };"), "{t}");
        assert!(t.contains("print!(\"{} {} {:5}\\n\", c_str(s.as_mut_ptr()), ((s[0]) as u8 as char), c_strlen(s.as_mut_ptr()));"), "{t}");
        assert!(t.contains("f64::sqrt(2.0) + f64::powf(2.0, 3.0)"), "{t}");
        assert!(
            t.contains("let mut g: i32 = { let _a1 = c[0]; f(&mut c, _a1) };"),
            "{t}"
        );
        assert!(t.contains("c_fputs(fp, &format!(\"{}\\n\", g));"), "{t}");
        assert!(t.contains("fn c_fgets("), "{t}");
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn memory_copy_helpers_preserve_c_overlap_contracts() {
        let src = "#include <string.h>\nint main() { char a[8] = \"abcdefg\"; char b[8] = {0}; memcpy(b, a, 4); memmove(b, a, 4); return 0; }\n";
        let (translated, report) = conv(src);
        assert!(
            translated.contains("std::ptr::copy_nonoverlapping(s, d, n as usize)"),
            "{translated}"
        );
        assert!(
            translated.contains("std::ptr::copy(s, d, n as usize)"),
            "{translated}"
        );
        assert!(
            !translated.contains(
                "fn c_memmove(d: *mut u8, s: *mut u8, n: i32) -> *mut u8 { c_memcpy(d, s, n) }"
            ),
            "{translated}"
        );
        assert!(report.is_empty(), "{report:?}");
    }
}
