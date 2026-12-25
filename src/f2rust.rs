//! `pl2pl f2rust`: とても単純な Fortran(program、integer / real、do、if、print *)を Rust へ書き換える最初の一歩。
//! わからない行は黙って捨てず `// TODO(f2rust): 元の行` として残し、レポートにも載せる。
//! 2 次元以上の配列・subroutine/function・module・書式付き出力は未対応(TODO のまま)。
//! `print *` は gfortran に合わせる(各項目の前に空白 1 個、整数は幅 11、real は有効 9 桁・double は 17 桁の G 形式)。
use regex::Regex;

include!("f2rust_ext.rs");

thread_local! { static INTS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static DBLS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static ARR3: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static ARR2: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static ARRS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static LOGS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }
thread_local! { static REALS: std::cell::RefCell<std::collections::HashSet<String>> = Default::default(); }

/// 配列の添字 `a(i)` を `a[(i) as usize]` に直す(`mod(a(i), 2)` のように関数の引数の中も再帰で処理する)。
fn index_arrays(s: &str) -> String {
    let ar = crate::util::rxc(r"\b([A-Za-z_]\w*)\(((?:[^()]|\([^()]*\))*)\)").unwrap();
    ar.replace_all(s, |c: &regex::Captures| {
        let inner = if c[2].contains('(') {
            index_arrays(&c[2])
        } else {
            c[2].to_string()
        };
        if ARRS.with(|a| a.borrow().contains(&c[1])) {
            format!(
                "{}{}",
                &c[1],
                inner
                    .split(',')
                    .map(|x| format!("[({}) as usize]", x.trim()))
                    .collect::<String>()
            )
        } else if inner != c[2] {
            format!("{}({})", &c[1], inner)
        } else {
            c[0].to_string()
        }
    })
    .to_string()
}

/// 単精度(real)だけの式か。gfortran の `print *` は real を有効数字 9 桁、double を 17 桁で出す。
fn is_real_expr(e: &str) -> bool {
    let ids: Vec<String> = crate::util::rxc(r"[A-Za-z_]\w*")
        .unwrap()
        .find_iter(e)
        .map(|m| m.as_str().to_string())
        .collect();
    // 組み込み関数名(sqrt など)は型を持たないので無視する。real(...) は単精度の実数の印にする。
    const FUNCS: &[&str] = &[
        "sqrt", "sin", "cos", "exp", "log", "abs", "max", "min", "mod", "real", "int",
    ];
    if ids.iter().any(|i| i.eq_ignore_ascii_case("size")) {
        return false; // size(...) は整数
    }
    let vars: Vec<&String> = ids
        .iter()
        .filter(|i| !FUNCS.contains(&i.to_lowercase().as_str()))
        .collect();
    let real_mark = ids
        .iter()
        .any(|i| i.eq_ignore_ascii_case("real") || i.eq_ignore_ascii_case("sqrt"));
    (vars.iter().any(|i| REALS.with(|s| s.borrow().contains(*i)))
        || (real_mark && !vars.is_empty()))
        && vars.iter().all(|i| {
            REALS.with(|s| s.borrow().contains(*i)) || INTS.with(|s| s.borrow().contains(*i))
        })
}

/// gfortran の list-directed 出力(G 形式)を再現する補助関数。生成する Rust に入れる。
// Fortran の組み込み関数(mod・abs・max・min・sqrt)。整数と実数の両方で使えるよう総称関数にする。
const INTR: &str = r#"
fn __mod<T: std::ops::Rem<Output = T>>(a: T, b: T) -> T { a % b }
fn __abs<T: PartialOrd + std::ops::Neg<Output = T> + Default + Copy>(x: T) -> T { if x < T::default() { -x } else { x } }
fn __max<T: PartialOrd>(a: T, b: T) -> T { if a > b { a } else { b } }
fn __min<T: PartialOrd>(a: T, b: T) -> T { if a < b { a } else { b } }
trait __Fl: Copy { fn __f(self, k: u8) -> Self; }
impl __Fl for f32 { fn __f(self, k: u8) -> f32 { match k { 0 => self.sqrt(), 1 => self.sin(), 2 => self.cos(), 3 => self.exp(), _ => self.ln() } } }
impl __Fl for f64 { fn __f(self, k: u8) -> f64 { match k { 0 => self.sqrt(), 1 => self.sin(), 2 => self.cos(), 3 => self.exp(), _ => self.ln() } } }
fn __sqrt<T: __Fl>(x: T) -> T { x.__f(0) }
fn __sin<T: __Fl>(x: T) -> T { x.__f(1) }
fn __cos<T: __Fl>(x: T) -> T { x.__f(2) }
fn __exp<T: __Fl>(x: T) -> T { x.__f(3) }
fn __log<T: __Fl>(x: T) -> T { x.__f(4) }
fn __int<T: Into<f64>>(x: T) -> i32 { x.into() as i32 }
fn __real<T: Into<f64>>(x: T) -> f32 { x.into() as f32 }
"#;

const FR: &str = r#"
fn __fr(x: f64, d: i32) -> String {
    let (w, t, ed) = if d == 9 { (16usize, 4usize, 2usize) } else { (25, 5, 3) };
    let a = x.abs();
    if a != 0.0 && (a < 0.1 || a >= 10f64.powi(d)) {
        let s = format!("{:.*E}", (d - 1) as usize, x);
        let (m, e) = s.split_once('E').unwrap();
        let e: i32 = e.parse().unwrap();
        let body = format!("{m}E{}{:0ed$}", if e < 0 { '-' } else { '+' }, e.abs(), ed = ed);
        format!("{:>w$}", body, w = w)
    } else {
        let ip = if a == 0.0 { 1 } else { a.log10().floor() as i32 + 1 };
        let body = format!("{:.*}", (d - ip).max(0) as usize, x);
        format!("{:>w$}{}", body, " ".repeat(t), w = w - t)
    }
}
"#;

/// 整数だけの式か(変数が integer と宣言済み、または整数リテラル)。gfortran の `print *` は整数を幅 11 で出す。
fn is_int_expr(e: &str) -> bool {
    if crate::util::rxc(r"(?i)^\s*size\s*\([^()]*\)\s*$")
        .unwrap()
        .is_match(e)
    {
        return true; // size(a) / size(a, n) は配列の型によらず整数
    }
    let ids: Vec<String> = crate::util::rxc(r"[A-Za-z_]\w*")
        .unwrap()
        .find_iter(e)
        .map(|m| m.as_str().to_string())
        .collect();
    // mod・abs・max・min は引数が整数なら整数、int は常に整数を返すので名前を除いて判定する。
    let ids: Vec<String> = ids
        .into_iter()
        .filter(|i| {
            ![
                "mod", "abs", "max", "min", "int", "len", "len_trim", "sum", "maxval", "minval",
                "size", "count", "merge", "maxloc", "minloc",
            ]
            .contains(&i.to_lowercase().as_str())
                && !is_strname(i)
        })
        .collect();
    !e.contains('.') && INTS.with(|s| ids.iter().all(|i| s.borrow().contains(i)))
}

pub(crate) fn ops(e: &str) -> String {
    let mut s = e.to_string();
    s = crate::util::rxc(r"(?i)\ballocated\s*\(\s*(\w+)\s*\)")
        .unwrap()
        .replace_all(&s, "(!$1.is_empty())")
        .to_string();
    s = crate::util::rxc(r"(?i)\bmerge\s*\(((?:[^()]|\([^()]*\))*)\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            let p = split_commas(&c[1]);
            if p.len() == 3 {
                format!(
                    "(if {} {{ {} }} else {{ {} }})",
                    ops(p[2].trim()),
                    ops(p[0].trim()),
                    ops(p[1].trim())
                )
            } else {
                c[0].to_string()
            }
        })
        .to_string();
    for (nm, op) in [("maxloc", ">"), ("minloc", "<")] {
        s = crate::util::rxc(&format!(r"(?i)\b{nm}\s*\(\s*(\w+)\s*(?:,\s*1\s*)?\)")).unwrap().replace_all(&s, |c: &regex::Captures| format!("((({a}[1..].iter().enumerate().fold((0usize, &{a}[1]), |b, (i, x)| if x {op} b.1 {{ (i, x) }} else {{ b }}).0) + 1) as i32)", a = &c[1])).to_string();
    }
    if s.contains('\'') || s.contains('"') || STRS.with(|x| !x.borrow().is_empty()) {
        // 文字列の比較 `a == 'abc'` → __seq(a, "abc")。長さの違いは空白埋めとして比較する。
        let opnd = r#"(?:'(?:[^']|'')*'|"[^"]*"|\b[A-Za-z_]\w*\b(?:\s*\([^()]*:[^()]*\))?)"#;
        let cmp =
            crate::util::rxc(&format!(r"(?i)({opnd})\s*(==|/=|\.eq\.|\.ne\.)\s*({opnd})")).unwrap();
        let isop = |x: &str| {
            x.starts_with('\'')
                || x.starts_with('"')
                || is_strname(x.split('(').next().unwrap_or("").trim())
        };
        let conv = |x: &str| -> String {
            let x = x.trim();
            if x.starts_with('\'') || x.starts_with('"') {
                rust_lit(x)
            } else if x.contains('(') {
                sx(x)
            } else {
                format!("{x}.as_str()")
            }
        };
        s = cmp
            .replace_all(&s, |c: &regex::Captures| {
                if isop(&c[1]) || isop(&c[3]) {
                    let neg = c[2] == *"/=" || c[2].eq_ignore_ascii_case(".ne.");
                    format!(
                        "{}__seq({}, {})",
                        if neg { "!" } else { "" },
                        conv(&c[1]),
                        conv(&c[3])
                    )
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        // 文字列配列の要素: len(a(i)) / len_trim(a(i))
        s = crate::util::rxc(r"(?i)\blen_trim\s*\(\s*(\w+)\s*\(([^()]*)\)\s*\)")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if STRARR.with(|a| a.borrow().contains(&c[1])) {
                    format!(
                        "({}[({}) as usize].trim_end_matches(' ').len() as i32)",
                        &c[1], &c[2]
                    )
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        s = crate::util::rxc(r"(?i)\blen\s*\(\s*(\w+)\s*\(([^()]*)\)\s*\)")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if STRARR.with(|a| a.borrow().contains(&c[1])) {
                    format!("({}[({}) as usize].len() as i32)", &c[1], &c[2])
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        // len_trim(s) / len(s)
        s = crate::util::rxc(r"(?i)\blen_trim\s*\(\s*(\w+)\s*\)")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if is_strname(&c[1]) {
                    format!("({}.trim_end_matches(' ').len() as i32)", &c[1])
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        s = crate::util::rxc(r"(?i)\blen\s*\(\s*(\w+)\s*\)")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if is_strname(&c[1]) {
                    format!("({}.len() as i32)", &c[1])
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
    }
    let mut s = crate::util::rxc(r"\b(\d+\.?\d*)[dD]([+-]?\d+)\b")
        .unwrap()
        .replace_all(&s, "${1}e${2}")
        .to_string();
    s = crate::util::rxc(r"(?i)\b(mod|abs|max|min|sqrt|sin|cos|exp|log|int|real)\s*\(")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            format!("__{}(", c[1].to_lowercase())
        })
        .to_string();
    // 実数と整数が混ざった式: Fortran は整数を実数へ自動で変換するので、整数の変数に `as f32/f64` を付ける。
    let idre = crate::util::rxc(r"\b[A-Za-z_]\w*\b").unwrap();
    let ids: Vec<String> = idre.find_iter(&s).map(|m| m.as_str().to_string()).collect();
    let has_r = ids.iter().any(|i| REALS.with(|r| r.borrow().contains(i)));
    let has_d = ids.iter().any(|i| DBLS.with(|r| r.borrow().contains(i)));
    if has_r || has_d {
        let t = if has_d { "f64" } else { "f32" };
        // 整数だけの括弧 `(i / 2)` は Fortran と同じく整数で計算してから実数にするので、先に退避する。
        // 括弧のない項の先頭の整数だけの割り算(例 `i / 2 * x`): Fortran は左から計算するので整数で割る。
        let head = crate::util::rxc(r"(^\s*|=\s*|[+\-]\s*)((?:[A-Za-z_]\w*|\d+(?:\.\d*)?(?:[eE][+-]?\d+)?)(?:\s*[*/]\s*(?:[A-Za-z_]\w*|\d+(?:\.\d*)?(?:[eE][+-]?\d+)?))*\s*/\s*(?:[A-Za-z_]\w*|\d+(?:\.\d*)?(?:[eE][+-]?\d+)?))").unwrap();
        let mut saved: Vec<String> = vec![];
        s = head
            .replace_all(&s, |c: &regex::Captures| {
                if is_int_expr(&c[2])
                    && !c[2]
                        .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                        .any(|w| ARRS.with(|a| a.borrow().contains(w)))
                {
                    saved.push(format!("(({}) as {t})", &c[2]));
                    format!("{}__keep{}__", &c[1], saved.len() - 1)
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        let grp = crate::util::rxc(r"(^|[^\w\s]|\s)\(([^()]*)\)").unwrap();
        s = grp
            .replace_all(&s, |c: &regex::Captures| {
                if c[2].contains('/') && is_int_expr(&c[2]) {
                    saved.push(format!("(({}) as {t})", &c[2]));
                    format!("{}__keep{}__", &c[1], saved.len() - 1)
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        let v = crate::util::rxc(r"\b([A-Za-z_]\w*)\b(\s*\()?").unwrap();
        s = v
            .replace_all(&s, |c: &regex::Captures| {
                if c.get(2).is_none()
                    && (INTS.with(|n| n.borrow().contains(&c[1]))
                        || (t == "f64" && REALS.with(|n| n.borrow().contains(&c[1]))))
                    && !ARRS.with(|a| a.borrow().contains(&c[1]))
                {
                    format!("({} as {t})", &c[1])
                } else {
                    c[0].to_string()
                }
            })
            .to_string();
        // 整数リテラルも実数に(ただし `**` の指数と配列の添字の中はそのまま)。
        let lit =
            crate::util::rxc(r"(\*\*\s*|[A-Za-z_]\w*\s*\()?\b(\d+(?:\.\d*)?(?:[eE][+-]?\d+)?)")
                .unwrap();
        s = lit
            .replace_all(&s, |c: &regex::Captures| {
                if c.get(1).is_some() || c[2].contains(['.', 'e', 'E']) {
                    c[0].to_string()
                } else {
                    format!("{}.0", &c[2])
                }
            })
            .to_string();
        for (k, v) in saved.iter().enumerate() {
            s = s.replace(&format!("__keep{k}__"), v);
        }
    }
    // 1 次元配列の要素 `a(i)` → `a[(i) as usize]`(配列は 0..=N を確保し、Fortran の 1 始まりの添字をそのまま使う)。
    // size(a) / size(a, 1) / size(a, 2)(確保は 0..=N なので長さ-1)。
    s = crate::util::rxc(r"(?i)\bsize\s*\(\s*([A-Za-z_]\w*)\s*(?:,\s*([123])(?:\.0+)?\s*)?\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if !ARRS.with(|a| a.borrow().contains(&c[1])) {
                return c[0].to_string();
            }
            let a = &c[1];
            match c.get(2).map(|m| m.as_str()) {
                Some("3") if ARR3.with(|x| x.borrow().contains(a)) => {
                    format!("(({a}[0][0].len() - 1) as i32)")
                }
                None if ARR3.with(|x| x.borrow().contains(a)) => format!(
                    "((({a}.len() - 1) * ({a}[0].len() - 1) * ({a}[0][0].len() - 1)) as i32)"
                ),
                Some("2") => format!("(({a}[0].len() - 1) as i32)"),
                None if ARR2.with(|x| x.borrow().contains(a)) => {
                    format!("((({a}.len() - 1) * ({a}[0].len() - 1)) as i32)")
                }
                _ => format!("(({a}.len() - 1) as i32)"),
            }
        })
        .to_string();
    // any / all / count(a 比較 値): 全要素(1..=N)に条件を当てる。
    s = crate::util::rxc(
        r"(?i)\b(any|all|count)\s*\(\s*([A-Za-z_]\w*)\s*(>=|<=|==|/=|>|<)\s*([^()]+?)\s*\)",
    )
    .unwrap()
    .replace_all(&s, |c: &regex::Captures| {
        if !ARRS.with(|a| a.borrow().contains(&c[2])) {
            return c[0].to_string();
        }
        let op = if &c[3] == "/=" { "!=" } else { &c[3] };
        let a = &c[2];
        let cond = format!("|v| *v {op} ({})", &c[4]);
        match c[1].to_lowercase().as_str() {
            "any" => format!("{a}[1..].iter().any({cond})"),
            "all" => format!("{a}[1..].iter().all({cond})"),
            _ => format!(
                "({a}[1..].iter().filter(|v| **v {op} ({})).count() as i32)",
                &c[4]
            ),
        }
    })
    .to_string();
    // 部分範囲の縮約 sum / maxval / minval(a(lo:hi))。
    s = crate::util::rxc(r"(?i)\b(sum|maxval|minval)\s*\(\s*([A-Za-z_]\w*)\s*\(\s*([^():,]+?)\s*:\s*([^():,]+?)\s*\)\s*\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if !ARRS.with(|a| a.borrow().contains(&c[2])) {
                return c[0].to_string();
            }
            let a = &c[2];
            let sl = format!("{a}[({}) as usize..=({}) as usize]", &c[3], &c[4]);
            let z = if INTS.with(|s| s.borrow().contains(a)) { "0i32" } else if REALS.with(|s| s.borrow().contains(a)) { "0f32" } else { "0f64" };
            match c[1].to_lowercase().as_str() {
                "sum" => format!("{sl}.iter().fold({z}, |x, y| x + *y)"),
                "maxval" => format!("{sl}.iter().fold({sl}[0], |x, y| if *y > x {{ *y }} else {{ x }})"),
                _ => format!("{sl}.iter().fold({sl}[0], |x, y| if *y < x {{ *y }} else {{ x }})"),
            }
        })
        .to_string();
    // count(a > x): 1次元配列で条件を満たす要素の数
    s = crate::util::rxc(r"(?i)\bcount\s*\(\s*([A-Za-z_]\w*)\s*(>=|<=|==|/=|>|<)\s*([^()]+?)\s*\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if !ARRS.with(|a| a.borrow().contains(&c[1]))
                || ARR2.with(|a| a.borrow().contains(&c[1]))
                || ARR3.with(|a| a.borrow().contains(&c[1]))
            {
                return c[0].to_string();
            }
            let op = if &c[2] == "/=" { "!=" } else { &c[2] };
            format!(
                "({}[1..].iter().filter(|__v| **__v {} {}).count() as i32)",
                &c[1], op, &c[3]
            )
        })
        .to_string();
    // 配列全体の縮約 sum / maxval / minval(要素は 1..=N。0 番は未使用)。
    s = crate::util::rxc(r"(?i)\b(sum|maxval|minval)\s*\(\s*([A-Za-z_]\w*)\s*\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if !ARRS.with(|a| a.borrow().contains(&c[2])) {
                return c[0].to_string();
            }
            let a = &c[2];
            let z = if INTS.with(|s| s.borrow().contains(a)) {
                "0i32"
            } else if REALS.with(|s| s.borrow().contains(a)) {
                "0f32"
            } else {
                "0f64"
            };
            if ARR3.with(|s| s.borrow().contains(a)) {
                let it = format!(
                    "{a}[1..].iter().flat_map(|p| p[1..].iter()).flat_map(|r| r[1..].iter())"
                );
                return match c[1].to_lowercase().as_str() {
                    "sum" => format!("{it}.fold({z}, |x, y| x + *y)"),
                    "maxval" => {
                        format!("{it}.fold({a}[1][1][1], |x, y| if *y > x {{ *y }} else {{ x }})")
                    }
                    _ => format!("{it}.fold({a}[1][1][1], |x, y| if *y < x {{ *y }} else {{ x }})"),
                };
            }
            if ARR2.with(|s| s.borrow().contains(a)) {
                let it = format!("{a}[1..].iter().flat_map(|r| r[1..].iter())");
                return match c[1].to_lowercase().as_str() {
                    "sum" => format!("{it}.fold({z}, |x, y| x + *y)"),
                    "maxval" => {
                        format!("{it}.fold({a}[1][1], |x, y| if *y > x {{ *y }} else {{ x }})")
                    }
                    _ => format!("{it}.fold({a}[1][1], |x, y| if *y < x {{ *y }} else {{ x }})"),
                };
            }
            match c[1].to_lowercase().as_str() {
                "sum" => format!("{a}[1..].iter().fold({z}, |x, y| x + *y)"),
                "maxval" => {
                    format!("{a}[1..].iter().fold({a}[1], |x, y| if *y > x {{ *y }} else {{ x }})")
                }
                _ => {
                    format!("{a}[1..].iter().fold({a}[1], |x, y| if *y < x {{ *y }} else {{ x }})")
                }
            }
        })
        .to_string();
    s = index_arrays(&s);
    for (a, b) in [
        (".eq.", "=="),
        (".ne.", "!="),
        (".gt.", ">"),
        (".lt.", "<"),
        (".ge.", ">="),
        (".le.", "<="),
        (".and.", "&&"),
        (".or.", "||"),
        (".not.", "!"),
        (".true.", "true"),
        (".false.", "false"),
        ("/=", "!="),
    ] {
        let re = crate::util::rxc(&format!("(?i){}", regex::escape(a))).unwrap();
        s = re.replace_all(&s, b).to_string();
    }
    // `a ** b`: 整数の累乗は pow、実数を整数乗は powi、実数乗は powf(Fortran と同じく整数どうしは整数で計算)。
    let pw = crate::util::rxc(r"([A-Za-z_]\w*|\d+(?:\.\d*)?(?:e[+-]?\d+)?|\([^()]*\))\s*\*\*\s*(-?[A-Za-z_]\w*|-?\d+(?:\.\d*)?(?:e[+-]?\d+)?|\([^()]*\))").unwrap();
    while let Some(c) = pw.captures(&s) {
        let (b, e) = (c[1].to_string(), c[2].to_string());
        let lit = b.chars().next().unwrap().is_ascii_digit();
        let b2 = if lit && b.contains('.') {
            format!("{b}f64")
        } else {
            b.clone()
        };
        let bint = is_int_expr(&b);
        let b = if lit && !b.contains('.') {
            format!("{b}i32")
        } else {
            b
        };
        let r = if is_int_expr(&e) {
            if bint {
                format!("({b}).pow(({e}) as u32)")
            } else {
                format!("({b2}).powi({e})")
            }
        } else {
            format!("({b2}).powf({e})")
        };
        s = s.replacen(&c[0], &r, 1);
    }
    s = wrap_calls(&s);
    let refs: Vec<String> = MUTREF.with(|m| m.borrow().iter().cloned().collect());
    for n in refs {
        s = crate::util::rxc(&format!(r"\b{}\b", regex::escape(&n)))
            .unwrap()
            .replace_all(&s, format!("(*{n})").as_str())
            .to_string();
    }
    s
}

/// 配列の初期値リスト `(/ 1, 2, 3 /)` または `[1, 2, 3]` の要素(なければ None)。
fn init_list(init: &str) -> Option<Vec<String>> {
    let t = init.trim();
    let inner = if t.starts_with("(/") && t.ends_with("/)") {
        &t[2..t.len() - 2]
    } else if t.starts_with('[') && t.ends_with(']') {
        &t[1..t.len() - 1]
    } else {
        return None;
    };
    Some(
        split_commas(inner)
            .into_iter()
            .map(|x| x.trim().to_string())
            .collect(),
    )
}

/// `data a /3*0, 7, 8/`(繰り返し指定 `n*値` は data 文の記法。`(/ 3*0 /)` の `3*0` は掛け算)を、
/// 宣言側の初期値 `a(5) = (/ 0, 0, 0, 7, 8 /)` に書き換える。
fn expand_data(src: &str) -> String {
    let data = crate::util::rxc(r"(?i)^\s*data\s+(\w+)\s*/(.*)/\s*$").unwrap();
    let rep = crate::util::rxc(r"^(\d+)\s*\*\s*(.+)$").unwrap();
    let mut lines: Vec<String> = src.lines().map(|l| l.to_string()).collect();
    let mut i = 0;
    while i < lines.len() {
        let cur = lines[i].clone();
        let Some(c) = data.captures(&cur) else {
            i += 1;
            continue;
        };
        let (name, body) = (c[1].to_string(), c[2].to_string());
        let mut items = vec![];
        for x in split_commas(&body) {
            let x = x.trim().to_string();
            match rep.captures(&x) {
                Some(r) => (0..r[1].parse::<usize>().unwrap_or(0))
                    .for_each(|_| items.push(r[2].trim().to_string())),
                None => items.push(x),
            }
        }
        let dre =
            crate::util::rxc(&format!(r"(?i)\b{}\s*\(([^()]*)\)", regex::escape(&name))).unwrap();
        let mut done = false;
        for j in 0..lines.len() {
            if j != i && lines[j].contains("::") && !lines[j].contains('=') {
                if let Some(m) = dre.find(&lines[j].clone()) {
                    let l = lines[j].clone();
                    lines[j] = format!(
                        "{}{} = (/ {} /){}",
                        &l[..m.start()],
                        m.as_str(),
                        items.join(", "),
                        &l[m.end()..]
                    );
                    done = true;
                    break;
                }
            }
        }
        if done {
            lines.remove(i);
        } else {
            i += 1;
        }
    }
    lines.join(
        "
",
    ) + "
"
}

/// `reshape((/ ... /), (/ r, c /))` の要素列と形(r, c)。Fortran は列優先で並べる。
fn reshape_init(init: &str) -> Option<(Vec<String>, usize, usize)> {
    let t = init.trim();
    if !t.to_lowercase().starts_with("reshape") {
        return None;
    }
    let inner = t[t.find('(')? + 1..t.rfind(')')?].to_string();
    let parts = split_commas(&inner);
    if parts.len() < 2 {
        return None;
    }
    let items = init_list(&parts[0])?;
    let shape = init_list(&parts[1])?;
    if shape.len() != 2 {
        return None;
    }
    Some((
        items,
        shape[0].trim().parse().ok()?,
        shape[1].trim().parse().ok()?,
    ))
}

/// 2 次元の初期値(添字 1 始まり、0 行・0 列は未使用)。
fn arr2_list(t: &str, zero: &str, items: &[String], r: usize, c: usize) -> String {
    let mut rows = vec![format!("[{zero}; {}]", c + 1)];
    for i in 0..r {
        let mut row = vec![zero.to_string()];
        for j in 0..c {
            row.push(match items.get(j * r + i) {
                Some(x) => format!("({}) as {t}", ops(x)),
                None => zero.to_string(),
            });
        }
        rows.push(format!("[{}]", row.join(", ")));
    }
    format!("[{}]", rows.join(", "))
}

/// 数値配列の初期値(添字 1 始まりなので先頭は未使用の 0 番)。e は要素数+1。
fn arr_list(t: &str, zero: &str, items: &[String], e: usize) -> String {
    let mut v = vec![zero.to_string()];
    for x in items {
        v.push(format!("({}) as {t}", ops(x)));
    }
    v.resize(e.max(v.len()), zero.to_string());
    format!("[{}]", v.join(", "))
}

/// 暗黙 DO `(式, v = 1, 3)` を、整数の範囲が分かるときだけ項目の並びに展開する(print 用)。
fn expand_implied(it: &str) -> Vec<String> {
    let it = it.trim();
    if let Some(c) = crate::util::rxc(r"^\((.+),\s*(\w+)\s*=\s*(-?\d+)\s*,\s*(-?\d+)\s*\)$")
        .unwrap()
        .captures(it)
    {
        let (a, b): (i64, i64) = (c[3].parse().unwrap_or(1), c[4].parse().unwrap_or(0));
        let re = crate::util::rxc(&format!(r"\b{}\b", regex::escape(&c[2]))).unwrap();
        let mut v = vec![];
        for k in a..=b {
            for x in split_commas(&c[1]) {
                v.push(re.replace_all(x.trim(), k.to_string().as_str()).to_string());
            }
        }
        return v;
    }
    vec![it.to_string()]
}

pub(crate) fn split_commas(s: &str) -> Vec<String> {
    let (mut v, mut d, mut q, mut cur) = (vec![], 0, None::<char>, String::new());
    for c in s.chars() {
        match q {
            Some(qc) if c == qc => q = None,
            Some(_) => {}
            None => match c {
                '"' | '\'' => q = Some(c),
                '(' => d += 1,
                ')' => d -= 1,
                ',' if d == 0 => {
                    v.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            },
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        v.push(cur);
    }
    v
}

/// module の変数(contains より前の宣言)を取り出し、module / use / 変数宣言の行を除いたソースを返す。
/// 変数は static mut に置き、使う手続きの先頭で &mut の別名(MUTREF)として共有する。
fn strip_modules(src: &str) -> (String, Vec<(String, String, String, String)>) {
    let mut mparams: HashMap<String, usize> = HashMap::new();
    let modre = crate::util::rxc(r"(?i)^module\s+(\w+)$").unwrap();
    let endmod = crate::util::rxc(r"(?i)^end\s*module(\s+\w+)?$").unwrap();
    let usere = crate::util::rxc(r"(?i)^use\s+\w+(\s*,.*)?$").unwrap();
    let decl = decl_re();
    let mut out = String::new();
    let mut vars = vec![];
    let mut in_mod = false;
    let mut before_contains = false;
    let mut in_prog = false;
    // contains を持つ program は、親の変数を contains 内の手続きと共有するため module と同じ扱いにする
    let progre = crate::util::rxc(r"(?i)^program\s+\w+$").unwrap();
    let endprogre = crate::util::rxc(r"(?i)^end\s*program(\s+\w+)?$").unwrap();
    let all: Vec<&str> = src.lines().collect();
    let mut prog_with_contains: HashSet<usize> = HashSet::new();
    let mut prog_words: HashSet<String> = HashSet::new();
    // do 変数は &mut の別名にすると壊れるので、スカラーの共有から外す
    let mut prog_loopvars: HashSet<String> = HashSet::new();
    {
        let dore = crate::util::rxc(r"(?i)^\s*(?:\w+\s*:\s*)?do\s+(?:\d+\s+)?(\w+)\s*=").unwrap();
        for raw in src.lines() {
            if let Some(c) = dore.captures(raw.split('!').next().unwrap_or("")) {
                prog_loopvars.insert(c[1].to_lowercase());
            }
        }
    }
    for (i, raw) in all.iter().enumerate() {
        if progre.is_match(raw.split('!').next().unwrap_or("").trim()) {
            for r2 in &all[i + 1..] {
                let l2 = r2.split('!').next().unwrap_or("").trim();
                if endprogre.is_match(l2) {
                    break;
                }
                if l2.eq_ignore_ascii_case("contains") {
                    prog_with_contains.insert(i);
                    break;
                }
            }
            if prog_with_contains.contains(&i) {
                let mut after = false;
                for r2 in &all[i + 1..] {
                    let l2 = r2.split('!').next().unwrap_or("").trim().to_lowercase();
                    if endprogre.is_match(&l2) {
                        break;
                    }
                    if l2 == "contains" {
                        after = true;
                        continue;
                    }
                    if after {
                        for w in l2.split(|ch: char| !ch.is_alphanumeric() && ch != '_') {
                            if !w.is_empty() {
                                prog_words.insert(w.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    for (li, raw) in all.iter().enumerate() {
        let raw = *raw;
        let l = raw.split('!').next().unwrap_or("").trim();
        if prog_with_contains.contains(&li) {
            in_mod = true;
            in_prog = true;
            before_contains = true;
            out.push_str(raw);
            out.push('\n');
            continue;
        }
        if modre.is_match(l) {
            in_mod = true;
            in_prog = false;
            before_contains = true;
            continue;
        }
        if in_mod && endmod.is_match(l) {
            in_mod = false;
            continue;
        }
        if usere.is_match(l) {
            continue;
        }
        if in_mod && before_contains {
            if l.eq_ignore_ascii_case("contains") {
                before_contains = false;
                if in_prog {
                    out.push_str(raw);
                    out.push('\n');
                }
                continue;
            }
            if l.is_empty()
                || l.eq_ignore_ascii_case("implicit none")
                || l.eq_ignore_ascii_case("private")
                || l.eq_ignore_ascii_case("public")
            {
                continue;
            }
            if let Some(c) = decl.captures(l) {
                if in_prog {
                    // program の変数は、contains 内で使われる配列だけを共有する(スカラーは従来どおり main の局所変数)
                    let dim_attr0 = c
                        .get(5)
                        .map(|x| x.as_str().to_lowercase().contains("dimension"))
                        .unwrap_or(false);
                    let all_shared = split_commas(&c[7]).iter().all(|v| {
                        let n = v.split('=').next().unwrap_or("").trim().to_lowercase();
                        let base = n.split('(').next().unwrap_or("").trim().to_string();
                        prog_words.contains(&base)
                            && ((n.contains('(') || dim_attr0) || !prog_loopvars.contains(&base))
                    });
                    if !all_shared {
                        out.push_str(raw);
                        out.push('\n');
                        continue;
                    }
                }
                let lc = c[1].to_lowercase();
                let attrs = c
                    .get(5)
                    .map(|x| x.as_str().to_lowercase())
                    .unwrap_or_default();
                let dim_attr = crate::util::rxc(r"(?i)dimension\s*\(([^)]*)\)")
                    .unwrap()
                    .captures(c.get(5).map(|x| x.as_str()).unwrap_or(""))
                    .map(|d| d[1].trim().to_string());
                let is_char = lc == "character";
                let t = if is_char {
                    "String"
                } else if lc.starts_with("logical") {
                    "bool"
                } else if lc.starts_with("integer") {
                    "i32"
                } else if lc.starts_with("real") {
                    "f32"
                } else {
                    "f64"
                };
                let clen: usize = c
                    .get(3)
                    .map(|x| x.as_str().to_string())
                    .or_else(|| c.get(4).map(|x| x.as_str().to_string()))
                    .map(|w| {
                        w.parse::<usize>()
                            .ok()
                            .or_else(|| mparams.get(&w).copied())
                            .unwrap_or(1)
                    })
                    .unwrap_or(1);
                let zero = if t == "bool" {
                    "false"
                } else if t == "i32" {
                    "0"
                } else {
                    "0.0"
                };
                for v in split_commas(&c[7]) {
                    let (n, init) = match v.split_once('=') {
                        Some((a, b)) => (a.trim().to_lowercase(), Some(b.trim().to_string())),
                        None => (v.trim().to_lowercase(), None),
                    };
                    let n = if !n.contains('(') {
                        dim_attr.as_ref().map(|d| format!("{n}({d})")).unwrap_or(n)
                    } else {
                        n
                    };
                    let (bn, dims) = match n.split_once('(') {
                        Some((a, b)) => (
                            a.trim().to_string(),
                            Some(b.trim_end_matches(')').to_string()),
                        ),
                        None => (n.clone(), None),
                    };
                    let size = |w: &str| {
                        w.trim()
                            .parse::<usize>()
                            .ok()
                            .or_else(|| mparams.get(w.trim()).copied())
                            .map(|z| z + 1)
                    };
                    if let Some(d) = dims {
                        if is_char {
                            if let Some(m) = size(d.trim()) {
                                let k = clen;
                                let pad = format!("\" \".repeat({k})");
                                let mut v = vec![pad.clone()];
                                if let Some(it) = init.as_deref().and_then(init_list) {
                                    for x in &it {
                                        v.push(format!("__pad(&({}), {k})", sx(x)));
                                    }
                                }
                                v.resize(m.max(v.len()), pad);
                                vars.push((
                                    bn,
                                    "Vec<String>".into(),
                                    format!("vec![{}]", v.join(", ")),
                                    format!("strarr:{k}"),
                                ));
                            }
                            continue;
                        }
                        let ds: Vec<&str> = d.split(',').collect();
                        let init0 = init.clone();
                        let init = init
                            .as_deref()
                            .filter(|b| init_list(b).is_none() && reshape_init(b).is_none())
                            .map(ops)
                            .unwrap_or_else(|| zero.to_string());
                        match ds.len() {
                            1 => {
                                if let Some(e) = size(ds[0]) {
                                    let lst = init0
                                        .as_deref()
                                        .and_then(init_list)
                                        .map(|it| arr_list(t, zero, &it, e));
                                    vars.push((
                                        bn,
                                        format!("[{t}; {e}]"),
                                        lst.unwrap_or_else(|| format!("[{init}; {e}]")),
                                        format!("arr:{t}"),
                                    ));
                                }
                            }
                            2 => {
                                if let (Some(e1), Some(e2)) = (size(ds[0]), size(ds[1])) {
                                    let lst = init0
                                        .as_deref()
                                        .and_then(reshape_init)
                                        .filter(|(_, r, c)| r + 1 == e1 && c + 1 == e2)
                                        .map(|(it, r, c)| arr2_list(t, zero, &it, r, c));
                                    vars.push((
                                        bn,
                                        format!("[[{t}; {e2}]; {e1}]"),
                                        lst.unwrap_or_else(|| format!("[[{init}; {e2}]; {e1}]")),
                                        format!("arr:{t}"),
                                    ));
                                }
                            }
                            _ => {}
                        }
                        continue;
                    }
                    if is_char {
                        let init_s = init
                            .as_deref()
                            .map(|b| format!("__pad(&({}), {clen})", sx(b)))
                            .unwrap_or_else(|| format!("\" \".repeat({clen})"));
                        vars.push((bn, "String".into(), init_s, format!("str:{clen}")));
                        continue;
                    }
                    let init = match init {
                        Some(b) => ops(&b),
                        None => zero.to_string(),
                    };
                    if attrs.contains("parameter") {
                        if let Ok(k) = init.trim().parse::<usize>() {
                            mparams.insert(bn.clone(), k);
                        }
                    }
                    vars.push((bn, t.to_string(), init, String::new()));
                }
                continue;
            }
        }
        out.push_str(raw);
        out.push('\n');
    }
    (out, vars)
}

/// 手続きの先頭で、module 変数の &mut の別名を作る(static mut への唯一の unsafe)。
fn mod_prelude(
    out: &mut String,
    vars: &[(String, String, String, String)],
    shadow: &HashSet<String>,
    first: bool,
) {
    for (n, t, init, kind) in vars {
        if shadow.contains(n) {
            continue;
        }
        let up = n.to_uppercase();
        if let Some(et) = kind.strip_prefix("arr:") {
            ARRS.with(|x| x.borrow_mut().insert(n.clone()));
            reg_ty(et, n);
            out.push_str(&format!(
                "    let {n}: &mut {t} = unsafe {{ &mut *std::ptr::addr_of_mut!(__M_{up}) }};\n"
            ));
        } else if let Some(k) = kind.strip_prefix("strarr:") {
            let k: usize = k.parse().unwrap_or(1);
            STRS.with(|x| x.borrow_mut().insert(n.clone()));
            STRARR.with(|x| x.borrow_mut().insert(n.clone()));
            STRLEN.with(|m| m.borrow_mut().insert(n.clone(), k));
            out.push_str(&format!("    let {n}: &mut Vec<String> = unsafe {{ &mut *std::ptr::addr_of_mut!(__M_{up}) }};\n"));
            if first {
                out.push_str(&format!("    *{n} = {init};\n"));
            }
        } else if let Some(k) = kind.strip_prefix("str:") {
            reg_ty("str", n);
            STRLEN.with(|m| m.borrow_mut().insert(n.clone(), k.parse().unwrap_or(1)));
            MUTREF.with(|x| x.borrow_mut().insert(n.clone()));
            out.push_str(&format!(
                "    let {n}: &mut String = unsafe {{ &mut *std::ptr::addr_of_mut!(__M_{up}) }};\n"
            ));
            if first {
                out.push_str(&format!("    *{n} = {init};\n"));
            }
        } else {
            reg_ty(t, n);
            MUTREF.with(|x| x.borrow_mut().insert(n.clone()));
            out.push_str(&format!(
                "    let {n}: &mut {t} = unsafe {{ &mut *std::ptr::addr_of_mut!(__M_{up}) }};\n"
            ));
        }
    }
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    ARR3.with(|x| x.borrow_mut().clear());
    ARR2.with(|x| x.borrow_mut().clear());
    let expanded = expand_oneline_if(&expand_select_case(&expand_data(&expand_where_block(src))));
    let (stripped, modvars) = strip_modules(&expanded);
    let src = stripped.as_str();
    let prog = crate::util::rxc(r"(?i)^program\s+\w+$").unwrap();
    let endprog = crate::util::rxc(r"(?i)^end\s*program(\s+\w+)?$").unwrap();
    let decl = decl_re();
    let (subr, func, endu) = (subr_re(), func_re(), endu_re());
    let callre = crate::util::rxc(r"(?i)^call\s+(\w+)\s*(?:\((.*)\))?$").unwrap();
    let write_re = crate::util::rxc(
        r#"(?i)^write\s*\(\s*(\*|\d+)\s*,\s*('(?:[^']|'')*'|"[^"]*"|\d+|\*)\s*\)\s*(.*)$"#,
    )
    .unwrap();
    let printf_re =
        crate::util::rxc(r#"(?i)^print\s+('(?:[^']|'')*'|"[^"]*"|\d+)\s*(?:,\s*(.*))?$"#).unwrap();
    let labfmt = crate::util::rxc(r"(?i)^(\d+)\s+format\s*(\(.*\))$").unwrap();
    let mut labels: HashMap<String, String> = HashMap::new();
    for raw in src.lines() {
        if let Some(c) = labfmt.captures(raw.split('!').next().unwrap_or("").trim()) {
            labels.insert(c[1].to_string(), c[2].to_string());
        }
    }
    let sigs = scan_units(src);
    SIGS.with(|g| *g.borrow_mut() = sigs);
    let mut main_open = false;
    let mut cur_unit: Option<(String, Sig)> = None;
    let mut skip: HashSet<String> = HashSet::new();
    let mut use_fmt = false;
    let mut params: std::collections::HashMap<String, usize> = Default::default();
    let dol = crate::util::rxc(r"(?i)^do\s+(\w+)\s*=\s*((?:[^,()]|\([^()]*\))+),\s*((?:[^,()]|\([^()]*\))+)(?:,\s*((?:[^,()]|\([^()]*\))+))?$").unwrap();
    // Fortran の DO は終了後も変数が残る(例: do i=1,3 の後 i=4)ので while で書き、増分は end do で足す。
    let mut dos: Vec<(String, usize)> = vec![];
    let enddo = crate::util::rxc(r"(?i)^end\s*do$").unwrap();
    let ifl = crate::util::rxc(r"(?i)^(else\s+)?if\s*\((.*)\)\s*then$").unwrap();
    let mut whiles: Vec<usize> = vec![];
    let els = crate::util::rxc(r"(?i)^else$").unwrap();
    let endif = crate::util::rxc(r"(?i)^end\s*if$").unwrap();
    let print = crate::util::rxc(r"(?i)^print\s*\*\s*(?:,\s*(.+))?$").unwrap();
    let assign = crate::util::rxc(r"^\w+(\([^()]*\))?\s*=\s*[^=].*$").unwrap();
    let mut out = format!(
        "// {}\n#![allow(unused_mut, unused_variables, unused_parens)]\n\n",
        crate::i18n::cm("hdr", &[("tool", "f2rust")])
    );
    for (n, t, init, kind) in &modvars {
        let init = if kind.starts_with("strarr:") {
            "Vec::new()"
        } else if kind.starts_with("str:") {
            "String::new()"
        } else {
            init.as_str()
        };
        out.push_str(&format!(
            "static mut __M_{}: {t} = {init};
",
            n.to_uppercase()
        ));
    }
    reset_sets();
    let mut use_fr = false;
    let mut depth = 0usize;
    let mut todo = 0;
    for (i, raw) in src.lines().enumerate() {
        let l = raw.split('!').next().unwrap_or("").trim();
        if l.is_empty() || l.eq_ignore_ascii_case("implicit none") {
            continue;
        }
        let ind = "    ".repeat(depth);
        if labfmt.is_match(l) {
            continue;
        }
        // write(*,*) は print * と同じ、書式つきの print / write は fio に取っておく。
        let mut l_buf = String::new();
        let mut fio: Option<(String, String)> = None;
        let fmt_of = |f: &str| -> String {
            if f.starts_with('\'') {
                f[1..f.len() - 1].replace("''", "'")
            } else if f.starts_with('"') {
                f[1..f.len() - 1].to_string()
            } else {
                labels.get(f).cloned().unwrap_or_default()
            }
        };
        if let Some(c) = write_re.captures(l) {
            if &c[2] == "*" {
                l_buf = if c[3].trim().is_empty() {
                    "print *".to_string()
                } else {
                    format!("print *, {}", c[3].trim())
                };
            } else {
                fio = Some((fmt_of(&c[2]), c[3].trim().to_string()));
            }
        } else if let Some(c) = printf_re.captures(l) {
            fio = Some((
                fmt_of(&c[1]),
                c.get(2)
                    .map(|x| x.as_str().trim().to_string())
                    .unwrap_or_default(),
            ));
        }
        let l: &str = if l_buf.is_empty() { l } else { l_buf.as_str() };
        if prog.is_match(l) {
            reset_sets();
            params.clear();
            out.push_str("fn main() {\n");
            mod_prelude(&mut out, &modvars, &HashSet::new(), true);
            depth += 1;
            main_open = true;
        } else if l.eq_ignore_ascii_case("contains") {
            if main_open {
                out.push_str("}\n");
                depth = 0;
                main_open = false;
            }
        } else if let Some((nm, sig)) = subr.captures(l).and_then(|c| { let n = c[1].to_lowercase(); SIGS.with(|g| g.borrow().get(&n).cloned()).map(|s| (n, s)) }).or_else(|| func.captures(l).and_then(|c| { let n = c[2].to_lowercase(); SIGS.with(|g| g.borrow().get(&n).cloned()).map(|s| (n, s)) })) {
            // subroutine / function の始まり: 引数の型を登録し、結果の変数(function)を宣言する。
            reset_sets();
            params.clear();
            skip.clear();
            out.push_str(&unit_header(&nm, &sig));
            depth = 1;
            for a in &sig.args {
                skip.insert(a.clone());
                match param_kind(&sig, a) {
                    PK::Arr(t) => {
                        reg_ty(&t, a);
                        ARRS.with(|x| x.borrow_mut().insert(a.clone()));
                    }
                    PK::Str => reg_ty("str", a),
                    PK::Mut(t) => {
                        reg_ty(&t, a);
                        MUTREF.with(|x| x.borrow_mut().insert(a.clone()));
                    }
                    PK::Val(t) => reg_ty(&t, a),
                }
            }
            if sig.is_fn {
                skip.insert(sig.res.clone());
                reg_ty(&sig.rty, &sig.res);
                let init = match sig.rty.as_str() { "bool" => "false", "i32" => "0", "str" => "String::new()", _ => "0.0" };
                let t = if sig.rty == "str" { "String" } else { sig.rty.as_str() };
                out.push_str(&format!("    let mut {}: {t} = {init};\n", sig.res));
            }
            let shadow: HashSet<String> = sig.vars.keys().cloned().chain(sig.args.iter().cloned()).collect();
            mod_prelude(&mut out, &modvars, &shadow, false);
            cur_unit = Some((nm, sig));
        } else if endu.is_match(l) {
            if let Some((_, sig)) = cur_unit.take() {
                if sig.is_fn {
                    out.push_str(&format!("    {}\n", sig.res));
                }
            }
            out.push_str("}\n");
            depth = 0;
            skip.clear();
        } else if let (true, Some((_, sig))) = (l.eq_ignore_ascii_case("return"), cur_unit.as_ref()) {
            out.push_str(&format!("{ind}return{};\n", if sig.is_fn { format!(" {}", sig.res) } else { String::new() }));
        } else if let Some(c) = crate::util::rxc(r"(?i)^call\s+move_alloc\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)$").unwrap().captures(l) {
            out.push_str(&format!("{ind}{} = std::mem::take(&mut {});\n", &c[2], &c[1]));
        } else if let Some(c) = callre.captures(l) {
            let nm = c[1].to_lowercase();
            match SIGS.with(|g| g.borrow().get(&nm).cloned()) {
                Some(sig) if !sig.is_fn => {
                    let args: Vec<String> = c.get(2).map(|x| split_commas(x.as_str())).unwrap_or_default().iter().map(|a| if a.trim().starts_with('\'') || a.trim().starts_with('"') { a.trim().to_string() } else { ops(a.trim()) }).collect();
                    out.push_str(&format!("{ind}{nm}({});\n", rewrite_args(&sig, &args).join(", ")));
                }
                _ => {
                    todo += 1;
                    out.push_str(&format!("{ind}// TODO(f2rust): {l}\n"));
                    rep.push(format!("{name}:{}: 未対応 `{l}`", i + 1));
                }
            }
        } else if let Some((fmt, items)) = fio.take() {
            // 書式つきの出力(print '(...)', x / write(*,'(...)') x / ラベルつき format)
            match parse_fmt(&fmt) {
                Err(e) => {
                    todo += 1;
                    out.push_str(&format!("{ind}// TODO(f2rust): {l}\n"));
                    rep.push(format!("{name}:{}: 書式が未対応({e}) `{l}`", i + 1));
                }
                Ok((fd, rv)) => {
                    let its: Vec<String> = split_commas(&items).iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).map(|it| if is_str_expr(&it) { sx(&it) } else { ops(&it) }).collect();
                    match emit_fmt(&fd, rv, &its) {
                        Ok(code) => {
                            use_fmt = true;
                            out.push_str(&format!("{ind}{code}\n"));
                        }
                        Err(e) => {
                            todo += 1;
                            out.push_str(&format!("{ind}// TODO(f2rust): {l}\n"));
                            rep.push(format!("{name}:{}: 書式が未対応({e}) `{l}`", i + 1));
                        }
                    }
                }
            }
        } else if enddo.is_match(l) && dos.last().map(|d| d.1 + 2 == depth).unwrap_or(false) {
            let (v, _) = dos.pop().unwrap();
            out.push_str(&format!("{ind}{v} += __step_{v};\n"));
            depth -= 1;
            out.push_str(&format!("{}}}\n", "    ".repeat(depth)));
            depth -= 1;
            out.push_str(&format!("{}}}\n", "    ".repeat(depth)));
        } else if endprog.is_match(l) && !main_open {
            // contains の後ろの end program: 何も出さない
        } else if endprog.is_match(l) || enddo.is_match(l) || endif.is_match(l) {
            if endprog.is_match(l) {
                main_open = false;
            }
            if enddo.is_match(l) && whiles.last() == Some(&depth) {
                whiles.pop();
            }
            depth = depth.saturating_sub(1);
            out.push_str(&format!("{}}}\n", "    ".repeat(depth)));
        } else if let Some(c) = crate::util::rxc(r"(?i)^do\s+while\s*\((.*)\)$").unwrap().captures(l) {
            // DO WHILE は Rust の while にそのまま対応(end do で閉じる)。
            out.push_str(&format!("{ind}while {} {{\n", ops(c[1].trim())));
            depth += 1;
            whiles.push(depth);
        } else if let Some(c) = crate::util::rxc(r"(?i)^(?:if\s*\((.*)\)\s*)?(exit|cycle)$").unwrap().captures(l) {
            // EXIT は break。DO 変数つきのループでの CYCLE は、増分を足してから continue(Fortran と同じ)。
            let inner_do = dos.last().map(|d| d.1 + 2).unwrap_or(0);
            let inner_wh = whiles.last().copied().unwrap_or(0);
            let st = if c[2].eq_ignore_ascii_case("exit") {
                "break;".to_string()
            } else if inner_do > inner_wh {
                let v = &dos.last().unwrap().0;
                format!("{v} += __step_{v}; continue;")
            } else {
                "continue;".to_string()
            };
            match c.get(1) {
                Some(cond) => out.push_str(&format!("{ind}if {} {{ {st} }}\n", ops(cond.as_str().trim()))),
                None => out.push_str(&format!("{ind}{st}\n")),
            }
        } else if let Some(c) = dol.captures(l) {
            let v = c[1].to_string();
            let st = c.get(4).map(|m| ops(m.as_str().trim())).unwrap_or_else(|| "1".into());
            let in2 = "    ".repeat(depth + 1);
            out.push_str(&format!("{ind}{{\n{in2}{v} = {};\n{in2}let __end_{v} = {};\n{in2}let __step_{v} = {st};\n{in2}while (__step_{v} > 0 && {v} <= __end_{v}) || (__step_{v} < 0 && {v} >= __end_{v}) {{\n", ops(c[2].trim()), ops(c[3].trim())));
            dos.push((v, depth));
            depth += 2;
        } else if let Some(c) = ifl.captures(l) {
            if c.get(1).is_some() {
                out.push_str(&format!("{}}} else if {} {{\n", "    ".repeat(depth.saturating_sub(1)), ops(c[2].trim())));
            } else {
                out.push_str(&format!("{ind}if {} {{\n", ops(c[2].trim())));
                depth += 1;
            }
        } else if els.is_match(l) {
            out.push_str(&format!("{}}} else {{\n", "    ".repeat(depth.saturating_sub(1))));
        } else if let Some(c) = decl.captures(l) {
            let lc = c[1].to_lowercase();
            let attrs = c.get(5).map(|x| x.as_str().to_lowercase()).unwrap_or_default();
            let dim_attr = crate::util::rxc(r"(?i)dimension\s*\(([^)]*)\)").unwrap().captures(c.get(5).map(|x| x.as_str()).unwrap_or("")).map(|d| d[1].trim().to_string());
            let is_char = lc == "character";
            let t = if is_char { "String" } else if lc.starts_with("logical") { "bool" } else if lc.starts_with("integer") { "i32" } else if lc.starts_with("real") { "f32" } else { "f64" };
            let is_param = attrs.contains("parameter");
            let clen: Option<usize> = c.get(3).map(|x| x.as_str().to_string()).or_else(|| c.get(4).map(|x| x.as_str().to_string())).map(|w| if w == "*" { usize::MAX } else { w.parse::<usize>().ok().or_else(|| params.get(&w).copied()).unwrap_or(1) });
            for v in split_commas(&c[7]) {
                'one: {
                    let (n, init_raw) = match v.split_once('=') {
                        Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())),
                        None => (v.trim().to_string(), None),
                    };
                    let n = if !n.contains('(') { dim_attr.as_ref().map(|d| format!("{n}({d})")).unwrap_or(n) } else { n };
                    let bn = n.split('(').next().unwrap_or("").trim().to_lowercase();
                    // 仮引数・function の結果の変数は、関数の見出しで宣言済み(型だけ登録する)。
                    if skip.contains(&bn) {
                        if let Some((_, sig)) = cur_unit.as_ref() {
                            if let Some((ty, _, arr)) = sig.vars.get(&bn) {
                                reg_ty(ty, &bn);
                                if *arr {
                                    ARRS.with(|x| x.borrow_mut().insert(bn.clone()));
                                }
                            }
                        }
                        break 'one;
                    }
                    if is_char {
                        if n.contains('(') {
                            let an = n.split('(').next().unwrap_or("").trim().to_string();
                            let sz = n[n.find('(').unwrap() + 1..n.rfind(')').unwrap_or(n.len())].trim().to_string();
                            let mut m = sz.parse::<usize>().ok().or_else(|| params.get(&sz).copied());
                            if let Some((a, b)) = sz.split_once(',') {
                                let g = |t: &str| t.trim().parse::<usize>().ok().or_else(|| params.get(t.trim()).copied());
                                if let (Some(a), Some(b)) = (g(a), g(b)) {
                                    STRDIM.with(|d| d.borrow_mut().insert(an.clone(), a + 1));
                                    m = Some((a + 1) * (b + 1) - 1);
                                }
                            }
                            match (m, clen) {
                                (Some(m), Some(k)) if k != usize::MAX => {
                                    STRS.with(|x| x.borrow_mut().insert(an.clone()));
                                    STRARR.with(|x| x.borrow_mut().insert(an.clone()));
                                    STRLEN.with(|x| x.borrow_mut().insert(an.clone(), k));
                                    if let Some(it) = init_raw.as_deref().and_then(init_list) {
                                        let mut v = vec![format!("\" \".repeat({k})")];
                                        for x in &it {
                                            v.push(format!("__pad(&({}), {k})", sx(x)));
                                        }
                                        v.resize(m + 1, format!("\" \".repeat({k})"));
                                        out.push_str(&format!("{ind}let mut {an}: Vec<String> = vec![{}];\n", v.join(", ")));
                                    } else {
                                        out.push_str(&format!("{ind}let mut {an}: Vec<String> = vec![\" \".repeat({k}); {}];\n", m + 1));
                                    }
                                }
                                _ => {
                                    todo += 1;
                                    out.push_str(&format!("{ind}// TODO(f2rust): 文字列の配列は未対応: {l}
"));
                                    rep.push(format!("{name}:{}: 文字列の配列は未対応 `{l}`", i + 1));
                                }
                            }
                            break 'one;
                        }
                        let len = match (clen, &init_raw) {
                            (Some(usize::MAX), Some(r)) if r.starts_with('\'') || r.starts_with('"') => Some(r.len().saturating_sub(2)),
                            (Some(usize::MAX), _) => None,
                            (Some(k), _) => Some(k),
                            (None, _) => Some(1),
                        };
                        STRS.with(|x| x.borrow_mut().insert(n.clone()));
                        STRLEN.with(|m| m.borrow_mut().insert(n.clone(), len.unwrap_or(usize::MAX)));
                        let init = match (&init_raw, len) {
                            (Some(r), Some(k)) => format!("__pad(&({}), {k})", sx(r)),
                            (Some(r), None) => sx(r),
                            (None, Some(k)) => format!("\" \".repeat({k})"),
                            (None, None) => "String::new()".to_string(),
                        };
                        if is_param {
                            out.push_str(&format!("{ind}let {n}: String = {init};\n"));
                        } else {
                            out.push_str(&format!("{ind}let mut {n}: String = {init};\n"));
                        }
                        break 'one;
                    }
                    let init = match &init_raw {
                        Some(b) if init_list(b).is_some() || reshape_init(b).is_some() => "0".to_string(),
                        Some(b) => ops(b),
                        None => if t == "bool" { "false".into() } else if t == "i32" { "0".into() } else { "0.0".into() },
                    };
                    let dim = crate::util::rxc(r"^(\w+)\s*\(\s*(\w+)\s*(?:,\s*(\w+)\s*)?\)$").unwrap();
                    if let Some(d3c) = crate::util::rxc(r"^(\w+)\s*\(\s*(\w+)\s*,\s*(\w+)\s*,\s*(\w+)\s*\)$").unwrap().captures(&n) {
                        let an = d3c[1].to_string();
                        ARR3.with(|a| a.borrow_mut().insert(an.clone()));
                        ARRS.with(|a| a.borrow_mut().insert(an.clone()));
                        match t {
                            "i32" => INTS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f32" => REALS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f64" => DBLS.with(|s| s.borrow_mut().insert(an.clone())),
                            _ => false,
                        };
                        let z3 = if t == "i32" { "0" } else if t == "bool" { "false" } else { "0.0" };
                        let ex = |w: &str| w.parse::<usize>().ok().or_else(|| params.get(w).copied()).map(|z| format!("{}", z + 1)).unwrap_or_else(|| format!("(({}) as usize + 1)", ops(w)));
                        out.push_str(&format!("{ind}let mut {an}: Vec<Vec<Vec<{t}>>> = vec![vec![vec![{z3}; {}]; {}]; {}];
", ex(&d3c[4]), ex(&d3c[3]), ex(&d3c[2])));
                        break 'one;
                    }
                    let size = |w: &str| w.parse::<usize>().ok().or_else(|| params.get(w).copied()).map(|z| z + 1);
                    if let Some(d) = dim.captures(&n) {
                        let an = d[1].to_string();
                        let (d2, d3) = (d[2].to_string(), d.get(3).map(|x| x.as_str().to_string()));
                        ARRS.with(|a| a.borrow_mut().insert(an.clone()));
                        match t {
                            "i32" => INTS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f32" => REALS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f64" => DBLS.with(|s| s.borrow_mut().insert(an.clone())),
                            _ => false,
                        };
                        let z = if t == "i32" { "0" } else if t == "bool" { "false" } else { "0.0" };
                        let e1 = size(&d2).map(|k| k.to_string());
                        let e1v = e1.clone().unwrap_or_else(|| format!("(({}) as usize + 1)", ops(&d2)));
                        match &d3 {
                            Some(d3) => {
                                ARR2.with(|a| a.borrow_mut().insert(an.clone()));
                                let e2 = size(d3).map(|k| k.to_string());
                                let e2v = e2.clone().unwrap_or_else(|| format!("(({}) as usize + 1)", ops(d3)));
                                if let (Some(k1), Some(k2), Some((it, r, c))) = (size(&d2), size(d3), init_raw.as_deref().and_then(reshape_init)) {
                                    if r + 1 == k1 && c + 1 == k2 {
                                        out.push_str(&format!("{ind}let mut {an}: [[{t}; {e2v}]; {e1v}] = {};\n", arr2_list(t, z, &it, r, c)));
                                    } else {
                                        out.push_str(&format!("{ind}let mut {an}: [[{t}; {e2v}]; {e1v}] = [[{z}; {e2v}]; {e1v}];\n"));
                                    }
                                } else if e1.is_some() && e2.is_some() {
                                    out.push_str(&format!("{ind}let mut {an}: [[{t}; {e2v}]; {e1v}] = [[{z}; {e2v}]; {e1v}];\n"));
                                } else {
                                    out.push_str(&format!("{ind}let mut {an}: Vec<Vec<{t}>> = vec![vec![{z}; {e2v}]; {e1v}];\n"));
                                }
                            }
                            None => {
                                if let (Some(k), Some(it)) = (size(&d2), init_raw.as_deref().and_then(init_list)) {
                                    out.push_str(&format!("{ind}let mut {an}: [{t}; {e1v}] = {};\n", arr_list(t, z, &it, k)));
                                } else if e1.is_some() {
                                    out.push_str(&format!("{ind}let mut {an}: [{t}; {e1v}] = [{z}; {e1v}];\n"));
                                } else {
                                    out.push_str(&format!("{ind}let mut {an}: Vec<{t}> = vec![{z}; {e1v}];\n"));
                                }
                            }
                        }
                        break 'one;
                    }
                    // allocatable の遅延形状 `v(:)` / `m(:,:)`: 空の Vec を作り、allocate で大きさを決める。
                    if let Some(d) = crate::util::rxc(r"^(\w+)\s*\(\s*:\s*(,\s*:\s*)?\)$").unwrap().captures(&n) {
                        let an = d[1].to_string();
                        ARRS.with(|a| a.borrow_mut().insert(an.clone()));
                        match t {
                            "i32" => INTS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f32" => REALS.with(|s| s.borrow_mut().insert(an.clone())),
                            "f64" => DBLS.with(|s| s.borrow_mut().insert(an.clone())),
                            _ => false,
                        };
                        if d.get(2).is_some() {
                            out.push_str(&format!("{ind}let mut {an}: Vec<Vec<{t}>> = Vec::new();\n"));
                        } else {
                            out.push_str(&format!("{ind}let mut {an}: Vec<{t}> = Vec::new();\n"));
                        }
                        break 'one;
                    }
                    if n.contains('(') {
                        todo += 1;
                        out.push_str(&format!("{ind}// TODO(f2rust): 配列は未対応: {l}\n"));
                        rep.push(format!("{name}:{}: 配列は未対応 `{l}`", i + 1));
                        break 'one;
                    }
                    reg_ty(t, &n);
                    if is_param {
                        if let Ok(v) = init.trim().parse::<usize>() {
                            params.insert(n.clone(), v);
                        }
                        out.push_str(&format!("{ind}let {n}: {t} = {init};\n"));
                        break 'one;
                    }
                    out.push_str(&format!("{ind}let mut {n}: {t} = {init};\n"));
                }
            }
        } else if let Some(c) = crate::util::rxc(r"(?i)^where\s*\(\s*([A-Za-z_]\w*)\s*(>=|<=|==|/=|>|<)\s*([^()]+?)\s*\)\s*([A-Za-z_]\w*)\s*=\s*([^=].*?)(?:\s+else\s*where\s+([A-Za-z_]\w*)\s*=\s*([^=].*))?$")
            .unwrap()
            .captures(l)
            .filter(|c| ARR2.with(|a| a.borrow().contains(&c[1])) && ARR2.with(|a| a.borrow().contains(&c[4])) && c.get(6).is_none_or(|e| e.as_str() == &c[4]))
        {
            // 2次元配列の where: 要素ごとの条件つき代入(配列名は a[i][j] に置き換える)
            let op = if &c[2] == "/=" { "!=" } else { &c[2] };
            let names: Vec<String> = ARR2.with(|a| a.borrow().iter().cloned().collect());
            let sub = |e: &str| -> String {
                let mut r = e.trim().to_string();
                for n in &names {
                    r = crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().replace_all(&r, format!("{n}[__i][__j]").as_str()).into_owned();
                }
                ops(&r)
            };
            let el = c.get(7).map_or(String::new(), |e| format!(" else {{ {}[__i][__j] = {}; }}", &c[4], sub(e.as_str())));
            out.push_str(&format!("{ind}for __i in 1..{}.len() {{ for __j in 1..{}[__i].len() {{ if {}[__i][__j] {} {} {{ {}[__i][__j] = {}; }}{} }} }}\n", &c[1], &c[1], &c[1], op, sub(&c[3]), &c[4], sub(&c[5]), el));
        } else if let Some(c) = crate::util::rxc(r"(?i)^([A-Za-z_]\w*)\s*=\s*([^=(/][^()]*|\d[^()]*)$")
            .unwrap()
            .captures(l)
            .filter(|c| ARR2.with(|a| a.borrow().contains(&c[1])) && ARR2.with(|a| a.borrow().iter().all(|n| *n == c[1] || !crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().is_match(&c[2]))))
        {
            // 2次元配列全体へのスカラー(または同じ配列の要素ごとの式)代入: b = 7 / a = a + 1
            let rhs = crate::util::rxc(&format!(r"\b{}\b", regex::escape(&c[1]))).unwrap().replace_all(c[2].trim(), "(*__v)").into_owned();
            out.push_str(&format!("{ind}for __r in {}[1..].iter_mut() {{ for __v in __r[1..].iter_mut() {{ *__v = {}; }} }}\n", &c[1], ops(&rhs)));
        } else if let Some(c) = crate::util::rxc(r"(?i)^([A-Za-z_]\w*)\s*=\s*([^=(/][^()]*|\d[^()]*)$")
            .unwrap()
            .captures(l)
            .filter(|c| ARR3.with(|a| a.borrow().contains(&c[1])) && ARR3.with(|a| a.borrow().iter().all(|n| *n == c[1] || !crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().is_match(&c[2]))))
        {
            // 3次元配列全体へのスカラー代入
            let rhs = crate::util::rxc(&format!(r"\b{}\b", regex::escape(&c[1]))).unwrap().replace_all(c[2].trim(), "(*__v)").into_owned();
            out.push_str(&format!("{ind}for __p in {}[1..].iter_mut() {{ for __r in __p[1..].iter_mut() {{ for __v in __r[1..].iter_mut() {{ *__v = {}; }} }} }}\n", &c[1], ops(&rhs)));
        } else if let Some(c) = crate::util::rxc(r"(?i)^where\s*\(\s*([A-Za-z_]\w*)\s*(>=|<=|==|/=|>|<)\s*([^()]+?)\s*\)\s*([A-Za-z_]\w*)\s*=\s*([^=].*?)(?:\s+else\s*where\s+([A-Za-z_]\w*)\s*=\s*([^=].*))?$")
            .unwrap()
            .captures(l)
            .filter(|c| ARR3.with(|a| a.borrow().contains(&c[1])) && ARR3.with(|a| a.borrow().contains(&c[4])) && c.get(6).is_none_or(|e| e.as_str() == &c[4]))
        {
            // 3次元配列の where
            let op = if &c[2] == "/=" { "!=" } else { &c[2] };
            let names: Vec<String> = ARR3.with(|a| a.borrow().iter().cloned().collect());
            let sub = |e: &str| -> String {
                let mut r = e.trim().to_string();
                for n in &names {
                    r = crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().replace_all(&r, format!("{n}[__i][__j][__k]").as_str()).into_owned();
                }
                ops(&r)
            };
            let el = c.get(7).map_or(String::new(), |e| format!(" else {{ {}[__i][__j][__k] = {}; }}", &c[4], sub(e.as_str())));
            out.push_str(&format!("{ind}for __i in 1..{a}.len() {{ for __j in 1..{a}[__i].len() {{ for __k in 1..{a}[__i][__j].len() {{ if {a}[__i][__j][__k] {op} {x} {{ {t}[__i][__j][__k] = {v}; }}{el} }} }} }}\n", a = &c[1], x = sub(&c[3]), t = &c[4], v = sub(&c[5])));
        } else if let Some(c) =crate::util::rxc(r"(?i)^where\s*\(\s*([A-Za-z_]\w*)\s*(>=|<=|==|/=|>|<)\s*([^()]+?)\s*\)\s*([A-Za-z_]\w*)\s*=\s*([^=].*?)(?:\s+else\s*where\s+([A-Za-z_]\w*)\s*=\s*([^=].*))?$")
            .unwrap()
            .captures(l)
            .filter(|c| (c[1] == c[4] || ARRS.with(|a| a.borrow().contains(&c[4])) && !ARR2.with(|a| a.borrow().contains(&c[4])) && !ARR3.with(|a| a.borrow().contains(&c[4]))) && c.get(6).is_none_or(|e| e.as_str() == &c[4]) && ARRS.with(|a| a.borrow().contains(&c[1])) && !ARR2.with(|a| a.borrow().contains(&c[1])) && !ARR3.with(|a| a.borrow().contains(&c[1])))
        {
            // where (a op x) a = v: 同じ1次元配列の要素ごとの条件つき代入
            let op = if &c[2] == "/=" { "!=" } else { &c[2] };
            if c[1] != c[4] {
                // 右辺の配列名(添字なし)は同じ添字の要素にする
                let names: Vec<String> = ARRS.with(|a| a.borrow().iter().cloned().collect());
                let sub = |e: &str| -> String {
                    let mut r = e.trim().to_string();
                    for n in &names {
                        let re = crate::util::rxc(&format!(r"\b{}\b(\s*[(\[])?", regex::escape(n))).unwrap();
                        r = re.replace_all(&r, |m: &regex::Captures| if m.get(1).is_some() { m[0].to_string() } else { format!("{n}[__k]") }).into_owned();
                    }
                    ops(&r)
                };
                let el = c.get(7).map_or(String::new(), |e| format!(" else {{ {}[__k] = {}; }}", &c[4], sub(e.as_str())));
                out.push_str(&format!("{ind}for __k in 1..{}.len() {{ if {}[__k] {} {} {{ {}[__k] = {}; }}{} }}\n", &c[1], &c[1], op, sub(&c[3]), &c[4], sub(&c[5]), el));
            } else {
            out.push_str(&format!("{ind}for __v in {}[1..].iter_mut() {{ if *__v {} {} {{ *__v = {}; }}{} }}
", &c[1], op, ops(c[3].trim()), ops(c[5].trim()), c.get(7).map_or(String::new(), |e| format!(" else {{ *__v = {}; }}", ops(e.as_str().trim())))));
            }
        } else if let Some(c) = print.captures(l) {
            // gfortran の `print *`: 各項目の前に空白 1 個、整数は幅 11、文字列はそのまま(実機 gfortran 16 で確認)
            let (mut f, mut a) = (String::new(), vec![]);
            let mut prev_chr = false; // gfortran は文字どうしが続くとき区切りの空白を入れない
            for it in split_commas(c.get(1).map(|x| x.as_str()).unwrap_or("")).into_iter().flat_map(|x| expand_implied(&x)) {
                let it = it.trim();
                let was_chr = prev_chr;
                prev_chr = false;
                let q = it.chars().next().unwrap_or(' ');
                let pure_lit = (q == '\'' || q == '"') && it.len() >= 2 && it.ends_with(q) && !it[1..it.len() - 1].replace(&format!("{q}{q}"), "").contains(q);
                if pure_lit {
                    prev_chr = true;
                    if !was_chr {
                        f.push(' ');
                    }
                    f.push_str(&it[1..it.len() - 1].replace(&format!("{q}{q}"), &q.to_string()).replace('{', "{{").replace('}', "}}"));
                } else if is_str_expr(it) {
                    prev_chr = true;
                    f.push_str(if was_chr { "{}" } else { " {}" });
                    a.push(sx(it));
                } else if LOGS.with(|g| g.borrow().contains(it)) {
                    // 論理値は gfortran と同じく T / F
                    f.push_str(" {}");
                    a.push(format!("if {it} {{ \"T\" }} else {{ \"F\" }}"));
                } else if crate::util::rxc(r"(?i)^(any|all)\s*\(").unwrap().is_match(it) {
                    // any(...) / all(...) は論理値(T / F)
                    f.push_str(" {}");
                    a.push(format!("if {} {{ \"T\" }} else {{ \"F\" }}", ops(it)));
                } else if ARRS.with(|g| g.borrow().contains(it)) && !ARR2.with(|g| g.borrow().contains(it)) && !ARR3.with(|g| g.borrow().contains(it)) && (INTS.with(|g| g.borrow().contains(it)) || REALS.with(|g| g.borrow().contains(it))) {
                    // 1次元の配列全体(`print *, a`): 要素 1..=N を並べる
                    f.push_str(" {}");
                    if INTS.with(|g| g.borrow().contains(it)) {
                        a.push(format!("{it}[1..].iter().map(|v| format!(\"{{:>11}}\", v)).collect::<Vec<_>>().join(\" \")"));
                    } else {
                        use_fr = true;
                        a.push(format!("{it}[1..].iter().map(|v| __fr(*v as f64, 9)).collect::<Vec<_>>().join(\" \")"));
                    }
                } else if is_int_expr(it) {
                    f.push_str(" {:>11}");
                    a.push(ops(it));
                } else {
                    use_fr = true;
                    f.push_str(" {}");
                    if is_real_expr(it) { a.push(format!("__fr(({}) as f64, 9)", ops(it))) } else { a.push(format!("__fr(({}) as f64, 17)", ops(it))) }
                }
            }
            out.push_str(&format!("{ind}println!(\"{f}\"{});\n", a.iter().map(|x| format!(", {x}")).collect::<String>()));
        } else if let Some(c) = crate::util::rxc(r"^(\w+)\s*\(([^()]*)\)\s*=\s*([^=].*)$").unwrap().captures(l).filter(|c| STRARR.with(|a| a.borrow().contains(&c[1]))) {
            // 文字列配列の要素への代入
            let an = c[1].to_string();
            let k = STRLEN.with(|m| m.borrow().get(&an).copied()).unwrap_or(1);
            out.push_str(&format!("{ind}{an}[({}) as usize] = __pad(&({}), {k});
", sidx(&an, c[2].trim()), sx(c[3].trim())));
        } else if let Some(c) = crate::util::rxc(r"^(\w+)\s*=\s*([^=].*)$").unwrap().captures(l).filter(|c| is_strname(&c[1])) {
            // 文字列の代入: 長さが決まっていれば Fortran と同じく空白で埋める(長ければ切る)。
            let n = c[1].to_string();
            let k = STRLEN.with(|m| m.borrow().get(&n).copied()).unwrap_or(usize::MAX);
            let e = sx(c[2].trim());
            let n = if MUTREF.with(|m| m.borrow().contains(&n)) { format!("*{n}") } else { n };
            if k == usize::MAX {
                out.push_str(&format!("{ind}{n} = {e};\n"));
            } else {
                out.push_str(&format!("{ind}{n} = __pad(&({e}), {k});\n"));
            }
        } else if let Some(c) = crate::util::rxc(r"(?i)^allocate\s*\(\s*(\w+)\s*\(([^()]*)\)\s*\)$").unwrap().captures(l) {
            // allocate(v(n)) / allocate(m(r, c)): 0 番を使わない 1 始まりなので +1 の大きさにする。
            let an = c[1].to_string();
            let dims: Vec<String> = c[2].split(',').map(|x| format!("(({}) as usize + 1)", ops(x.trim()))).collect();
            if dims.len() == 2 {
                out.push_str(&format!("{ind}{an} = vec![vec![Default::default(); {}]; {}];\n", dims[1], dims[0]));
            } else {
                out.push_str(&format!("{ind}{an} = vec![Default::default(); {}];\n", dims[0]));
            }
        } else if let Some(c) = crate::util::rxc(r"(?i)^deallocate\s*\(\s*(\w+)\s*\)$").unwrap().captures(l) {
            out.push_str(&format!("{ind}{}.clear();\n", &c[1]));
        } else if let Some(c) = crate::util::rxc(r"(?i)^(\w+)\s*=\s*reshape\s*\(\s*(?:\(/(.*?)/\)|\[(.*?)\])\s*,\s*(?:\(/(.*?)/\)|\[(.*?)\])\s*\)$").unwrap().captures(l).filter(|c| ARRS.with(|a| a.borrow().contains(&c[1]))) {
            let items: Vec<String> = split_commas(c.get(2).or(c.get(3)).map(|m| m.as_str()).unwrap_or("")).iter().map(|x| ops(x.trim())).collect();
            let sh: Vec<String> = split_commas(c.get(4).or(c.get(5)).map(|m| m.as_str()).unwrap_or("")).iter().map(|x| ops(x.trim())).collect();
            if sh.len() == 2 {
                out.push_str(&format!("{ind}{{ let __l = [{}]; let __r = ({}) as usize; for __k in 0..__l.len() {{ {}[__k % __r + 1][__k / __r + 1] = __l[__k]; }} }}\n", items.join(", "), sh[0], &c[1]));
            } else if sh.len() == 3 {
                out.push_str(&format!("{ind}{{ let __l = [{}]; let __r = ({}) as usize; let __c = ({}) as usize; for __k in 0..__l.len() {{ {}[__k % __r + 1][(__k / __r) % __c + 1][__k / (__r * __c) + 1] = __l[__k]; }} }}
", items.join(", "), sh[0], sh[1], &c[1]));
            } else {
                out.push_str(&format!("{ind}// TODO(f2rust): reshape は2次元のみ対応: {l}\n"));
            }
        } else if let Some(c) = crate::util::rxc(r"^(\w+)\s*=\s*(\(/.*/\)|\[.*\])$").unwrap().captures(l).filter(|c| ARRS.with(|a| a.borrow().contains(&c[1]))) {
            let body = c[2].trim_start_matches("(/").trim_end_matches("/)").trim_start_matches('[').trim_end_matches(']').to_string();
            let items: Vec<String> = split_commas(&body).iter().map(|x| ops(x.trim())).collect();
            out.push_str(&format!("{ind}{{ let __l = [{}]; for __j in 0..__l.len() {{ {}[__j + 1] = __l[__j]; }} }}\n", items.join(", "), &c[1]));
        } else if let Some(c) = crate::util::rxc(r"(?i)^([A-Za-z_]\w*)\s*=\s*([^=(/][^()]*|\d[^()]*)$")
            .unwrap()
            .captures(l)
            .filter(|c| ARRS.with(|a| a.borrow().contains(&c[1])) && !ARR2.with(|a| a.borrow().contains(&c[1])) && !ARR3.with(|a| a.borrow().contains(&c[1])) && ARRS.with(|a| a.borrow().iter().all(|n| *n == c[1] || !crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().is_match(&c[2]))))
        {
            // 配列全体へのスカラー(または同じ配列の要素ごとの式)代入: b = 7 / a = a + 1
            let rhs = crate::util::rxc(&format!(r"\b{}\b", regex::escape(&c[1]))).unwrap().replace_all(c[2].trim(), "(*__v)").into_owned();
            out.push_str(&format!("{ind}for __v in {}[1..].iter_mut() {{ *__v = {}; }}\n", &c[1], ops(&rhs)));
        } else if let Some(c) = crate::util::rxc(r"(?i)^([A-Za-z_]\w*)\s*=\s*([^=(/][^()]*|\d[^()]*)$")
            .unwrap()
            .captures(l)
            .filter(|c| ARRS.with(|a| a.borrow().contains(&c[1])) && !ARR2.with(|a| a.borrow().contains(&c[1])) && !ARR3.with(|a| a.borrow().contains(&c[1])))
        {
            // 別の1次元配列を含む要素ごとの式: c = a + b(同じ大きさ)
            let names: Vec<String> = ARRS.with(|a| a.borrow().iter().cloned().collect());
            let mut rhs = c[2].trim().to_string();
            for n in &names {
                if ARR2.with(|a| a.borrow().contains(n)) || ARR3.with(|a| a.borrow().contains(n)) { continue; }
                rhs = crate::util::rxc(&format!(r"\b{}\b", regex::escape(n))).unwrap().replace_all(&rhs, format!("{n}[__k]").as_str()).into_owned();
            }
            out.push_str(&format!("{ind}for __k in 1..{}.len() {{ {}[__k] = {}; }}\n", &c[1], &c[1], ops(&rhs)));
        } else if assign.is_match(l) {
            // 代入: 右辺の型(double を含むか)と左辺の型が違えば Fortran と同じく変換する。
            let (lhs, rhs) = l.split_once('=').unwrap();
            let lname = lhs.trim().split('(').next().unwrap_or("").trim().to_string();
            // 左辺の型も含めて計算の型を決めるため式全体で変換し、右辺だけを取り出す。
            let full = ops(l);
            let mut r = full.split_once('=').map(|(_, b)| b.trim().to_string()).unwrap_or_else(|| ops(rhs.trim()));
            let rids: Vec<String> = crate::util::rxc(r"[A-Za-z_]\w*").unwrap().find_iter(rhs).map(|m| m.as_str().to_string()).collect();
            let rd = rids.iter().any(|i| DBLS.with(|d| d.borrow().contains(i)));
            let rr = rids.iter().any(|i| REALS.with(|d| d.borrow().contains(i)));
            if REALS.with(|x| x.borrow().contains(&lname)) && !ARRS.with(|a| a.borrow().contains(&lname)) && rd {
                r = format!("({r}) as f32");
            } else if DBLS.with(|x| x.borrow().contains(&lname)) && rr && !rd {
                r = format!("({r}) as f64");
            }
            out.push_str(&format!("{ind}{} = {r};\n", ops(lhs.trim())));
        } else {
            todo += 1;
            out.push_str(&format!("{ind}// TODO(f2rust): {l}\n"));
            rep.push(format!("{name}:{}: 未対応 `{l}`", i + 1));
        }
    }
    if todo > 0 {
        rep.push(format!(
            "{name}: 未対応の行 {todo} 個(TODO(f2rust) として残しました)"
        ));
    }
    if [
        "__mod(", "__abs(", "__max(", "__min(", "__sqrt(", "__sin(", "__cos(", "__exp(", "__log(",
        "__int(", "__real(",
    ]
    .iter()
    .any(|f| out.contains(f))
    {
        out.push_str(INTR);
    }
    if use_fr {
        out.push_str(FR);
    }
    if ["__pad(", "__trim(", "__sub(", "__seq("]
        .iter()
        .any(|f| out.contains(f))
    {
        out.push_str(STRH);
    }
    if use_fmt {
        out.push_str(FMTH);
    }
    let base = name.rsplit('/').next().unwrap_or(name);
    let base = base.rsplit_once('.').map(|x| x.0).unwrap_or(base);
    vec![(format!("{base}.rs"), out)]
}

#[cfg(test)]
mod tests {
    #[test]
    fn allocated_to_is_empty() {
        assert!(
            ops(".not. allocated(v)").contains("is_empty"),
            "{}",
            ops(".not. allocated(v)")
        );
    }

    use super::*;
    #[test]
    fn basic() {
        let mut r = vec![];
        let o = convert("program t\n  implicit none\n  integer :: i, s = 0\n  do i = 1, 3\n    s = s + i\n  end do\n  if (s .gt. 5) then\n    print *, 'sum', s\n  else\n    print *, 'small'\n  end if\nend program t\n", "t.f90", &mut r);
        let t = &o[0].1;
        assert!(
            t.contains("let __step_i = 1;")
                && t.contains("i += __step_i;")
                && t.contains("if s > 5 {")
                && t.contains("println!(\" sum {:>11}\", s);"),
            "{t}"
        );
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn unsupported_kept() {
        let mut r = vec![];
        let o = convert(
            "program t\n  real :: a(3)\n  call foo()\nend program t\n",
            "u.f90",
            &mut r,
        );
        assert!(o[0].1.contains("TODO(f2rust)") && r.len() >= 2);
    }
    #[test]
    fn oneline_if_and_units() {
        let mut r = vec![];
        let src = "program t
  integer :: n
  n = fact(4)
  if (n > 3) print *, 'big'
  call bump(n)
  print '(I5)', n
contains
  integer function fact(k)
    integer :: k
    fact = k * 2
  end function fact
  subroutine bump(m)
    integer :: m
    m = m + 1
  end subroutine bump
end program t
";
        let o = convert(src, "t.f90", &mut r);
        let t = &o[0].1;
        assert!(
            t.contains("fn fact(") && t.contains("fn bump(") && t.contains("if n > 3 {"),
            "{t}"
        );
        assert!(!t.contains("// TODO(f2rust):"), "{t}");
    }
    #[test]
    fn character_basic() {
        let mut r = vec![];
        let o = convert(
            "program t
  character(len=8) :: s
  s = 'hi'
  print *, trim(s)
end program t
",
            "c.f90",
            &mut r,
        );
        assert!(
            o[0].1.contains("__pad(") && !o[0].1.contains("// TODO(f2rust):"),
            "{}",
            o[0].1
        );
    }
}
