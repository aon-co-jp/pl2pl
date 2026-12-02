// f2rust.rs から include! される部分: subroutine/function・character・書式付き出力の補助。
// (名前空間は f2rust.rs と共有)

use std::collections::{HashMap, HashSet};

thread_local! { static STRS: std::cell::RefCell<HashSet<String>> = Default::default(); }
thread_local! { static STRDIM: std::cell::RefCell<std::collections::HashMap<String, usize>> = Default::default(); }
thread_local! { static STRARR: std::cell::RefCell<HashSet<String>> = Default::default(); }
thread_local! { static MUTREF: std::cell::RefCell<HashSet<String>> = Default::default(); }
thread_local! { static STRLEN: std::cell::RefCell<HashMap<String, usize>> = Default::default(); }
thread_local! { static SIGS: std::cell::RefCell<HashMap<String, Sig>> = Default::default(); }

/// subroutine / function の宣言から集めた情報(引数の型・向き・配列か、本体で代入されるか)。
#[derive(Clone, Default)]
struct Sig {
    is_fn: bool,
    args: Vec<String>,
    res: String,
    rty: String,
    vars: HashMap<String, (String, String, bool)>,
    assigned: HashSet<String>,
}

enum PK {
    Arr(String),
    Str,
    Mut(String),
    Val(String),
}

fn rty_of(kw: &str) -> &'static str {
    let k = kw.to_lowercase();
    if k.starts_with("integer") {
        "i32"
    } else if k.starts_with("real") {
        "f32"
    } else if k.starts_with("double") {
        "f64"
    } else if k.starts_with("logical") {
        "bool"
    } else {
        "str"
    }
}

fn implicit_ty(n: &str) -> &'static str {
    match n.chars().next().map(|c| c.to_ascii_lowercase()) {
        Some('i'..='n') => "i32",
        _ => "f32",
    }
}

fn decl_re() -> Regex {
    Regex::new(r"(?i)^(integer|real|double\s+precision|logical|character)\s*(\(\s*(?:len\s*=\s*)?(\w+|\*)\s*\)|\*\s*(\d+))?((?:\s*,\s*[a-z]+(?:\s*\([^)]*\))?)*)\s*(::)?\s*(.+)$").unwrap()
}
fn subr_re() -> Regex {
    Regex::new(r"(?i)^(?:(?:pure|elemental|recursive)\s+)*subroutine\s+(\w+)\s*(?:\((.*)\))?$").unwrap()
}
fn func_re() -> Regex {
    Regex::new(r"(?i)^(?:(?:pure|elemental|recursive)\s+)*(?:(integer|real|double\s+precision|logical)\s+)?function\s+(\w+)\s*\(([^)]*)\)\s*(?:result\s*\(\s*(\w+)\s*\))?$").unwrap()
}
fn endu_re() -> Regex {
    Regex::new(r"(?i)^end\s*(subroutine|function)(\s+\w+)?$").unwrap()
}

/// ソース全体を先に走査して、subroutine / function の引数の型などを集める。
fn scan_units(src: &str) -> HashMap<String, Sig> {
    let (subr, func, endu, decl) = (subr_re(), func_re(), endu_re(), decl_re());
    let assign = Regex::new(r"^(\w+)(\([^()]*\))?\s*=[^=]").unwrap();
    let doas = Regex::new(r"(?i)^do\s+(\w+)\s*=").unwrap();
    let intent = Regex::new(r"(?i)intent\s*\(\s*(\w+)\s*\)").unwrap();
    let dimat = Regex::new(r"(?i)dimension\s*\(").unwrap();
    let mut m: HashMap<String, Sig> = HashMap::new();
    let mut cur: Option<(String, Sig)> = None;
    let lower_args = |a: &str| -> Vec<String> { split_commas(a).iter().map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect() };
    for raw in src.lines() {
        let l = raw.split('!').next().unwrap_or("").trim();
        if let Some(c) = subr.captures(l) {
            cur = Some((c[1].to_lowercase(), Sig { args: lower_args(c.get(2).map(|x| x.as_str()).unwrap_or("")), ..Default::default() }));
        } else if let Some(c) = func.captures(l) {
            let name = c[2].to_lowercase();
            let res = c.get(4).map(|x| x.as_str().to_lowercase()).unwrap_or_else(|| name.clone());
            let rty = c.get(1).map(|x| rty_of(x.as_str()).to_string()).unwrap_or_default();
            cur = Some((name, Sig { is_fn: true, args: lower_args(&c[3]), res, rty, ..Default::default() }));
        } else if endu.is_match(l) {
            if let Some((n, mut s)) = cur.take() {
                if s.is_fn && s.rty.is_empty() {
                    s.rty = s.vars.get(&s.res).map(|v| v.0.clone()).unwrap_or_else(|| implicit_ty(&s.res).to_string());
                }
                m.insert(n, s);
            }
        } else if let Some((_, s)) = cur.as_mut() {
            if let Some(c) = decl.captures(l) {
                let ty = rty_of(&c[1]).to_string();
                let attrs = c.get(5).map(|x| x.as_str()).unwrap_or("");
                let it = intent.captures(attrs).map(|x| x[1].to_lowercase()).unwrap_or_default();
                let dim_attr = dimat.is_match(attrs);
                for v in split_commas(&c[7]) {
                    let v = v.split('=').next().unwrap_or("").trim().to_string();
                    let base = v.split('(').next().unwrap_or("").trim().to_lowercase();
                    s.vars.insert(base, (ty.clone(), it.clone(), v.contains('(') || dim_attr));
                }
            } else if let Some(c) = assign.captures(l) {
                s.assigned.insert(c[1].to_lowercase());
            } else if let Some(c) = doas.captures(l) {
                s.assigned.insert(c[1].to_lowercase());
            }
        }
    }
    m
}

fn param_kind(sig: &Sig, a: &str) -> PK {
    let (ty, intent, arr) = sig.vars.get(a).cloned().unwrap_or_else(|| (implicit_ty(a).to_string(), String::new(), false));
    if arr {
        PK::Arr(ty)
    } else if ty == "str" {
        PK::Str
    } else if intent == "out" || intent == "inout" || (intent.is_empty() && sig.assigned.contains(a)) {
        PK::Mut(ty)
    } else {
        PK::Val(ty)
    }
}

fn unit_header(name: &str, sig: &Sig) -> String {
    let ps: Vec<String> = sig
        .args
        .iter()
        .map(|a| match param_kind(sig, a) {
            PK::Arr(t) => format!("{a}: &mut [{t}]"),
            PK::Str => format!("{a}: &str"),
            PK::Mut(t) => format!("{a}: &mut {t}"),
            PK::Val(t) => format!("{a}: {t}"),
        })
        .collect();
    let ret = if sig.is_fn { format!(" -> {}", if sig.rty == "str" { "String" } else { &sig.rty }) } else { String::new() };
    format!("fn {name}({}){ret} {{\n", ps.join(", "))
}

/// 型の名前から、変数の型の集合へ登録する。
fn reg_ty(ty: &str, n: &str) {
    let n = n.to_string();
    match ty {
        "i32" => INTS.with(|s| s.borrow_mut().insert(n)),
        "f32" => REALS.with(|s| s.borrow_mut().insert(n)),
        "f64" => DBLS.with(|s| s.borrow_mut().insert(n)),
        "bool" => LOGS.with(|s| s.borrow_mut().insert(n)),
        _ => {
            STRLEN.with(|m| {
                m.borrow_mut().entry(n.clone()).or_insert(usize::MAX);
            });
            STRS.with(|s| s.borrow_mut().insert(n))
        }
    };
}

/// 各単位の先頭で、変数の集合を空にして、関数の名前(型つき)を入れ直す。
fn reset_sets() {
    STRDIM.with(|d| d.borrow_mut().clear());
    for f in [&INTS, &DBLS, &ARRS, &LOGS, &REALS, &STRS, &MUTREF, &STRARR] {
        f.with(|s| s.borrow_mut().clear());
    }
    STRLEN.with(|m| m.borrow_mut().clear());
    let fns: Vec<(String, String)> = SIGS.with(|g| g.borrow().iter().filter(|(_, s)| s.is_fn).map(|(n, s)| (n.clone(), s.rty.clone())).collect());
    for (n, t) in fns {
        reg_ty(&t, &n);
    }
}

/// 呼び出しの実引数を、仮引数の種類に合わせて書き換える(配列は &mut、書き換わる値は &mut、値渡しは型を合わせる)。
fn rewrite_args(sig: &Sig, args: &[String]) -> Vec<String> {
    args.iter()
        .enumerate()
        .map(|(i, a)| {
            let a = a.trim().to_string();
            match sig.args.get(i).map(|p| param_kind(sig, p)) {
                Some(PK::Arr(_)) => format!("&mut {a}"),
                Some(PK::Str) => {
                    if a.starts_with('\'') || a.starts_with('"') {
                        rust_lit(&a)
                    } else {
                        format!("&({a})")
                    }
                }
                Some(PK::Mut(_)) => format!("&mut {a}"),
                Some(PK::Val(t)) => {
                    if t == "bool" {
                        a
                    } else {
                        format!("(({a}) as {t})")
                    }
                }
                None => a,
            }
        })
        .collect()
}

/// 式の中の関数呼び出し `f(a, b)` の実引数を書き換える。
fn wrap_calls(s: &str) -> String {
    let fns: Vec<(String, Sig)> = SIGS.with(|g| g.borrow().iter().filter(|(_, s)| s.is_fn).map(|(n, s)| (n.clone(), s.clone())).collect());
    let mut s = s.to_string();
    for (n, sig) in fns {
        let re = Regex::new(&format!(r"(?i)\b{}\s*\(", regex::escape(&n))).unwrap();
        let mut from = 0;
        while let Some(m) = re.find_at(&s, from) {
            let open = m.end() - 1;
            let b = s.as_bytes();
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
            let inner = s[open + 1..j].to_string();
            let args = rewrite_args(&sig, &split_commas(&inner));
            let rep = format!("{n}({})", args.join(", "));
            let start = m.start();
            s.replace_range(start..=j, &rep);
            from = start + rep.len();
        }
    }
    s
}

/// Fortran の文字列リテラル('..' または "..")を Rust の文字列リテラルへ。
fn rust_lit(q: &str) -> String {
    let q = q.trim();
    let qc = q.chars().next().unwrap_or('\'');
    let inner = if q.len() >= 2 { &q[1..q.len() - 1] } else { "" };
    let inner = inner.replace(&format!("{qc}{qc}"), &qc.to_string());
    format!("{:?}", inner)
}

/// 深さ 0(括弧と引用符の外)で区切る。
fn split_top(e: &str, sep: &str) -> Vec<String> {
    let b: Vec<char> = e.chars().collect();
    let sp: Vec<char> = sep.chars().collect();
    let (mut v, mut cur, mut d, mut q, mut i) = (vec![], String::new(), 0i32, None::<char>, 0usize);
    while i < b.len() {
        let c = b[i];
        if let Some(qc) = q {
            cur.push(c);
            if c == qc {
                q = None;
            }
            i += 1;
            continue;
        }
        if c == '\'' || c == '"' {
            q = Some(c);
            cur.push(c);
            i += 1;
            continue;
        }
        if c == '(' {
            d += 1
        } else if c == ')' {
            d -= 1
        }
        if d == 0 && b[i..].starts_with(&sp) {
            v.push(std::mem::take(&mut cur));
            i += sp.len();
            continue;
        }
        cur.push(c);
        i += 1;
    }
    v.push(cur);
    v
}

fn is_strname(n: &str) -> bool {
    STRS.with(|s| s.borrow().contains(n))
}

/// 文字列の式か(引用符のリテラル、または character 変数を含む。len(...) などの整数を返す関数は除く)。
fn is_str_expr(e: &str) -> bool {
    let t = Regex::new(r"(?i)\b(len_trim|len|index|ichar)\s*\((?:[^()]|\([^()]*\))*\)").unwrap().replace_all(e, "0").to_string();
    t.contains('\'') || t.contains('"') || Regex::new(r"[A-Za-z_]\w*").unwrap().find_iter(&t).any(|m| is_strname(m.as_str()))
}

/// 文字列の式 → String を返す Rust の式。`//` は format! で連結する。
fn sx(e: &str) -> String {
    let parts = split_top(e, "//");
    let trimre = Regex::new(r"(?i)^trim\s*\((.*)\)$").unwrap();
    let subre = Regex::new(r"^(\w+)\s*\(([^()]*):([^()]*)\)$").unwrap();
    let one = |p: &str| -> String {
        let p = p.trim();
        if p.starts_with('\'') || p.starts_with('"') {
            return rust_lit(p);
        }
        if let Some(c) = Regex::new(r"^(\w+)\s*\(([^():]*)\)$").unwrap().captures(p).filter(|c| STRARR.with(|a| a.borrow().contains(&c[1]))) {
            return format!("{}[({}) as usize].clone()", &c[1], sidx(&c[1], c[2].trim()));
        }
        if let Some(c) = trimre.captures(p) {
            return format!("__trim(&({}))", sx(&c[1]));
        }
        if let Some(c) = subre.captures(p) {
            if is_strname(&c[1]) {
                let (a, b) = (c[2].trim(), c[3].trim());
                let a = if a.is_empty() { "1".to_string() } else { ops(a) };
                let b = if b.is_empty() { format!("({}.len() as i32)", &c[1]) } else { ops(b) };
                return format!("__sub(&{}, {a}, {b})", &c[1]);
            }
        }
        wrap_calls(p)
    };
    if parts.len() == 1 {
        format!("({}).to_string()", one(&parts[0]))
    } else {
        format!("format!(\"{}\", {})", "{}".repeat(parts.len()), parts.iter().map(|p| one(p)).collect::<Vec<_>>().join(", "))
    }
}

const STRH: &str = r#"
fn __pad(s: &str, n: usize) -> String { let mut t: String = s.chars().take(n).collect(); while t.chars().count() < n { t.push(' '); } t }
fn __trim(s: &str) -> String { s.trim_end_matches(' ').to_string() }
fn __sub(s: &str, a: i32, b: i32) -> String { s.chars().skip((a.max(1) - 1) as usize).take((b - a + 1).max(0) as usize).collect() }
fn __seq<A: AsRef<str>, B: AsRef<str>>(a: A, b: B) -> bool { a.as_ref().trim_end_matches(' ') == b.as_ref().trim_end_matches(' ') }
"#;

const FMTH: &str = r#"
fn __fi(v: i64, w: usize, m: usize) -> String {
    let mut s = v.unsigned_abs().to_string();
    while s.len() < m { s.insert(0, '0'); }
    if v < 0 { s.insert(0, '-'); }
    if w == 0 { s } else if s.len() > w { "*".repeat(w) } else { format!("{:>w$}", s, w = w) }
}
fn __fw(mut s: String, w: usize) -> String {
    if w == 0 { return s; }
    if s.len() > w { s = s.replacen("0.", ".", 1); }
    if s.len() > w { "*".repeat(w) } else { format!("{:>w$}", s, w = w) }
}
fn __ff(x: f64, w: usize, d: usize) -> String {
    let mut s = format!("{:.*}", d, x);
    if d == 0 { s.push('.'); }
    __fw(s, w)
}
fn __fe(x: f64, w: usize, d: usize) -> String {
    let (digits, e) = if x == 0.0 { ("0".repeat(d.max(1)), 0i32) } else {
        let t = format!("{:.*e}", d.max(1) - 1, x.abs());
        let (m, ex) = t.split_once('e').unwrap();
        (m.replace('.', ""), ex.parse::<i32>().unwrap() + 1)
    };
    let s = format!("{}0.{}E{}{:02}", if x < 0.0 { "-" } else { "" }, digits, if e < 0 { '-' } else { '+' }, e.abs());
    __fw(s, w)
}
fn __fa(s: &str, w: usize) -> String {
    let n = s.chars().count();
    if w == 0 || w == n { s.to_string() } else if w > n { format!("{:>w$}", s, w = w) } else { s.chars().take(w).collect() }
}
fn __fl(b: bool, w: usize) -> String { format!("{:>w$}", if b { "T" } else { "F" }, w = w.max(1)) }
"#;

/// 書式の編集記述子。
#[derive(Clone, Debug)]
enum Fd {
    Lit(String),
    I(usize, usize),
    F(usize, usize),
    E(usize, usize),
    A(usize),
    L(usize),
    X(usize),
    Nl,
}

fn parse_fmt(f: &str) -> Result<(Vec<Fd>, usize), String> {
    let ch: Vec<char> = f.trim().chars().collect();
    if ch.first() != Some(&'(') || ch.last() != Some(&')') {
        return Err(format!("書式が ( ) で囲まれていません: {f}"));
    }
    let mut pos = 1;
    parse_list(&ch, &mut pos, true)
}

fn fmt_num(ch: &[char], pos: &mut usize) -> Option<usize> {
    let st = *pos;
    while *pos < ch.len() && ch[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if st == *pos {
        None
    } else {
        ch[st..*pos].iter().collect::<String>().parse().ok()
    }
}

fn parse_list(ch: &[char], pos: &mut usize, top: bool) -> Result<(Vec<Fd>, usize), String> {
    let mut out: Vec<Fd> = vec![];
    let mut rev = 0;
    loop {
        while *pos < ch.len() && (ch[*pos] == ',' || ch[*pos].is_whitespace()) {
            *pos += 1;
        }
        if *pos >= ch.len() {
            return Err("括弧が閉じていません".into());
        }
        let c = ch[*pos];
        if c == ')' {
            *pos += 1;
            return Ok((out, rev));
        }
        if c == '\'' || c == '"' {
            *pos += 1;
            let mut s = String::new();
            loop {
                if *pos >= ch.len() {
                    return Err("引用符が閉じていません".into());
                }
                if ch[*pos] == c {
                    if ch.get(*pos + 1) == Some(&c) {
                        s.push(c);
                        *pos += 2;
                        continue;
                    }
                    *pos += 1;
                    break;
                }
                s.push(ch[*pos]);
                *pos += 1;
            }
            out.push(Fd::Lit(s));
            continue;
        }
        if c == '/' {
            *pos += 1;
            out.push(Fd::Nl);
            continue;
        }
        let rep = fmt_num(ch, pos);
        if *pos < ch.len() && ch[*pos] == '(' {
            *pos += 1;
            let (g, _) = parse_list(ch, pos, false)?;
            if top {
                rev = out.len();
            }
            for _ in 0..rep.unwrap_or(1) {
                out.extend(g.clone());
            }
            continue;
        }
        if *pos >= ch.len() || !ch[*pos].is_ascii_alphabetic() {
            return Err(format!("書式の記述子がわかりません: {}", ch.iter().collect::<String>()));
        }
        let letter = ch[*pos].to_ascii_uppercase();
        *pos += 1;
        if letter == 'X' {
            out.push(Fd::X(rep.unwrap_or(1)));
            continue;
        }
        let w = fmt_num(ch, pos);
        let d = if *pos < ch.len() && ch[*pos] == '.' {
            *pos += 1;
            fmt_num(ch, pos)
        } else {
            None
        };
        let (w, d) = (w.unwrap_or(0), d.unwrap_or(0));
        let one = match letter {
            'I' => Fd::I(w, d),
            'F' => Fd::F(w, d),
            'E' | 'D' => Fd::E(w, d),
            'A' => Fd::A(w),
            'L' => Fd::L(w),
            _ => return Err(format!("未対応の記述子 {letter}")),
        };
        for _ in 0..rep.unwrap_or(1) {
            out.push(one.clone());
        }
    }
}

/// 書式と項目から、出力を作る Rust のコードを展開して作る(項目が余れば書式の最後の括弧の頭に戻る)。
fn emit_fmt(fd: &[Fd], rev: usize, items: &[String]) -> Result<String, String> {
    let n = items.len();
    let (mut used, mut start, mut guard) = (0usize, 0usize, 0);
    let mut code = String::from("{ let mut __o = String::new(); ");
    'outer: loop {
        for d in &fd[start..] {
            match d {
                Fd::Lit(s) => code += &format!("__o.push_str({:?}); ", s),
                Fd::X(k) => code += &format!("__o.push_str(&\" \".repeat({k})); "),
                Fd::Nl => code += "__o.push('\\n'); ",
                _ => {
                    if used >= n {
                        break 'outer;
                    }
                    let e = &items[used];
                    used += 1;
                    let call = match d {
                        Fd::I(w, m) => format!("__fi(({e}) as i64, {w}, {m})"),
                        Fd::F(w, dd) => format!("__ff(({e}) as f64, {w}, {dd})"),
                        Fd::E(w, dd) => format!("__fe(({e}) as f64, {w}, {dd})"),
                        Fd::A(w) => format!("__fa(&({e}), {w})"),
                        Fd::L(w) => format!("__fl({e}, {w})"),
                        _ => unreachable!(),
                    };
                    code += &format!("__o.push_str(&{call}); ");
                }
            }
        }
        if used >= n {
            break;
        }
        guard += 1;
        if guard > 1000 || !fd[start..].iter().any(|d| !matches!(d, Fd::Lit(_) | Fd::X(_) | Fd::Nl)) {
            return Err("書式に項目を受ける記述子がありません".into());
        }
        code += "__o.push('\\n'); ";
        start = rev;
    }
    code += "println!(\"{}\", __o); }";
    Ok(code)
}

/// 1 行の `if (条件) 文` を、`if (条件) then` / 文 / `end if` の 3 行に広げる(exit・cycle は別の分岐が受ける)。
fn expand_oneline_if(src: &str) -> String {
    let mut out = String::new();
    for raw in src.lines() {
        let code = raw.split('!').next().unwrap_or("");
        let t = code.trim();
        let lower = t.to_lowercase();
        if lower.starts_with("if") && t[2..].trim_start().starts_with('(') {
            let open = t.find('(').unwrap();
            let (mut d, mut close) = (0i32, None);
            for (k, ch) in t.char_indices().skip_while(|(k, _)| *k < open) {
                if ch == '(' {
                    d += 1;
                } else if ch == ')' {
                    d -= 1;
                    if d == 0 {
                        close = Some(k);
                        break;
                    }
                }
            }
            if let Some(cl) = close {
                let rest = t[cl + 1..].trim();
                let rl = rest.to_lowercase();
                if !rest.is_empty() && rl != "then" && rl != "exit" && rl != "cycle" {
                    out.push_str(&format!("{} then\n{}\nend if\n", &t[..=cl].to_string().trim_end(), rest));
                    continue;
                }
            }
        }
        out.push_str(raw);
        out.push('\n');
    }
    out
}

/// `select case` を if / else if の連なりに書き換える(整数の値・範囲 a:b・a:・:b・複数 a,b・default に対応)。
fn expand_select_case(src: &str) -> String {
    let sel = regex::Regex::new(r"(?i)^select\s+case\s*\((.*)\)$").unwrap();
    let case = regex::Regex::new(r"(?i)^case\s*(?:\((.*)\)|default)$").unwrap();
    let mut out = String::new();
    let mut stack: Vec<(String, bool)> = vec![]; // (式, 最初の case を出したか)
    for raw in src.lines() {
        let t = raw.split('!').next().unwrap_or("").trim();
        if let Some(c) = sel.captures(t) {
            stack.push((c[1].trim().to_string(), false));
            continue;
        }
        if t.eq_ignore_ascii_case("end select") && !stack.is_empty() {
            let (_, started) = stack.pop().unwrap();
            if started {
                out.push_str("end if\n");
            }
            continue;
        }
        if let (Some(c), Some((e, started))) = (case.captures(t), stack.last_mut()) {
            let lead = if *started { "else " } else { "" };
            if let Some(list) = c.get(1) {
                let conds: Vec<String> = list
                    .as_str()
                    .split(',')
                    .map(|p| {
                        let p = p.trim();
                        match p.split_once(':') {
                            Some((a, b)) if a.trim().is_empty() => format!("({e} <= {})", b.trim()),
                            Some((a, b)) if b.trim().is_empty() => format!("({e} >= {})", a.trim()),
                            Some((a, b)) => format!("({e} >= {} .and. {e} <= {})", a.trim(), b.trim()),
                            None => format!("({e} == {p})"),
                        }
                    })
                    .collect();
                out.push_str(&format!("{lead}if ({}) then\n", conds.join(" .or. ")));
            } else if *started {
                out.push_str("else\n");
            } else {
                out.push_str("if (.true.) then\n");
            }
            *started = true;
            continue;
        }
        out.push_str(raw);
        out.push('\n');
    }
    out
}

/// 2次元の文字配列 g(i,j) は1次元へ平らにする: i + j*(行数+1)。1次元ならそのまま。
fn sidx(name: &str, idx: &str) -> String {
    match (STRDIM.with(|d| d.borrow().get(name).copied()), idx.split_once(',')) {
        (Some(w), Some((a, b))) => format!("{} + ({}) * {w}", ops(a.trim()), ops(b.trim())),
        _ => ops(idx),
    }
}

/// where (cond) / x = v1 / elsewhere / x = v2 / end where を1行へ畳む(マスクは要素ごとに1回だけ評価)。
pub fn expand_where_block(src: &str) -> String {
    let re = regex::Regex::new(r"(?ims)^([ \t]*)where\s*(\([^\r\n]*\))[ \t]*\r?\n(.*?)^[ \t]*end\s*where[ \t]*\r?$").unwrap();
    let else_re = regex::Regex::new(r"(?i)^else\s*where$").unwrap();
    let assign = regex::Regex::new(r"^([A-Za-z_]\w*)\s*=\s*[^=].*$").unwrap();
    re.replace_all(src, |c: &regex::Captures| {
        // 各文を1行の where に分ける。条件の配列を書き換える形は評価順が変わるので対象外
        let (mut then, mut els, mut in_else) = (Vec::new(), Vec::new(), false);
        for t in c[3].lines().map(str::trim).filter(|t| !t.is_empty() && !t.starts_with('!')) {
            if else_re.is_match(t) && !in_else {
                in_else = true;
                continue;
            }
            let Some(a) = assign.captures(t) else { return c[0].to_string() };
            let item = (a[1].to_string(), t.to_string());
            if in_else { els.push(item) } else { then.push(item) }
        }
        let in_cond = |n: &str| regex::Regex::new(&format!(r"(?i)\b{n}\b")).unwrap().is_match(&c[2]);
        let single = then.len() == 1 && els.len() <= 1;
        if then.is_empty()
            || (!single && then.iter().chain(&els).any(|(n, _)| in_cond(n)))
            || els.iter().any(|(n, _)| !then.iter().any(|(m, _)| m == n))
        {
            return c[0].to_string();
        }
        then.iter()
            .map(|(n, s)| {
                let e = els.iter().find(|(m, _)| m == n).map_or(String::new(), |(_, s)| format!(" elsewhere {s}"));
                format!("{}where {} {s}{e}", &c[1], &c[2])
            })
            .collect::<Vec<_>>()
            .join("\n")
    })
    .into_owned()
}
