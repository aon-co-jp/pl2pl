//! `pl2pl c2f` / `rust2c` / `rust2f`: 単純な手続き(main の中の変数・for・while・if・出力)を
//! 小さな中間表現 `St` に読み、C または Fortran へ書き出す最初の一歩。
//! 読めるもの: C(int/long/double/bool の宣言、`for (int i = a; i < b; i++)` 形、while、if/else、printf の %d %ld %lld %f %.Nf %g %s %c)、
//! Rust(`fn main`、`let [mut] x[: i32|i64|f64|bool] = ...`、`for i in a..b` / `a..=b`、while、if/else、`println!`/`print!` の `{}` `{:N}` `{:.N}`)。
//! わからない行は黙って捨てず TODO として残し、レポートにも載せる。関数・配列・構造体・ポインタ・文字列変数は未対応。
use regex::Regex;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ty {
    Int,
    Long,
    Double,
    Bool,
    Str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Lit(String),
    Val {
        expr: String,
        ty: Ty,
        width: Option<usize>,
        prec: Option<usize>,
        g: bool,
    },
}

/// 式はすべて C の書き方(`&&` `||` `!` `!=` `%`、`(double)(x)`、`true`/`false`)で持つ。
#[derive(Clone, Debug, PartialEq)]
pub enum St {
    Decl {
        name: String,
        ty: Ty,
        init: Option<String>,
    },
    /// 固定長の 1 次元配列。足りない初期値は 0(C と同じ)。
    Array {
        name: String,
        ty: Ty,
        len: usize,
        init: Vec<String>,
    },
    /// 固定長の 2 次元配列。`rows` は行ごとの初期値で、足りない分は 0。
    Grid {
        name: String,
        ty: Ty,
        dims: (usize, usize),
        rows: Vec<Vec<String>>,
    },
    Assign {
        lhs: String,
        op: String,
        rhs: String,
    },
    /// `outer` は、ループの変数がループの外で宣言されている(終了後の値が残る)こと。
    For {
        var: String,
        from: String,
        to: String,
        incl: bool,
        down: bool,
        step: String,
        outer: bool,
    },
    While(String),
    If(String),
    ElseIf(String),
    Else,
    End,
    Print {
        parts: Vec<Part>,
        nl: bool,
    },
    Todo(String),
    Return(String),
    Call(String),
    Break,
    Continue,
    /// `scanf("%d %lf", &n, &x);`。読めない所からは元の値を残す。
    Read {
        vars: Vec<(String, Ty)>,
    },
    /// `while (scanf("%d", &x) == 1) {`。全部読めた間だけ繰り返す。
    WhileRead {
        vars: Vec<(String, Ty)>,
    },
}

fn todo(out: &mut Vec<St>, rep: &mut Vec<String>, tag: &str, name: &str, i: usize, l: &str) {
    out.push(St::Todo(l.to_string()));
    rep.push(format!("{name}:{}: 未対応({tag}) `{l}`", i + 1));
}

fn split_args(s: &str) -> Vec<String> {
    let (mut v, mut cur, mut d, mut q) = (vec![], String::new(), 0i32, false);
    let mut prev = ' ';
    for c in s.chars() {
        if c == '"' && prev != '\\' {
            q = !q;
        }
        if !q && (c == '(' || c == '[' || c == '{') {
            d += 1;
        }
        if !q && (c == ')' || c == ']' || c == '}') {
            d -= 1;
        }
        if c == ',' && d == 0 && !q {
            v.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
        prev = c;
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

/// "...\n..." の文字列を、改行ごとに Print へ区切るための下ごしらえ。
fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\\"", "\"")
        .replace("\\\\", "\\")
}

fn push_prints(out: &mut Vec<St>, parts: Vec<Part>, nl_end: bool) {
    // Lit の中の改行で区切る
    let mut cur: Vec<Part> = vec![];
    for p in parts {
        match p {
            Part::Lit(t) => {
                let segs: Vec<&str> = t.split('\n').collect();
                for (k, s) in segs.iter().enumerate() {
                    if !s.is_empty() {
                        cur.push(Part::Lit(s.to_string()));
                    }
                    if k + 1 < segs.len() {
                        out.push(St::Print {
                            parts: std::mem::take(&mut cur),
                            nl: true,
                        });
                    }
                }
            }
            v => cur.push(v),
        }
    }
    if !cur.is_empty() || nl_end {
        out.push(St::Print {
            parts: cur,
            nl: nl_end,
        });
    }
}

fn block_line(l: &str, out: &mut Vec<St>) -> Option<String> {
    // 先頭の `}` を End/Else に。残りを返す。
    let t = l.trim();
    if let Some(r) = t.strip_prefix('}') {
        let r = r.trim();
        if r.is_empty() {
            out.push(St::End);
            return None;
        }
        if r.starts_with("else") {
            return Some(format!("}}{r}"));
        }
        out.push(St::End);
        return Some(r.to_string());
    }
    Some(t.to_string())
}

/// `break;` `continue;`、C の 1 行形式 `if (c) break;` を読む。ラベル付きは対象外。
fn loop_jump(l: &str) -> Option<(Option<String>, St)> {
    let re = crate::util::rxc(r"^(?:if\s*\((.*)\)\s*)?(break|continue)\s*;?$").unwrap();
    let c = re.captures(l)?;
    let st = if &c[2] == "break" {
        St::Break
    } else {
        St::Continue
    };
    Some((c.get(1).map(|m| m.as_str().trim().to_string()), st))
}

fn push_jump(out: &mut Vec<St>, cond: Option<String>, st: St) {
    match cond {
        Some(c) => out.extend([St::If(c), st, St::End]),
        None => out.push(st),
    }
}

/// 引数と文字列定数の `strcmp(a, b) == 0` / `!= 0` / `!strcmp(a, b)` を `==` / `!=` にする。
/// 大小の比較(`< 0` など)は変えない。
fn lower_strcmp(src: &str) -> String {
    let mut operand = r#"pl_arg\([^()]*\)|"(?:[^"\\]|\\.)*""#.to_string();
    for v in string_vars(src) {
        operand.push_str(&format!(r"|\b{v}\b"));
    }
    operand.push_str(&string_call_operands(src));
    let call = format!(r"\bstrcmp\s*\(\s*({operand})\s*,\s*({operand})\s*\)");
    let compared = crate::util::rxc(&format!(r"{call}\s*([=!]=)\s*0\b")).unwrap();
    let negated = crate::util::rxc(&format!(r"!\s*{call}")).unwrap();
    // 変数どうしの比較は、そのまま `a == b` にすると C のアドレス比較と区別できなくなるので、右辺に印を付ける
    let variable = crate::util::rxc(r"^[A-Za-z_]\w*$").unwrap();
    let equal = |a: &str, op: &str, b: &str| {
        if !b.starts_with('"')
            && (variable.is_match(a) && variable.is_match(b)
                || a.ends_with(')')
                || b.ends_with(')'))
        {
            format!("{a} {op} (pl_same({b}))")
        } else {
            format!("{a} {op} {b}")
        }
    };
    let src = compared.replace_all(src, |c: &regex::Captures| equal(&c[1], &c[3], &c[2]));
    negated
        .replace_all(&src, |c: &regex::Captures| equal(&c[1], "==", &c[2]))
        .into_owned()
}

/// 文字列変数・文字列定数・引数の `strlen(s)` を、C と同じくバイト数を返す `pl_len(s)` にする。
fn lower_strlen(src: &str) -> String {
    let mut operand = r#"pl_arg\([^()]*\)|"(?:[^"\\]|\\.)*""#.to_string();
    for v in string_vars(src) {
        operand.push_str(&format!(r"|\b{v}\b"));
    }
    operand.push_str(&string_call_operands(src));
    let call = crate::util::rxc(&format!(r"\bstrlen\s*\(\s*({operand})\s*\)")).unwrap();
    call.replace_all(src, "pl_len($1)").into_owned()
}

/// `sprintf` の書式を連結の式にする。扱うのは `%s`・`%c`・`%d`・`%ld`・`%lld`・`%x`・`%X`・`%u`・`%o`(`l`・`ll` 付きも)・
/// `%f`・`%lf`・`%e`・`%E`・`%g`・`%G`・`%%` と、フラグ(`-` `+` 空白 `0`)・幅・小数の桁(`%f` と `%s`)だけで、他(`*`・`#` など)は `None`。
fn format_expr(fmt: &str, args: &[String]) -> Option<String> {
    let text = crate::util::rxc(r#"^("(?:[^"\\]|\\.)*"|pl_arg\([^()]*\)|[A-Za-z_]\w*)$"#).unwrap();
    let spec = crate::util::rxc(r"%([-+ 0]*)(\d{0,3})(\.\d{0,3})?(lld|ld|d|llx|llX|lx|lX|x|X|llu|lu|u|llo|lo|o|lf|f|le|e|E|lg|g|G|s|c|%)?").unwrap();
    let (mut parts, mut lit, mut last, mut k) = (vec![], String::new(), 0, 0);
    for m in spec.captures_iter(fmt) {
        let w = m.get(0).unwrap();
        lit.push_str(&fmt[last..w.start()]);
        last = w.end();
        let (flags, width) = (&m[1], &m[2]);
        let prec = m.get(3).map_or("", |p| p.as_str());
        let conv = m.get(4)?.as_str();
        if conv == "%" {
            if w.as_str() != "%%" {
                return None;
            }
            lit.push('%');
            continue;
        }
        let a = args.get(k)?;
        k += 1;
        let plain = flags.is_empty() && width.is_empty() && prec.is_empty();
        let number = |helper: &str, c: &str| format!("{helper}(\"%{flags}{width}{prec}{c}\", {a})");
        let part = match conv {
            "c" if prec.is_empty() && flags.chars().all(|c| c == '-') => {
                // 文字定数は文字コードにして、式と同じく1バイトの文字にする
                let code = lower_chars(a);
                if code.starts_with('\'') {
                    return None;
                }
                let s = format!("pl_chr({code})");
                match width.parse::<u32>() {
                    Ok(n) => format!(
                        "pl_pad({s}, {}{n})",
                        if flags.is_empty() { "" } else { "-" }
                    ),
                    Err(_) => s,
                }
            }
            "x" | "X" | "lx" | "lX" | "llx" | "llX" | "u" | "lu" | "llu" | "o" | "lo" | "llo"
                if prec.is_empty() && flags.chars().all(|c| c == '-' || c == '0') =>
            {
                // 負の値は 2 の補数にしてから書く。`%u` はその値の10進
                let helper = if conv.len() == 1 {
                    "pl_fmtx"
                } else {
                    "pl_fmtlx"
                };
                let c = &conv[conv.len() - 1..];
                number(helper, if c == "u" { "d" } else { c })
            }
            "e" | "le" | "E" | "g" | "lg" | "G" => {
                let c = &conv[conv.len() - 1..];
                // Go の `%g` は桁を指定しないと最短表記になるので、C の既定の 6 桁を書く
                let p = match prec {
                    "" if c.eq_ignore_ascii_case("g") => ".6",
                    "." | ".0" if c.eq_ignore_ascii_case("g") => ".1",
                    p => p,
                };
                format!("pl_fmtf(\"%{flags}{width}{p}{c}\", {a})")
            }
            "s" if text.is_match(a) && flags.chars().all(|c| c == '-') => {
                // 幅と桁は C と同じくバイト数で数えるので、出力先の書式には任せない
                let mut s = a.clone();
                if !prec.is_empty() {
                    s = format!(
                        "pl_trunc({s}, {})",
                        prec[1..].parse::<u32>().unwrap_or(0) + 1
                    );
                }
                match width.parse::<u32>() {
                    Ok(n) => format!(
                        "pl_pad({s}, {}{n})",
                        if flags.is_empty() { "" } else { "-" }
                    ),
                    Err(_) => s,
                }
            }
            "d" if plain => format!("pl_itoa({a})"),
            "d" if prec.is_empty() => number("pl_fmtd", "d"),
            "ld" | "lld" if prec.is_empty() => number("pl_fmtl", "d"),
            "f" | "lf" => number("pl_fmtf", "f"),
            _ => return None,
        };
        if !lit.is_empty() {
            parts.push(format!("\"{}\"", std::mem::take(&mut lit)));
        }
        parts.push(part);
    }
    lit.push_str(&fmt[last..]);
    if !lit.is_empty() || parts.is_empty() {
        parts.push(format!("\"{lit}\""));
    }
    let mut it = parts.into_iter();
    let first = it.next()?;
    (k == args.len()).then(|| it.fold(first, |a, b| format!("pl_cat({a}, {b})")))
}

/// `c2f` 用: `%-4d`・`%04d`・`%+d`・`% d`(`int` と `long`)を、値を文字列にする補助関数 `rs_fmtd` の `%s` に置き換える。
/// 幅だけの `%5d` も、Fortran の `i5` はあふれると `*` になるので同じ補助関数にする。対象が無ければ `None`。
fn f_flagged_ints(fmt: &str, args: &[String]) -> Option<(String, Vec<String>)> {
    let spec = crate::util::rxc(r"%([-+ 0#]*)(\d*|\*)(\.\d*|\.\*)?((?:ll|l)?)([a-zA-Z%])").unwrap();
    let (mut out, mut args, mut last, mut k, mut found) =
        (String::new(), args.to_vec(), 0, 0, false);
    for c in spec.captures_iter(fmt) {
        let w = c.get(0).unwrap();
        out.push_str(&fmt[last..w.start()]);
        last = w.end();
        if &c[5] == "%" {
            out.push_str(w.as_str());
            continue;
        }
        let flags = &c[1];
        if !(flags.is_empty() && c[2].is_empty())
            && matches!(&c[5], "d" | "i")
            && c.get(3).is_none()
            && !flags.contains('#')
            && &c[2] != "*"
            && c[2].len() <= 3
        {
            let a = args.get(k)?;
            let bits = [('-', 1), ('0', 2), ('+', 4), (' ', 8)]
                .iter()
                .filter(|(f, _)| flags.contains(*f))
                .map(|(_, b)| b)
                .sum::<i32>();
            let width = c[2].parse::<u32>().unwrap_or(0);
            args[k] = format!("rs_fmtd((long)({a}), {width}, {bits})");
            out.push_str("%s");
            found = true;
        } else {
            out.push_str(w.as_str());
        }
        k += 1;
    }
    out.push_str(&fmt[last..]);
    found.then_some((out, args))
}

/// `printf` の書式のうち、出力先の書式にそのまま写すと C と結果が違う(か読めない)ものがあるか。
/// フラグ、`%c`・`%x`・`%u`・`%o`・`%e`・`%G`、`%s` の幅と桁、`%g` の桁。
fn needs_format_expr(fmt: &str) -> bool {
    let spec = crate::util::rxc(r"%([-+ 0#]*)(\d*|\*)(\.\d*|\.\*)?(?:ll|l)?([a-zA-Z%])").unwrap();
    let found = spec.captures_iter(fmt).any(|c| {
        let sized = !c[2].is_empty() || c.get(3).is_some();
        match &c[4] {
            "%" => false,
            "c" | "x" | "X" | "u" | "o" | "e" | "E" | "G" => true,
            "s" => sized || !c[1].is_empty(),
            "g" => c.get(3).is_some() || !c[1].is_empty(),
            _ => !c[1].is_empty(),
        }
    });
    found
}

/// ASCII の文字定数(`'a'` `'\n'` `'\0'` など)を、その文字コードの整数にする。
/// 文字列とコメントの中は変えない。ASCII 以外と、ほかのエスケープはそのまま残す。
fn lower_chars(src: &str) -> String {
    let re = crate::util::rxc(
        r#"//[^\n]*|/\*(?s:.*?)\*/|"(?:[^"\\\n]|\\.)*"|'(\\[ntr0\\'"]|[ -&(-\[\]-~])'"#,
    )
    .unwrap();
    re.replace_all(src, |c: &regex::Captures| {
        match c.get(1).map(|m| m.as_str()) {
            None => c[0].to_string(),
            Some(r"\n") => "10".into(),
            Some(r"\t") => "9".into(),
            Some(r"\r") => "13".into(),
            Some(r"\0") => "0".into(),
            Some(s) => s.bytes().last().unwrap_or(0).to_string(),
        }
    })
    .into_owned()
}

/// 関数の中の `unsigned`(32 ビット)の変数を `long` にし、書き込みのたびに下位 32 ビットを取る。
/// 値が C と同じになると言える使い方(書き込み、`printf`、`if`・`while` の条件、`unsigned` の引数への受け渡し)だけの変数・引数と、結果を `unsigned` の変数へ入れるだけの戻り値が対象で、それ以外は変えない(TODO のまま)。
fn lower_unsigned(src: &str) -> String {
    // 引数に `unsigned` を持つ関数と、その位置
    let signature = unsigned_signature();
    let takes: Vec<(String, Vec<bool>)> = src
        .lines()
        .filter_map(|l| {
            signature.captures(l).map(|c| {
                (
                    c[2].to_string(),
                    c[3].split(',')
                        .map(|p| unsigned_param(p).is_some())
                        .collect(),
                )
            })
        })
        .collect();
    // `unsigned` を返す関数は、すべての呼び出しが `unsigned` の変数への代入か、`printf` の `%u` などの引数である場合だけ扱う
    let returns: Vec<String> = src
        .lines()
        .filter_map(|l| signature.captures(l).filter(|c| c[1].contains("unsigned") && c[1].find("unsigned") < c[1].find(&c[2])).map(|c| c[2].to_string()))
        .filter(|f| {
            let call = crate::util::rxc(&format!(r"\b{f}[ \t]*\(")).unwrap();
            let assigned = crate::util::rxc(&format!(r"^[ \t]*(unsigned(?:[ \t]+int)?[ \t]+)?([A-Za-z_]\w*)[ \t]*=[ \t]*{f}[ \t]*\([^()]*\)[ \t]*;")).unwrap();
            src.lines().filter(|l| call.is_match(l)).all(|l| {
                signature.captures(l).is_some_and(|c| &c[2] == f.as_str())
                    || printed_only(l, f)
                    || assigned.captures(l).is_some_and(|c| c.get(1).is_some() || crate::util::rxc(&format!(r"\bunsigned(?:[ \t]+int)?[ \t]+{}\b", &c[2])).unwrap().is_match(src))
            })
        })
        .collect();
    let functions = Functions { takes, returns };
    let strings = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap();
    let (mut out, mut unit, mut depth) = (Vec::<String>::new(), Vec::<&str>::new(), 0i32);
    for line in src.split('\n') {
        unit.push(line);
        let bare = strings.replace_all(line.split("//").next().unwrap_or(""), "");
        let (open, close) = (
            bare.matches('{').count() as i32,
            bare.matches('}').count() as i32,
        );
        depth += open - close;
        if depth <= 0 && close > 0 {
            let hoisted = hoist_unsigned_counters(&unit);
            out.push(unsigned_in(
                &hoisted.iter().map(String::as_str).collect::<Vec<_>>(),
                &functions,
            ));
            unit.clear();
            depth = 0;
        }
    }
    if !unit.is_empty() {
        out.push(unit.join("\n"));
    }
    out.join("\n")
}

/// 1 行の `printf` を、書式の前・書式・引数・後ろに分ける。引数は括弧の外のカンマで区切る。
fn printf_parts(line: &str) -> Option<(String, String, Vec<String>, String)> {
    let print = crate::util::rxc(r#"^([ \t]*printf[ \t]*\([ \t]*)"((?:[^"\\]|\\.)*)"[ \t]*,(.*)\)[ \t]*;([ \t\r]*(?://.*)?)$"#).unwrap();
    let c = print.captures(line)?;
    if c[3].contains(['"', '\'']) {
        return None;
    }
    let (mut args, mut current, mut depth) = (Vec::new(), String::new(), 0i32);
    for ch in c[3].chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                args.push(std::mem::take(&mut current).trim().to_string());
                continue;
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
        current.push(ch);
    }
    args.push(current.trim().to_string());
    (depth == 0).then(|| (c[1].to_string(), c[2].to_string(), args, c[4].to_string()))
}

/// `printf` の書式の指定。
fn printf_spec() -> Regex {
    crate::util::rxc(r"%([-+ 0#]*\d*(?:\.\d*)?)((?:ll|l)?)([a-zA-Z%])").unwrap()
}

/// `printf` の行で、`f` の呼び出しがすべて「引数そのもの」で、書式が `%u`・`%x`・`%X`・`%o` か。
fn printed_only(line: &str, f: &str) -> bool {
    let Some((_, format, args, _)) = printf_parts(line) else {
        return false;
    };
    let conversions: Vec<String> = printf_spec()
        .captures_iter(&format)
        .filter(|c| &c[3] != "%")
        .map(|c| c[3].to_string())
        .collect();
    let call = crate::util::rxc(&format!(r"\b{f}[ \t]*\(")).unwrap();
    let whole = crate::util::rxc(&format!(r"^{f}[ \t]*\([^()]*\)$")).unwrap();
    conversions.len() == args.len()
        && args.iter().zip(&conversions).all(|(a, s)| {
            !call.is_match(a) || (whole.is_match(a) && matches!(s.as_str(), "u" | "x" | "X" | "o"))
        })
}

/// `void`・`int`・`unsigned` を返す関数の定義の行。
fn unsigned_signature() -> Regex {
    crate::util::rxc(r"^((?:static[ \t]+)?(?:void|int|unsigned(?:[ \t]+int)?)[ \t]+(\w+)[ \t]*\()([^()]*)(\)[ \t]*\{[ \t\r]*)$").unwrap()
}

/// `lower_unsigned` が調べた関数: `unsigned` の引数の位置と、`unsigned` を返す関数の名前。
struct Functions {
    takes: Vec<(String, Vec<bool>)>,
    returns: Vec<String>,
}

/// `f(a, b)` の形の値で、`f` が `unsigned` を返す関数。引数の `unsigned` の変数は、`unsigned` の引数の位置だけ。
fn unsigned_call(e: &str, names: &[String], functions: &Functions) -> Option<String> {
    let call = crate::util::rxc(r"^([A-Za-z_]\w*)[ \t]*\(([^()]*)\)$").unwrap();
    let c = call.captures(e.trim())?;
    (functions.returns.iter().any(|f| f == &c[1])
        && unsigned_arguments(&c[1], &c[2], names, functions))
    .then(|| e.trim().to_string())
}

/// 呼び出しの引数のうち `unsigned` の変数を含むものが、変数そのもので `unsigned` の引数の位置にあるか。
fn unsigned_arguments(f: &str, args: &str, names: &[String], functions: &Functions) -> bool {
    let positions = functions.takes.iter().find(|t| t.0 == f).map(|t| &t.1);
    args.split(',').enumerate().all(|(i, a)| {
        let a = a.trim();
        let mentions = names
            .iter()
            .any(|n| crate::util::rxc(&format!(r"\b{n}\b")).unwrap().is_match(a));
        !mentions
            || (names.iter().any(|n| n == a) && positions.and_then(|p| p.get(i)) == Some(&true))
    })
}

/// `unsigned x`・`unsigned int x` の形の引数なら、その名前。
fn unsigned_param(p: &str) -> Option<&str> {
    let name = p
        .trim()
        .strip_prefix("unsigned")?
        .strip_prefix([' ', '\t'])?
        .trim_start();
    let name = name.strip_prefix("int ").map_or(name, str::trim_start);
    (!name.is_empty()
        && name != "int"
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    .then_some(name)
}

/// `for (unsigned j = ..)` の宣言を関数の先頭へ移す。`j` を使うのが、その宣言をした繰り返しの中だけの場合に限る。
fn hoist_unsigned_counters(unit: &[&str]) -> Vec<String> {
    let inline = crate::util::rxc(r"^([ \t]*for[ \t]*\([ \t]*)unsigned(?:[ \t]+int)?[ \t]+([A-Za-z_]\w*)([ \t]*=.*\{[ \t\r]*(?://.*)?)$").unwrap();
    let mut lines: Vec<String> = unit.iter().map(|l| l.to_string()).collect();
    let bare: Vec<String> = unit.iter().map(|l| bare_code(l)).collect();
    let Some(header) = bare.iter().position(|l| l.contains('{')) else {
        return lines;
    };
    let mut names: Vec<String> = unit
        .iter()
        .filter_map(|l| inline.captures(l).map(|c| c[2].to_string()))
        .collect();
    names.dedup();
    let mut declarations: Vec<String> = vec![];
    for name in names {
        if declarations
            .iter()
            .any(|d| d.ends_with(&format!(" {name};")))
        {
            continue;
        }
        let mut inside = vec![false; unit.len()];
        for (i, line) in unit.iter().enumerate() {
            if inline.captures(line).is_some_and(|c| c[2] == name) {
                let mut depth = 0i32;
                for (k, l) in bare.iter().enumerate().skip(i) {
                    inside[k] = true;
                    depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
                    if depth <= 0 {
                        break;
                    }
                }
            }
        }
        let word = crate::util::rxc(&format!(r"\b{name}\b")).unwrap();
        // 文字列は `bare_code` で除いてある
        if bare
            .iter()
            .zip(&inside)
            .any(|(l, inside)| !inside && !l.starts_with('#') && word.is_match(l))
        {
            continue;
        }
        for line in &mut lines {
            if let Some(c) = inline.captures(line).filter(|c| c[2] == name) {
                *line = format!("{}{name}{}", &c[1], &c[3]);
            }
        }
        declarations.push(format!("    unsigned {name};"));
    }
    lines.splice(header + 1..header + 1, declarations);
    lines
}

/// 関数 1 つ分の `lower_unsigned`。変数を 1 つ外すと別の行が読めなくなるので、変わらなくなるまで繰り返す。
fn unsigned_in(unit: &[&str], functions: &Functions) -> String {
    let decl = crate::util::rxc(r"^[ \t]+unsigned(?:[ \t]+int)?[ \t]+([A-Za-z_]\w*)[ \t]*(?:=[ \t]*[^;,{]+)?;[ \t\r]*(?://.*)?$").unwrap();
    let mut names: Vec<String> = unit
        .iter()
        .filter_map(|l| decl.captures(l).map(|c| c[1].to_string()))
        .collect();
    let signature = unsigned_signature();
    for c in unit.iter().filter_map(|l| signature.captures(l)) {
        names.extend(
            c[3].split(',')
                .filter_map(unsigned_param)
                .map(str::to_string),
        );
    }
    let mut returner = unit
        .iter()
        .filter_map(|l| signature.captures(l))
        .any(|c| functions.returns.iter().any(|f| f == &c[2]));
    let returned =
        crate::util::rxc(r"^([ \t]*return[ \t]+)([^;]+?)[ \t]*;([ \t\r]*(?://.*)?)$").unwrap();
    'again: loop {
        let words: Vec<Regex> = names
            .iter()
            .map(|n| crate::util::rxc(&format!(r"\b{n}\b")).unwrap())
            .collect();
        let (mut lines, mut bad) = (Vec::<String>::new(), Vec::<String>::new());
        for line in unit {
            // `unsigned` を返す関数は、定義の行と `return` を書き換える。読めない `return` があれば型を変えない
            if returner {
                if let Some(c) = returned.captures(line) {
                    let Some(value) = unsigned_call(&c[2], &names, functions)
                        .or_else(|| unsigned_value(&c[2], &names, unit))
                    else {
                        returner = false;
                        continue 'again;
                    };
                    lines.push(format!("{}{value};{}", &c[1], &c[3]));
                    continue;
                }
                if let Some(c) = signature.captures(line) {
                    let head = crate::util::rxc(r"unsigned(?:[ \t]+int)?")
                        .unwrap()
                        .replace(&c[1], "long")
                        .into_owned();
                    let line = format!("{head}{}{}", &c[3], &c[4]);
                    match unsigned_line(&line, &names, unit, functions) {
                        Some(new) => lines.push(new),
                        None => lines.push(line),
                    }
                    continue;
                }
            }
            // `#include <stdio.h>` の `h` などは変数ではない
            let bare = crate::util::rxc(r#"^[ \t]*#.*|"(?:[^"\\]|\\.)*"|//.*"#)
                .unwrap()
                .replace_all(line, "\"\"");
            let used: Vec<&String> = names
                .iter()
                .zip(&words)
                .filter(|(_, w)| w.is_match(&bare))
                .map(|(n, _)| n)
                .collect();
            if used.is_empty() {
                // `unsigned` を返す関数を表示する行は、書式を 64 ビット用にする
                if functions.returns.iter().any(|f| {
                    crate::util::rxc(&format!(r"\b{f}[ \t]*\("))
                        .unwrap()
                        .is_match(&bare)
                }) && printf_parts(line).is_some()
                {
                    if let Some(new) = unsigned_line(line, &names, unit, functions) {
                        lines.push(new);
                        continue;
                    }
                }
                lines.push(line.to_string());
                continue;
            }
            match unsigned_line(line, &names, unit, functions) {
                Some(new) => lines.push(new),
                None => {
                    bad.extend(used.into_iter().cloned());
                    lines.push(line.to_string());
                }
            }
        }
        if bad.is_empty() {
            return lines.join("\n");
        }
        names.retain(|n| !bad.contains(n));
    }
}

/// `unsigned` の変数を使う 1 行の書き換え。読めない使い方なら `None`。
fn unsigned_line(
    line: &str,
    names: &[String],
    unit: &[&str],
    functions: &Functions,
) -> Option<String> {
    // 引数: `long` にして、関数の先頭で C と同じ下位 32 ビットにする
    if let Some(c) = unsigned_signature().captures(line).or_else(|| {
        crate::util::rxc(
            r"^((?:static[ \t]+)?long[ \t]+(\w+)[ \t]*\()([^()]*)(\)[ \t]*\{[ \t\r]*)$",
        )
        .unwrap()
        .captures(line)
    }) {
        let mut masks = String::new();
        let params: Vec<String> = c[3]
            .split(',')
            .map(
                |p| match unsigned_param(p).filter(|n| names.iter().any(|m| m == n)) {
                    Some(n) => {
                        masks.push_str(&format!("\n    {n} = {};", unsigned_wrap(n)));
                        format!("long {n}")
                    }
                    None => p.trim().to_string(),
                },
            )
            .collect();
        return Some(format!("{}{}{}{masks}", &c[1], params.join(", "), &c[4]));
    }
    // 呼び出しの文: 変数は、`unsigned` の引数の位置にそのまま渡す形だけ
    let call =
        crate::util::rxc(r"^[ \t]*([A-Za-z_]\w*)[ \t]*\(([^()]*)\)[ \t]*;[ \t\r]*(?://.*)?$")
            .unwrap();
    if let Some(c) = call.captures(line) {
        if functions.takes.iter().any(|t| t.0 == c[1]) {
            return unsigned_arguments(&c[1], &c[2], names, functions).then(|| line.to_string());
        }
    }
    let decl = crate::util::rxc(r"^([ \t]+)unsigned(?:[ \t]+int)?[ \t]+([A-Za-z_]\w*)[ \t]*(?:=[ \t]*([^;,{]+?))?[ \t]*;([ \t\r]*(?://.*)?)$").unwrap();
    if let Some(c) = decl.captures(line) {
        let init = match c.get(3) {
            Some(e) => format!(
                " = {}",
                unsigned_call(e.as_str(), names, functions).or_else(|| unsigned_value(
                    e.as_str(),
                    names,
                    unit
                ))?
            ),
            None => String::new(),
        };
        return names
            .iter()
            .any(|n| n == &c[2])
            .then(|| format!("{}long {}{init};{}", &c[1], &c[2], &c[4]));
    }
    let step = crate::util::rxc(r"^([ \t]*)(?:([A-Za-z_]\w*)[ \t]*(\+\+|--)|(\+\+|--)[ \t]*([A-Za-z_]\w*))[ \t]*;([ \t\r]*(?://.*)?)$").unwrap();
    if let Some(c) = step.captures(line) {
        let v = c.get(2).or_else(|| c.get(5))?.as_str();
        let op = &c.get(3).or_else(|| c.get(4))?.as_str()[..1];
        return names.iter().any(|n| n == v).then(|| {
            format!(
                "{}{v} = {};{}",
                &c[1],
                unsigned_wrap(&format!("{v} {op} ((long)1)")),
                &c[6]
            )
        });
    }
    let assign = crate::util::rxc(r"^([ \t]*)([A-Za-z_]\w*)[ \t]*(\+|-|\*|/|%|\^|&|\||>>|<<)?=[ \t]*([^=;][^;]*?)[ \t]*;([ \t\r]*(?://.*)?)$").unwrap();
    if let Some(c) = assign.captures(line) {
        let v = &c[2];
        if !names.iter().any(|n| n == v) {
            return None;
        }
        let value = match c.get(3).map(|m| m.as_str()) {
            None => unsigned_call(&c[4], names, functions)
                .or_else(|| unsigned_value(&c[4], names, unit))?,
            Some(op @ ("/" | "%" | ">>")) => {
                unsigned_value(&format!("{v} {op} {}", &c[4]), names, unit)?
            }
            // `<<` は 64 ビットをはみ出すことがあるので扱わない
            Some("<<") => return None,
            Some(op) => unsigned_value(&format!("{v} {op} ({})", &c[4]), names, unit)?,
        };
        return Some(format!("{}{v} = {value};{}", &c[1], &c[5]));
    }
    if line.trim_start().starts_with("for") {
        return unsigned_for(line, names, unit);
    }
    let condition = crate::util::rxc(r"^([ \t]*(?:\}[ \t]*)?(?:else[ \t]+)?(?:if|while)[ \t]*\()(.*)(\)[ \t]*\{[ \t\r]*(?://.*)?)$").unwrap();
    if let Some(c) = condition.captures(line) {
        return Some(format!(
            "{}{}{}",
            &c[1],
            unsigned_condition(&c[2], names, unit)?,
            &c[3]
        ));
    }
    // `printf` の引数は、変数そのものか `v / 7` のような形、または `unsigned` を返す関数の呼び出しで、
    // 書式が `%u`・`%x`・`%X`・`%o` のものだけ
    let (head, format, args, tail) = printf_parts(line)?;
    let single = crate::util::rxc(r"^([A-Za-z_]\w*)(?:[ \t]*(?:/|%|>>)[ \t]*[1-9]\d*)?$").unwrap();
    if args.iter().any(|a| {
        a.contains('(')
            && unsigned_call(a, names, functions).is_none()
            && names
                .iter()
                .any(|n| crate::util::rxc(&format!(r"\b{n}\b")).unwrap().is_match(a))
    }) {
        return None;
    }
    let (mut k, mut ok) = (0, true);
    let format = printf_spec().replace_all(&format, |s: &regex::Captures| {
        if &s[3] == "%" {
            return s[0].to_string();
        }
        let arg = args.get(k).map_or("", |a| a.as_str());
        k += 1;
        let ours = single
            .captures(arg)
            .is_some_and(|a| names.iter().any(|n| n == &a[1]))
            || unsigned_call(arg, names, functions).is_some();
        let mentions = names.iter().any(|n| {
            crate::util::rxc(&format!(r"\b{n}\b"))
                .unwrap()
                .is_match(arg)
        });
        if ours && matches!(&s[3], "u" | "x" | "X" | "o") {
            return format!("%{}l{}", &s[1], &s[3]);
        }
        ok &= !mentions;
        s[0].to_string()
    });
    (ok && k == args.len()).then(|| format!("{head}\"{format}\", {});{tail}", args.join(", ")))
}

/// `unsigned` の変数を使う `for`。回り込みが起きないと言える形だけ。
/// 数え上げは `v < B`(`<=` は定数)で `v++`、定数の増分は `B` も定数。数え下げは `v > B`(`>=` は 1 以上の定数)で
/// `v--`、定数の減分は `B` も定数。`A`・`B` は負でない定数か `unsigned` の変数。
fn unsigned_for(line: &str, names: &[String], unit: &[&str]) -> Option<String> {
    let header = crate::util::rxc(r"^([ \t]*for[ \t]*\([ \t]*)(unsigned(?:[ \t]+int)?[ \t]+|int[ \t]+)?([A-Za-z_]\w*)[ \t]*=[ \t]*(\w+)[ \t]*;[ \t]*([A-Za-z_]\w*)[ \t]*(<=?|>=?)[ \t]*(\w+)[ \t]*;[ \t]*(?:([A-Za-z_]\w*)[ \t]*(\+\+|--|\+=|-=)[ \t]*(\d*)|(\+\+|--)[ \t]*([A-Za-z_]\w*))[ \t]*(\)[ \t]*\{[ \t\r]*(?://.*)?)$").unwrap();
    let c = header.captures(line)?;
    let v = &c[3];
    if &c[5] != v || c.get(8).or_else(|| c.get(12))?.as_str() != v {
        return None;
    }
    let op = c.get(9).or_else(|| c.get(11))?.as_str();
    let amount = c.get(10).map_or("", |m| m.as_str());
    if op.ends_with('=') == amount.is_empty() {
        return None;
    }
    let ours = |s: &str| names.iter().any(|n| n == s);
    let constant = |s: &str| {
        let digits = s.trim_end_matches(['u', 'U']);
        (digits == "0" || !digits.starts_with('0'))
            .then(|| digits.parse::<u32>().ok())
            .flatten()
    };
    let bound = |s: &str| -> Option<String> {
        if ours(s) {
            return Some(s.to_string());
        }
        let n = constant(s)?;
        Some(if n <= i32::MAX as u32 {
            n.to_string()
        } else {
            format!("{n}L")
        })
    };
    let (start, end) = (bound(&c[4])?, bound(&c[7])?);
    let (compare, limit) = (&c[6], constant(&c[7]));
    let up = op.starts_with('+');
    if up != compare.starts_with('<') {
        return None;
    }
    let step: u32 = if amount.is_empty() {
        1
    } else {
        amount
            .parse()
            .ok()
            .filter(|n| *n > 0 && !amount.starts_with('0'))?
    };
    // 繰り返しの中で `v` がとる最後の値の次が、32 ビットに収まるか
    let safe = match (compare, limit) {
        ("<", Some(n)) => u64::from(n) + u64::from(step) <= u64::from(u32::MAX) + 1,
        ("<=", Some(n)) => u64::from(n) + u64::from(step) <= u64::from(u32::MAX),
        (">", Some(n)) => u64::from(n) + 1 >= u64::from(step),
        (">=", Some(n)) => n >= step,
        ("<" | ">", None) => step == 1,
        _ => false,
    };
    if !safe {
        return None;
    }
    let kind = c.get(2).map(|m| m.as_str());
    // `int` の変数と `unsigned` の上限の比較は、0 以上の定数から数え上げる場合は同じになる。
    // `for` の中で `unsigned` を宣言する形は扱わない
    let declared = match kind {
        Some(k) if k.starts_with("unsigned") || ours(v) => return None,
        Some(k) => k,
        None => "",
    };
    if !ours(v) && constant(&c[4]).is_none() {
        return None;
    }
    // 本体で書き換える変数は、回り込みが起きないと言えない
    let write = crate::util::rxc(&format!(
        r"\b{v}[ \t]*(?:[-+*/%&|^]|<<|>>)?=(?:[^=]|$)|\b{v}[ \t]*(?:\+\+|--)|(?:\+\+|--)[ \t]*{v}\b"
    ))
    .unwrap();
    let declaration = crate::util::rxc(&format!(
        r"^[ \t]*(?:unsigned(?:[ \t]+int)?|int)[ \t]+{v}\b"
    ))
    .unwrap();
    if unit.iter().any(|l| {
        !l.trim_start().starts_with("for") && !declaration.is_match(l) && write.is_match(l)
    }) {
        return None;
    }
    let next = if amount.is_empty() {
        format!("{v}{op}")
    } else {
        format!("{v} {op} {step}")
    };
    Some(format!(
        "{}{declared}{v} = {start}; {v} {compare} {end}; {next}{}",
        &c[1], &c[13]
    ))
}

/// `unsigned` の変数を使う条件。`&&`・`||` で区切った各項が、比較か、値そのもの(0 かどうか)の形だけ。
fn unsigned_condition(cond: &str, names: &[String], unit: &[&str]) -> Option<String> {
    let joint = crate::util::rxc(r"&&|\|\|").unwrap();
    let compare =
        crate::util::rxc(r"^(.*?[^<>=! \t])[ \t]*(==|!=|<=|>=|<|>)[ \t]*([^<>=].*)$").unwrap();
    let ours = |s: &str| {
        names
            .iter()
            .any(|n| crate::util::rxc(&format!(r"\b{n}\b")).unwrap().is_match(s))
    };
    let term = |t: &str| -> Option<String> {
        if !ours(t) {
            return Some(t.to_string());
        }
        let t = t.trim();
        match compare.captures(t) {
            Some(c) => Some(format!(
                "{} {} {}",
                unsigned_side(&c[1], names, unit)?,
                &c[2],
                unsigned_side(&c[3], names, unit)?
            )),
            None => unsigned_side(t, names, unit),
        }
    };
    let (mut out, mut last) = (String::new(), 0);
    for m in joint.find_iter(cond) {
        out.push_str(&format!(
            "{} {} ",
            term(&cond[last..m.start()])?,
            m.as_str()
        ));
        last = m.end();
    }
    out.push_str(&term(&cond[last..])?);
    Some(out)
}

/// 比較の片側。`unsigned` の変数(と `/`・`%`・`>>` 定数)、負でない定数、同じ関数の `int` の変数(C と同じく符号なしにする)。
fn unsigned_side(s: &str, names: &[String], unit: &[&str]) -> Option<String> {
    let s = s.trim();
    let value = crate::util::rxc(r"^([A-Za-z_]\w*)(?:[ \t]*(/|%|>>)[ \t]*([1-9]\d*))?$").unwrap();
    if let Some(c) = value.captures(s) {
        if names.iter().any(|n| n == &c[1]) {
            return Some(s.to_string());
        }
        let integer = crate::util::rxc(&format!(r"(?:^|[(,{{;])[ \t]*(?:signed[ \t]+)?int[ \t]+(?:[^;()=]*,[ \t]*)?{}\b[ \t]*(?:[=;,)]|$)", &c[1])).unwrap();
        return (c.get(2).is_none() && unit.iter().any(|l| integer.is_match(l)))
            .then(|| format!("(((long){s}) & 4294967295L)"));
    }
    let number = crate::util::rxc(r"^(\d+)[uU]?$").unwrap();
    let n: u32 = number.captures(s)?[1].parse().ok()?;
    (!s.starts_with('0') || n == 0).then(|| {
        if n <= i32::MAX as u32 {
            n.to_string()
        } else {
            format!("{n}L")
        }
    })
}

/// 下位 32 ビットを取る式。
fn unsigned_wrap(e: &str) -> String {
    format!("(({e}) & 4294967295L)")
}

/// `unsigned` の変数へ入れる値。`+ - * ^ & |` だけの式は、最後に下位 32 ビットを取れば C と同じ値になる。
/// `/`・`%`・`>>` は、`unsigned` の変数と正の定数の形だけ。ほかの名前は同じ関数の `int` か `long` に限る。
fn unsigned_value(e: &str, names: &[String], unit: &[&str]) -> Option<String> {
    let single = crate::util::rxc(r"^([A-Za-z_]\w*)[ \t]*(/|%|>>)[ \t]*([1-9]\d*)$").unwrap();
    if let Some(c) = single.captures(e) {
        return names
            .iter()
            .any(|n| n == &c[1])
            .then(|| format!("{} {} {}", &c[1], &c[2], &c[3]));
    }
    let token =
        crate::util::rxc(r"[ \t]+|(0[xX][0-9a-fA-F]+|\d+)[uUlL]*|([A-Za-z_]\w*)|[-+*^&|()]")
            .unwrap();
    let (mut out, mut last) = (String::new(), 0);
    for c in token.captures_iter(e) {
        let m = c.get(0)?;
        if m.start() != last {
            return None;
        }
        last = m.end();
        if let Some(number) = c.get(1) {
            let n = number.as_str();
            // 16 進と 8 進は 10 進にそろえる
            let value = match n.strip_prefix("0x").or_else(|| n.strip_prefix("0X")) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None if n.len() > 1 && n.starts_with('0') => u32::from_str_radix(n, 8).ok()?,
                None => n.parse::<u32>().ok()?,
            };
            // `int` に入る定数はキャストで 64 ビットにする(`c2f` は小さい `L` 付きの定数を 4 バイトで書く)
            if value <= i32::MAX as u32 {
                out.push_str(&format!("((long){value})"));
            } else {
                out.push_str(&format!("{value}L"));
            }
        } else if let Some(name) = c.get(2) {
            let name = name.as_str();
            if names.iter().any(|n| n == name) {
                out.push_str(name);
            } else {
                let integer = crate::util::rxc(&format!(
                    r"\b(?:int|long)[ \t]+(?:[^;()=]*,[ \t]*)?{name}\b[ \t]*(?:[=;,)]|$)"
                ))
                .unwrap();
                if !unit.iter().any(|l| integer.is_match(l))
                    || e[m.end()..].trim_start().starts_with(['(', '['])
                {
                    return None;
                }
                out.push_str(&format!("((long){name})"));
            }
        } else {
            out.push_str(m.as_str());
        }
    }
    (last == e.len() && !out.is_empty()).then(|| unsigned_wrap(&out))
}

/// 1 行の `putchar(x);` を `printf("%c", x);` にする。
fn lower_putchar(src: &str) -> String {
    let re = crate::util::rxc(r"(?m)^([ \t]*)putchar[ \t]*\((.*)\)[ \t]*;[ \t\r]*$").unwrap();
    re.replace_all(src, "${1}printf(\"%c\", ${2});")
        .into_owned()
}

/// 1 文字の変数(`char c;` `signed char c = x;`)を `int` にし、書き込みを `pl_char(..)`(C の符号つき
/// 8 ビットへの回り込み)にする。読めない形の書き込みがある変数は変えない(TODO のまま)。
fn lower_char_vars(src: &str) -> String {
    let mut out: Vec<String> = vec![];
    let mut unit: Vec<&str> = vec![];
    let mut depth = 0i32;
    let strings = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap();
    for line in src.split('\n') {
        unit.push(line);
        let bare = strings.replace_all(line.split("//").next().unwrap_or(""), "");
        let (open, close) = (
            bare.matches('{').count() as i32,
            bare.matches('}').count() as i32,
        );
        depth += open - close;
        if depth <= 0 && close > 0 {
            out.push(char_vars_in(&unit.join("\n")));
            unit.clear();
            depth = 0;
        }
    }
    if !unit.is_empty() {
        out.push(unit.join("\n"));
    }
    out.join("\n")
}

/// `v` への書き込みを `pl_char(..)` にする。読めない形の書き込みがあれば `None`。
fn wrap_char_writes(unit: &str, v: &str, decl: &Regex) -> Option<String> {
    let other = crate::util::rxc(&format!(
        r"\b(?:int|long|double|float|bool|unsigned[ \t]+char)[ \t]+{v}\b|(?m:^|[^&])&[ \t]*{v}\b"
    ))
    .unwrap();
    if other.is_match(unit) {
        return None;
    }
    let write = crate::util::rxc(&format!(
        r"\b{v}[ \t]*(?:[-+*/%&|^]|<<|>>)?=(?:[^=]|$)|\b{v}[ \t]*(?:\+\+|--)|(?:\+\+|--)[ \t]*{v}\b"
    ))
    .unwrap();
    let assign = crate::util::rxc(&format!(
        r"^([ \t]*){v}[ \t]*([-+*]?)=[ \t]*([^=;][^;]*);([ \t\r]*(?://.*)?)$"
    ))
    .unwrap();
    let step = crate::util::rxc(&format!(
        r"^([ \t]*)(?:{v}[ \t]*(\+\+|--)|(\+\+|--)[ \t]*{v})[ \t]*;([ \t\r]*(?://.*)?)$"
    ))
    .unwrap();
    let text = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap();
    let lines: Option<Vec<String>> = unit
        .split('\n')
        .map(|l| {
            if let Some(d) = decl.captures(l).filter(|d| &d[2] == v) {
                Some(match d.get(3) {
                    Some(init) => {
                        format!("{}int {v} = pl_char({});{}", &d[1], init.as_str(), &d[4])
                    }
                    None => format!("{}int {v};{}", &d[1], &d[4]),
                })
            } else if !write.is_match(&text.replace_all(l, "\x22\x22"))
                || l.trim_start().starts_with("for")
            {
                Some(l.to_string())
            } else if let Some(a) = assign.captures(l) {
                let value = if a[2].is_empty() {
                    a[3].to_string()
                } else {
                    format!("{v} {} ({})", &a[2], &a[3])
                };
                Some(format!("{}{v} = pl_char({value});{}", &a[1], &a[4]))
            } else {
                step.captures(l).map(|s| {
                    let op = s.get(2).or(s.get(3)).map_or("++", |m| m.as_str());
                    format!("{}{v} = pl_char({v} {} 1);{}", &s[1], &op[..1], &s[4])
                })
            }
        })
        .collect();
    lines.map(|l| l.join("\n"))
}

/// 関数の `char` の引数は `int` にして入口で回り込ませ、`char` の戻り値は `return` で回り込ませる。
fn char_signature(unit: &str, decl: &Regex) -> String {
    let sig = crate::util::rxc(r"(?m)^((?:static[ \t]+)?)((?:signed[ \t]+)?char|int|long long|long|void|double)([ \t]+\w+[ \t]*\()([^()]*)(\)[ \t]*\{[ \t\r]*)$").unwrap();
    let Some(c) = sig.captures(unit) else {
        return unit.to_string();
    };
    let whole = c.get(0).unwrap();
    let mut body = unit[whole.end()..].to_string();
    let param =
        crate::util::rxc(r"^([ \t]*)(?:signed[ \t]+)?char[ \t]+([A-Za-z_]\w*)([ \t]*)$").unwrap();
    let mut entry = String::new();
    let params: Vec<String> = c[4]
        .split(',')
        .map(|p| {
            let Some(m) = param.captures(p) else {
                return p.to_string();
            };
            let v = &m[2];
            match wrap_char_writes(&body, v, decl) {
                Some(new) => {
                    body = new;
                    entry.push_str(&format!("\n    {v} = pl_char({v});"));
                    format!("{}int {v}{}", &m[1], &m[3])
                }
                None => {
                    entry.push_str(&format!("\n    goto unsupported_char_{v};"));
                    p.to_string()
                }
            }
        })
        .collect();
    let mut ret = c[2].to_string();
    if ret.ends_with("char") {
        ret = "int".into();
        let value = crate::util::rxc(r"\breturn\b[ \t]*([^;]+);").unwrap();
        body = value
            .replace_all(&body, "return pl_char(${1});")
            .into_owned();
    }
    format!(
        "{}{ret}{}{}{}{entry}{body}",
        &unit[..whole.start()],
        &c[3],
        params.join(","),
        &c[5]
    )
}

/// 関数 1 つ分の中で `lower_char_vars` の書き換えをする。
fn char_vars_in(unit: &str) -> String {
    let decl = crate::util::rxc(r"(?m)^([ \t]*)(?:signed[ \t]+)?char[ \t]+([A-Za-z_]\w*)[ \t]*(?:=[ \t]*([^;,\x22{]+?))?[ \t]*;([ \t\r]*(?://.*)?)$").unwrap();
    let mut out = char_signature(unit, &decl);
    let names: Vec<String> = decl.captures_iter(unit).map(|c| c[2].to_string()).collect();
    for v in names {
        if let Some(new) = wrap_char_writes(&out, &v, &decl) {
            out = new;
        }
    }
    // 繰り返しの変数の宣言。範囲を超える回り込みは C でも終わらない形になるので扱わない
    crate::util::rxc(r"\bfor[ \t]*\([ \t]*char[ \t]+")
        .unwrap()
        .replace_all(&out, "for (int ")
        .into_owned()
}

/// `getchar()` と `EOF` を `pl_getchar()`(読めなければ -1)にし、`while ((c = getchar()) != EOF) {` の形は
/// 先頭で読んで条件が外れたら抜ける繰り返しにする。`scanf` と混ぜると読み位置がずれるので変えない。
fn lower_getchar(src: &str) -> String {
    let call = crate::util::rxc(r"\bgetchar[ \t]*\([ \t]*\)").unwrap();
    if !call.is_match(src) || crate::util::rxc(r"\bscanf[ \t]*\(").unwrap().is_match(src) {
        return src.to_string();
    }
    let eof = crate::util::rxc(r#""(?:[^"\\\n]|\\.)*"|\bEOF\b"#).unwrap();
    let src = eof.replace_all(src, |c: &regex::Captures| {
        if &c[0] == "EOF" {
            "-1".to_string()
        } else {
            c[0].to_string()
        }
    });
    let src = call.replace_all(&src, "pl_getchar()");
    let head = crate::util::rxc(r"(?m)^([ \t]*)while[ \t]*\([ \t]*\([ \t]*([A-Za-z_]\w*)[ \t]*=[ \t]*pl_getchar\(\)[ \t]*\)[ \t]*([!=<>]=?[^{]*)\)[ \t]*\{[ \t\r]*$").unwrap();
    head.replace_all(&src, "${1}while (1 == 1) {\n${1}    ${2} = pl_getchar();\n${1}    if (!(${2} ${3})) {\n${1}        break;\n${1}    }").into_owned()
}

/// `fgets(v, 大きさ, stdin)` だけで書き込む文字配列を文字列変数にする。入力の終わりでは C と同じく
/// 中身を変えないので、`pl_more()` で残りを確かめてから読む。扱えない使い方があれば変えない。
fn lower_fgets(src: &str) -> String {
    if crate::util::rxc(r"\bscanf[ \t]*\(").unwrap().is_match(src) {
        return src.to_string();
    }
    let decl = crate::util::rxc(
        r"\bchar[ \t]+([A-Za-z_]\w*)[ \t]*\[[ \t]*(\d+)[ \t]*\][ \t]*(?:=[ \t]*\x22\x22[ \t]*)?;",
    )
    .unwrap();
    let mut out = src.to_string();
    for c in decl.captures_iter(src) {
        let (v, size) = (&c[1], &c[2]);
        let call = format!(
            r"fgets[ \t]*\([ \t]*{v}[ \t]*,[ \t]*(?:sizeof[ \t]*\([ \t]*{v}[ \t]*\)|sizeof[ \t]+{v}|{size})[ \t]*,[ \t]*stdin[ \t]*\)"
        );
        let cond = crate::util::rxc(&format!(r"(?m)^([ \t]*)(while|if)[ \t]*\([ \t]*{call}[ \t]*(?:!=[ \t]*NULL[ \t]*)?\)[ \t]*\{{[ \t\r]*$")).unwrap();
        let plain = crate::util::rxc(&format!(r"(?m)^([ \t]*){call}[ \t]*;[ \t\r]*$")).unwrap();
        let chomp = crate::util::rxc(&format!(r#"(?m)^([ \t]*){v}[ \t]*\[[ \t]*strcspn[ \t]*\([ \t]*{v}[ \t]*,[ \t]*"\\n"[ \t]*\)[ \t]*\][ \t]*=[ \t]*0[ \t]*;[ \t\r]*$"#)).unwrap();
        let eof = crate::util::rxc(&format!(
            r"(?m)^([ \t]*)if[ \t]*\([ \t]*{call}[ \t]*==[ \t]*NULL[ \t]*\)[ \t]*\{{[ \t\r]*$"
        ))
        .unwrap();
        if !cond.is_match(&out) && !plain.is_match(&out) && !eof.is_match(&out) {
            continue;
        }
        let new = cond.replace_all(&out, |m: &regex::Captures| {
            let i = &m[1];
            if &m[2] == "while" {
                format!("{i}while (1 == 1) {{\n{i}    if (pl_more() == 0) {{\n{i}        break;\n{i}    }}\n{i}    {v} = pl_fgets({size});")
            } else {
                format!("{i}if (pl_more() == 1) {{\n{i}    {v} = pl_fgets({size});")
            }
        });
        // 読めたかを覚えてから読み、読めなかったときの分岐に入る
        let new = eof.replace_all(&new, |m: &regex::Captures| {
            let i = &m[1];
            let got = format!("pl_got_{v}_{}", m.get(0).map_or(0, |x| x.start()));
            format!("{i}int {got} = pl_more();\n{i}if ({got} == 1) {{\n{i}    {v} = pl_fgets({size});\n{i}}}\n{i}if ({got} == 0) {{")
        });
        let new = plain.replace_all(&new, |m: &regex::Captures| {
            let i = &m[1];
            format!("{i}if (pl_more() == 1) {{\n{i}    {v} = pl_fgets({size});\n{i}}}")
        });
        let new = chomp.replace_all(&new, format!("${{1}}{v} = pl_chomp({v});").as_str());
        let other = crate::util::rxc(&format!(r"\b{v}[ \t]*\[[^\]]*\][ \t]*(?:[^\]; \t]|;[ \t]*\S)|\b(?:fgets|strn?cpy|strn?cat|sn?printf|mem(?:cpy|move|set))[ \t]*\([ \t]*{v}\b")).unwrap();
        let rest = new.replace(&c[0], "");
        if other.is_match(&rest)
            || crate::util::rxc(&format!(r"\b{v}[ \t]*\["))
                .unwrap()
                .is_match(&rest)
        {
            continue;
        }
        let number = crate::util::rxc(&format!(r"\batoi[ \t]*\([ \t]*{v}[ \t]*\)")).unwrap();
        let new = number.replace_all(&new, format!("pl_stoi({v})").as_str());
        out = new.replace(&c[0], &format!("const char *{v} = \"\";"));
    }
    out
}

/// `scanf` の `%s` だけで書き込む文字配列を文字列変数にする。ほかの書き込みや添字があれば変えない。
fn lower_scan_words(src: &str) -> String {
    let decl = crate::util::rxc(
        r"\bchar[ \t]+([A-Za-z_]\w*)[ \t]*\[[ \t]*\w+[ \t]*\][ \t]*(?:=[ \t]*\x22\x22[ \t]*)?;",
    )
    .unwrap();
    let mut out = src.to_string();
    for c in decl.captures_iter(src) {
        let v = &c[1];
        let read = crate::util::rxc(&format!(
            r#"\bscanf[ \t]*\([ \t]*"[^"\n]*%s[^"\n]*"[^;\n]*,[ \t]*{v}[ \t]*[,)]"#
        ))
        .unwrap();
        let rest = out.replace(&c[0], "");
        let other = crate::util::rxc(&format!(r"\b{v}[ \t]*\[|\b(?:fgets|strn?cpy|strn?cat|sn?printf|mem(?:cpy|move|set))[ \t]*\([ \t]*{v}\b")).unwrap();
        if !read.is_match(&rest) || other.is_match(&rest) {
            continue;
        }
        let number = crate::util::rxc(&format!(r"\batoi[ \t]*\([ \t]*{v}[ \t]*\)")).unwrap();
        out = number
            .replace_all(&out, format!("pl_stoi({v})").as_str())
            .replace(&c[0], &format!("const char *{v} = \"\";"));
    }
    out
}

/// `%c` や幅つきの `%31s` を読む `scanf` を、1 バイトずつ読む呼び出しにする。数値の `scanf` とは読み位置の
/// 扱いが違うので、プログラム中の `scanf` がすべて 1 項目の `%c`・`%s` の形のときだけ変える。
fn lower_byte_scans(src: &str) -> String {
    let triggered = crate::util::rxc(r#"\bscanf[ \t]*\([ \t]*" ?%(?:c|\d+s)""#).unwrap();
    if !triggered.is_match(src) {
        return src.to_string();
    }
    let call = r#"scanf[ \t]*\([ \t]*"( ?)%(c|\d*s)"[ \t]*,[ \t]*(&?)[ \t]*([A-Za-z_]\w*)[ \t]*\)"#;
    let cond = crate::util::rxc(&format!(
        r"(?m)^([ \t]*)(while|if)[ \t]*\([ \t]*{call}[ \t]*==[ \t]*1[ \t]*\)[ \t]*\{{[ \t\r]*$"
    ))
    .unwrap();
    let plain = crate::util::rxc(&format!(r"(?m)^([ \t]*){call}[ \t]*;[ \t\r]*$")).unwrap();
    let mut words: Vec<String> = vec![];
    let mut bad = false;
    // (読めるかを調べる式, 読む代入)
    let mut read = |space: &str, conv: &str, amp: &str, v: &str| {
        if (conv == "c") != (amp == "&") {
            bad = true;
        }
        if conv == "c" {
            let more = if space.is_empty() {
                "pl_more()"
            } else {
                "pl_skip()"
            };
            (more, format!("{v} = pl_getchar();"))
        } else {
            words.push(v.to_string());
            let width = conv.trim_end_matches('s');
            let width = if width.is_empty() {
                "2147483647"
            } else {
                width
            };
            ("pl_skip()", format!("{v} = pl_word({width});"))
        }
    };
    let new = cond.replace_all(src, |c: &regex::Captures| {
        let i = &c[1];
        let (more, get) = read(&c[3], &c[4], &c[5], &c[6]);
        if &c[2] == "while" {
            format!("{i}while (1 == 1) {{\n{i}    if ({more} == 0) {{\n{i}        break;\n{i}    }}\n{i}    {get}")
        } else {
            format!("{i}if ({more} == 1) {{\n{i}    {get}")
        }
    });
    let new = plain.replace_all(&new, |c: &regex::Captures| {
        let i = &c[1];
        let (more, get) = read(&c[2], &c[3], &c[4], &c[5]);
        format!("{i}if ({more} == 1) {{\n{i}    {get}\n{i}}}")
    });
    let mut out = new.into_owned();
    if bad || crate::util::rxc(r"\bscanf[ \t]*\(").unwrap().is_match(&out) {
        return src.to_string();
    }
    for v in words {
        let decl = crate::util::rxc(&format!(
            r"\bchar[ \t]+{v}[ \t]*\[[ \t]*\w+[ \t]*\][ \t]*(?:=[ \t]*\x22\x22[ \t]*)?;"
        ))
        .unwrap();
        let rest = decl.replace_all(&out, "");
        let other = crate::util::rxc(&format!(r"\b{v}[ \t]*\[|\b(?:fgets|strn?cpy|strn?cat|sn?printf|mem(?:cpy|move|set))[ \t]*\([ \t]*{v}\b")).unwrap();
        if other.is_match(&rest) {
            return src.to_string();
        }
        let number = crate::util::rxc(&format!(r"\batoi[ \t]*\([ \t]*{v}[ \t]*\)")).unwrap();
        let new = number.replace_all(&out, format!("pl_stoi({v})").as_str());
        out = decl
            .replace_all(&new, format!("const char *{v} = \"\";").as_str())
            .into_owned();
    }
    out
}

/// 整数の定数式の値。32 ビットの int に収まらないもの、読めないものは `None`。
fn const_value(e: &crate::emit_py::Ex, known: &dyn Fn(&str) -> Option<i64>) -> Option<i64> {
    use crate::emit_py::Ex;
    let v = match e {
        Ex::Atom(s, _) => match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
            Some(h) => i64::from_str_radix(h.trim_end_matches(['l', 'L', 'u', 'U']), 16).ok()?,
            None => s.parse().ok()?,
        },
        Ex::Name(n) => known(n)?,
        Ex::Un("-", x) => const_value(x, known)?.checked_neg()?,
        Ex::Un("+", x) => const_value(x, known)?,
        Ex::Un("~", x) => !const_value(x, known)?,
        Ex::Bin(op, l, r) => {
            let (l, r) = (const_value(l, known)?, const_value(r, known)?);
            match *op {
                "+" => l.checked_add(r)?,
                "-" => l.checked_sub(r)?,
                "*" => l.checked_mul(r)?,
                "/" => l.checked_div(r)?,
                "%" => l.checked_rem(r)?,
                "|" => l | r,
                "&" => l & r,
                "^" => l ^ r,
                "<<" if (0..31).contains(&r) => l.checked_mul(1 << r)?,
                ">>" if (0..31).contains(&r) => l >> r,
                _ => return None,
            }
        }
        _ => return None,
    };
    i32::try_from(v).ok().map(i64::from)
}

/// 変換元の `enum` の定数。出力先は同じ名前の定数として書き出す。
pub(crate) fn enum_constants(src: &str) -> Vec<(String, i64)> {
    lower_enums(&lower_chars(&expand_defines(src, "", &mut vec![]))).1
}

/// `enum` の型の名前を `int` にし、定数の一覧を返す。`case` と添字の中の定数は値にする。値が整数か「前の定数 ± 整数」でない定義や、
/// 定数と同じ名前の変数があるプログラムは変えない(TODO のまま)。
fn lower_enums(src: &str) -> (String, Vec<(String, i64)>) {
    let def = crate::util::rxc(r"(?m)^[ \t]*(typedef[ \t\r\n]+)?enum(?:[ \t]+(\w+))?\s*\{([^{}]*)\}[ \t]*(\w*)[ \t]*;[ \t\r]*$").unwrap();
    let comment = crate::util::rxc(r"//[^\n]*|/\*(?s:.*?)\*/").unwrap();
    let mut consts: Vec<(String, i64)> = vec![];
    let mut types: Vec<String> = vec![];
    let out = def.replace_all(src, |c: &regex::Captures| {
        // `enum T { .. } 変数;` の形は扱わない
        if c.get(1).is_none() && !c[4].is_empty() {
            return c[0].to_string();
        }
        let body = comment.replace_all(&c[3], "");
        let mut found: Vec<(String, i64)> = vec![];
        let mut next = 0i64;
        for item in body.split(',').map(str::trim).filter(|i| !i.is_empty()) {
            let (name, init) = match item.split_once('=') {
                Some((n, v)) => (n.trim(), Some(v.trim())),
                None => (item, None),
            };
            let v = match init {
                None => Some(next),
                Some(i) => crate::emit_py::parse(i).and_then(|e| {
                    const_value(&e, &|n| {
                        consts.iter().chain(&found).find(|k| k.0 == n).map(|k| k.1)
                    })
                }),
            };
            let Some(v) = v else {
                return c[0].to_string();
            };
            next = v.saturating_add(1);
            found.push((name.to_string(), v));
        }
        consts.extend(found);
        if let Some(tag) = c.get(2) {
            types.push(format!(r"enum[ \t]+{}", tag.as_str()));
        }
        if !c[4].is_empty() {
            types.push(c[4].to_string());
        }
        // 行番号を保つ
        "\n".repeat(c[0].matches('\n').count())
    });
    let mut out = out.into_owned();
    let shadowed = consts.iter().any(|(n, _)| {
        crate::util::rxc(&format!(r"\b(?:int|long|double|float|char)[ \t*]+{n}\b"))
            .unwrap()
            .is_match(&out)
    });
    if shadowed {
        return (src.to_string(), vec![]);
    }
    for t in types {
        out = outside_strings(&out, &format!(r"\b{t}\b"), "int");
    }
    // `case` のラベルと配列の大きさは、後の処理が数値を前提にするので値にする
    for (n, v) in &consts {
        out = outside_strings(&out, &format!(r"\bcase[ \t]+{n}\b"), &format!("case {v}"));
        out = outside_strings(&out, &format!(r"\[[ \t]*{n}[ \t]*\]"), &format!("[{v}]"));
    }
    (out, consts)
}

/// 構造体の型: (宣言に使う書き方, (型, 項目名) の列)
type Struct = (String, Vec<(String, String)>);

/// 数値の項目だけの構造体の定義を取り出して、本文から除く。
fn take_structs(src: &str) -> (String, Vec<Struct>) {
    let def = crate::util::rxc(r"(?m)^[ \t]*(?:typedef[ \t]+struct(?:[ \t]+\w+)?|struct[ \t]+(\w+))\s*\{([^{}]*)\}[ \t]*(\w*)[ \t]*;[ \t\r]*$").unwrap();
    let comment = crate::util::rxc(r"//[^\n]*|/\*(?s:.*?)\*/").unwrap();
    let field =
        crate::util::rxc(r"^(int|long long|long|double)\s+([A-Za-z_]\w*(?:\s*,\s*[A-Za-z_]\w*)*)$")
            .unwrap();
    let mut found = vec![];
    let out = def.replace_all(src, |c: &regex::Captures| {
        let tag = c.get(1).map(|t| format!(r"struct[ \t]+{}", t.as_str()));
        let alias = (tag.is_none() && !c[3].is_empty()).then(|| c[3].to_string());
        // `struct T { .. } 変数;` の形は扱わない
        let spelled = match (tag, alias) {
            (Some(t), _) if c[3].is_empty() => t,
            (None, Some(a)) => a,
            _ => return c[0].to_string(),
        };
        let body = comment.replace_all(&c[2], "");
        let mut fields = vec![];
        for item in body.split(';').map(str::trim).filter(|i| !i.is_empty()) {
            let Some(f) = field.captures(item) else {
                return c[0].to_string();
            };
            fields.extend(
                f[2].split(',')
                    .map(|n| (f[1].to_string(), n.trim().to_string())),
            );
        }
        found.push((spelled, fields));
        // 行番号を保つ
        "\n".repeat(c[0].matches('\n').count())
    });
    (out.into_owned(), found)
}

/// 関数内の構造体の変数を、項目ごとの変数(`p__x`)にする。項目の読み書きと同じ型どうしの代入だけを使う
/// 変数が対象で、丸ごと渡す・アドレスを取る・配列にする変数は変えない(TODO のまま)。
fn lower_structs(src: &str) -> String {
    let (src, structs) = take_structs(src);
    if structs.is_empty() {
        return src;
    }
    let strings = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap();
    let mut out: Vec<String> = vec![];
    let mut unit: Vec<&str> = vec![];
    let mut depth = 0i32;
    for line in src.split('\n') {
        unit.push(line);
        let bare = strings.replace_all(line.split("//").next().unwrap_or(""), "");
        let (open, close) = (
            bare.matches('{').count() as i32,
            bare.matches('}').count() as i32,
        );
        depth += open - close;
        if depth <= 0 && close > 0 {
            out.push(structs_in(&unit.join("\n"), &structs));
            unit.clear();
            depth = 0;
        }
    }
    if !unit.is_empty() {
        out.push(unit.join("\n"));
    }
    out.join("\n")
}

/// 文字列の外だけを置き換える。
fn outside_strings(src: &str, pattern: &str, new: &str) -> String {
    let re = crate::util::rxc(&format!(r#"("(?:[^"\\\n]|\\.)*")|{pattern}"#)).unwrap();
    re.replace_all(src, |c: &regex::Captures| match c.get(1) {
        Some(s) => s.as_str().to_string(),
        None => new.to_string(),
    })
    .into_owned()
}

fn structs_in(unit: &str, structs: &[Struct]) -> String {
    // (変数, 型の番号, 宣言の行, 初期値)
    let mut vars: Vec<(String, usize, String, Option<String>)> = vec![];
    for (k, (spelled, _)) in structs.iter().enumerate() {
        let decl = crate::util::rxc(&format!(r"(?m)^[ \t]+{spelled}[ \t]+([A-Za-z_]\w*)[ \t]*(?:=[ \t]*\{{([^{{}}]*)\}})?[ \t]*;[ \t\r]*$")).unwrap();
        for c in decl.captures_iter(unit) {
            vars.push((
                c[1].to_string(),
                k,
                c[0].to_string(),
                c.get(2).map(|i| i.as_str().to_string()),
            ));
        }
    }
    let mut out = unit.to_string();
    // 丸ごと代入 `q = p;` は項目ごとの代入にする
    for (a, k, _, _) in &vars {
        for (b, j, _, _) in vars.iter().filter(|v| v.1 == *k && v.0 != *a) {
            let copy = crate::util::rxc(&format!(
                r"(?m)^([ \t]*){a}[ \t]*=[ \t]*{b}[ \t]*;[ \t\r]*$"
            ))
            .unwrap();
            out = copy
                .replace_all(&out, |c: &regex::Captures| {
                    structs[*j]
                        .1
                        .iter()
                        .map(|(_, f)| format!("{}{a}.{f} = {b}.{f};", &c[1]))
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .into_owned();
        }
    }
    let mut plain = out.clone();
    for (v, k, line, _) in &vars {
        plain = plain.replace(line.as_str(), "");
        for (_, f) in &structs[*k].1 {
            plain = outside_strings(&plain, &format!(r"\b{v}\.{f}\b"), "0");
        }
    }
    let bare = crate::util::rxc(r#""(?:[^"\\\n]|\\.)*"|//[^\n]*"#)
        .unwrap()
        .replace_all(&plain, "")
        .into_owned();
    for (v, k, line, init) in &vars {
        let fields = &structs[*k].1;
        let values: Vec<String> = init
            .as_deref()
            .map(split_args)
            .unwrap_or_default()
            .iter()
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
        let used = crate::util::rxc(&format!(r"(?:^|[^.\w]){v}\b")).unwrap();
        let twice = vars.iter().filter(|x| x.0 == *v).count() > 1;
        if twice
            || used.is_match(&bare)
            || values.len() > fields.len()
            || values.iter().any(|x| x.starts_with('.'))
        {
            continue;
        }
        let indent = &line[..line.len() - line.trim_start().len()];
        let decls: Vec<String> = fields
            .iter()
            .enumerate()
            .map(|(i, (t, f))| match (values.get(i), init) {
                (Some(x), _) => format!("{indent}{t} {v}__{f} = {x};"),
                (None, Some(_)) => format!("{indent}{t} {v}__{f} = 0;"),
                (None, None) => format!("{indent}{t} {v}__{f};"),
            })
            .collect();
        out = out.replace(line.as_str(), &decls.join("\n"));
        for (_, f) in fields {
            out = outside_strings(&out, &format!(r"\b{v}\.{f}\b"), &format!("{v}__{f}"));
        }
    }
    out
}

/// 配列 `v`(大きさ `size`)へ書き込む1行の文を代入にする。扱えない形は `None`。
fn lower_write(line: &str, v: &str, size: &str) -> Option<String> {
    let body = line.trim().strip_suffix(");")?;
    let (func, rest) = body.split_once('(')?;
    let args = split_args(rest);
    if args.first().map(String::as_str) != Some(v) {
        return None;
    }
    let simple =
        crate::util::rxc(r#"^("(?:[^"\\]|\\.)*"|pl_arg\([^()]*\)|[A-Za-z_]\w*)$"#).unwrap();
    let fmt_at = |i: usize| args.get(i)?.strip_prefix('"')?.strip_suffix('"');
    let value = match func.trim() {
        "strcpy" if args.len() == 2 && simple.is_match(&args[1]) => args[1].clone(),
        "strcat" if args.len() == 2 && simple.is_match(&args[1]) => {
            format!("pl_cat({v}, {})", args[1])
        }
        "sprintf" => format_expr(fmt_at(1)?, args.get(2..)?)?,
        "snprintf" => {
            let n = args.get(1)?.replace(' ', "");
            let limit = if n == format!("sizeof({v})") || n == format!("sizeof{v}") {
                size
            } else {
                n.as_str()
            };
            limit.parse::<u32>().ok().filter(|&x| x > 0)?;
            format!(
                "pl_trunc({}, {limit})",
                format_expr(fmt_at(2)?, args.get(3..)?)?
            )
        }
        // strncat は必ず終端するので、足す側を n バイトに切り詰めるだけでよい
        "strncat" if args.len() == 3 && simple.is_match(&args[1]) => {
            if args[2].replace(' ', "") == format!("sizeof({v})-strlen({v})-1") {
                size.parse::<u32>().ok().filter(|&x| x > 0)?;
                format!("pl_trunc(pl_cat({v}, {}), {size})", args[1])
            } else {
                let n = args[2].parse::<u32>().ok()?;
                format!("pl_cat({v}, pl_trunc({}, {}))", args[1], n.checked_add(1)?)
            }
        }
        // strncpy は終端しないことがある。呼び出し側で直後の終端の代入を確かめる
        "strncpy" if args.len() == 3 && simple.is_match(&args[1]) => {
            let size = size.parse::<u32>().ok()?;
            let n = args[2].replace(' ', "");
            let n = if n == format!("sizeof({v})-1") {
                size.checked_sub(1)?
            } else {
                n.parse().ok()?
            };
            (n < size).then(|| format!("pl_trunc({}, {})", args[1], n + 1))?
        }
        _ => return None,
    };
    let indent = &line[..line.len() - line.trim_start().len()];
    Some(format!("{indent}{v} = {value};"))
}

/// `line` が、直前の `strncpy` の長さの位置を終端する `v[n] = '\0';` か。
fn terminates(line: &str, v: &str, copy: &str) -> bool {
    let Some(n) = copy
        .trim()
        .strip_suffix(");")
        .and_then(|b| b.rsplit(',').next())
    else {
        return false;
    };
    // 文字定数は先に整数にしてあるので、終端の文字は 0
    line.replace(char::is_whitespace, "").replace("'\\0'", "0")
        == format!("{v}[{}]=0;", n.replace(' ', ""))
}

/// 初期値のない `char s[N];` へ `str(n)cpy`・`str(n)cat`・`sprintf`・`snprintf` だけで書き込む場合、
/// 文字列の代入にする。扱えない書き込みが1つでもあれば、その配列は変えない。
/// `strncpy` は、次の行で長さの位置を終端している場合だけ扱う。
fn lower_strcpy(src: &str) -> String {
    lower_buffer_writes(src, false)
}

/// `pl_fmtd("%-5d", x)`・`pl_fmtx("%04x", x)` などを、`c2f` の補助関数の呼び出しにする。
fn f_integer_formats(line: &str) -> String {
    let head =
        crate::util::rxc(r#"\bpl_fmt(?:[dlf]|l?x)\("%([-+ 0]*)(\d*)(?:\.(\d*))?([dxXof])", "#)
            .unwrap();
    let mut s = line.to_string();
    // 内側から置き換えると外側の位置がずれないので、後ろから見る
    while let Some(c) = head.captures_iter(&s).last() {
        let m = c.get(0).unwrap();
        let bits: i32 = [('-', 1), ('0', 2), ('+', 4), (' ', 8)]
            .iter()
            .filter(|(f, _)| c[1].contains(*f))
            .map(|(_, b)| b)
            .sum();
        let width: u32 = c[2].parse().unwrap_or(0);
        let (from, start) = (m.start(), m.end());
        let (mut depth, mut quote) = (1, false);
        let Some(end) = s[start..].char_indices().find_map(|(i, ch)| {
            match ch {
                '"' => quote = !quote,
                '(' if !quote => depth += 1,
                ')' if !quote => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(start + i)
        }) else {
            break;
        };
        let new = match &c[4] {
            "f" => {
                // 桁の指定が無ければ 6、`.` だけなら 0
                let precision: u32 = c.get(3).map_or(6, |p| p.as_str().parse().unwrap_or(0));
                format!(
                    "rs_fmtf((double)({}), {width}, {precision}, {bits})",
                    &s[start..end]
                )
            }
            // `pl_fmtx("%d", ..)` は C の `%u`・`%lu`
            "d" if c[0].starts_with("pl_fmtx") => {
                format!("rs_fmtd(rs_u32({}), {width}, {bits})", &s[start..end])
            }
            "d" if c[0].starts_with("pl_fmtlx") => {
                format!("rs_fmtul((long)({}), {width}, {bits})", &s[start..end])
            }
            "d" => format!("rs_fmtd((long)({}), {width}, {bits})", &s[start..end]),
            // 16進と8進は、負の値の 2 の補数の桁数が型で変わる
            conversion => {
                let kind = match conversion {
                    "x" => 1,
                    "X" => 2,
                    _ => 3,
                };
                let helper = if c[0].starts_with("pl_fmtlx") {
                    "rs_hexl"
                } else {
                    "rs_hex"
                };
                format!("{helper}({}, {width}, {bits}, {kind})", &s[start..end])
            }
        };
        s.replace_range(from..=end, &new);
    }
    s
}

/// `plain`(`c2f`)なら、書式の指定が `%s`・`%c`・`%d`・`%ld`・`%u`・`%x`・`%X`・`%o`・`%f`(幅・桁・フラグも)で済む書き込みの配列に限る。
fn lower_buffer_writes(src: &str, plain: bool) -> String {
    let decl = crate::util::rxc(r"\bchar\s+([A-Za-z_]\w*)\s*\[\s*(\w+)\s*\]\s*;").unwrap();
    let mut out = src.to_string();
    for c in decl.captures_iter(src) {
        let (v, size) = (&c[1], &c[2]);
        let any =
            crate::util::rxc(&format!(r"\b(?:strn?(?:cpy|cat)|sn?printf)\s*\(\s*{v}\s*,")).unwrap();
        // Fortran に無い書式の補助関数
        let unavailable = crate::util::rxc(r"\bpl_fmt\w*\(").unwrap();
        let mut ok = any.is_match(&out);
        let mut lines: Vec<String> = vec![];
        let mut it = out.split('\n').map(|l| l.trim_end_matches('\r'));
        while let Some(l) = it.next() {
            if !any.is_match(l) {
                lines.push(l.to_string());
                continue;
            }
            let new =
                lower_write(l, v, size).map(|n| if plain { f_integer_formats(&n) } else { n });
            if l.trim_start().starts_with("strncpy") {
                ok &= it.next().is_some_and(|next| terminates(next, v, l));
            }
            ok &= new
                .as_ref()
                .is_some_and(|n| !(plain && unavailable.is_match(n)));
            lines.push(new.unwrap_or_else(|| l.to_string()));
        }
        if ok {
            out = lines
                .join("\n")
                .replace(&c[0], &format!("const char *{v} = \"\";"));
        }
    }
    out
}

const STRING_DECL: &str = r#"(?:const\s+)?char(?:\s*\*\s*(?:const\s+)?|\s+)([A-Za-z_]\w*)(?:\s*\[\s*\d*\s*\])?\s*=\s*("(?:[^"\\]|\\.)*"|[A-Za-z_]\w*\(.*\))\s*;"#;

/// 文字列定数か引数で初期化し、文字列全体としてだけ使う `char *` 変数と文字配列。
/// 添字・ポインタ演算・名前どうしの `==`(アドレス比較)で使う名前は、意味が変わるので含めない。
fn string_vars(src: &str) -> Vec<String> {
    string_vars_with(src, &string_funcs(src))
}

/// `funcs` は文字列を返す関数の名前(`名前()` の形)。初期値の呼び出しはこれと `pl_arg` だけを認める。
fn string_vars_with(src: &str, funcs: &[String]) -> Vec<String> {
    let decl = crate::util::rxc(STRING_DECL).unwrap();
    // 宣言の `名前[]` を添字の利用と数えない
    let body = decl.replace_all(src, "$2;");
    // 文字列定数の中の `a==b` などは使い方ではないので、中身を除いて調べる
    let body = crate::util::rxc(r#""(?:[^"\\\n]|\\.)*""#)
        .unwrap()
        .replace_all(&body, "\"\"");
    decl.captures_iter(src)
        .filter(|c| c[2].starts_with('"') || c[2].starts_with("pl_arg(") || is_string_call(&c[2], funcs))
        .map(|c| c[1].to_string())
        .chain(string_params(src))
        .filter(|v| {
            let other = format!(r"\b{v}\s*(\[|\+|-|[=!]=\s*[A-Za-z_])|(\+\+|--|\+|[A-Za-z_\)]\s*[=!]=)\s*{v}\b|(?m:^|[(,=;{{])\s*\*\s*{v}\b");
            // 中身を書き換える標準関数に渡す配列は扱わない
            let write = format!(r"\b(?:strn?cpy|strn?cat|sn?printf|mem(?:cpy|move|set)|f?gets)\s*\(\s*{v}\b");
            !crate::util::rxc(&other).unwrap().is_match(&body) && !crate::util::rxc(&write).unwrap().is_match(&body)
        })
        .collect()
}

/// `char *` を返す関数の名前を `名前()` の形で返す。
fn string_funcs(src: &str) -> Vec<String> {
    let sig = crate::util::rxc(r"(?m)^(?:const\s+)?char\s*\*\s*(\w+)\s*\([^)]*\)\s*\{").unwrap();
    sig.captures_iter(src)
        .map(|c| format!("{}()", &c[1]))
        .collect()
}

/// `strcmp`・`strlen` の対象にできる、文字列を返す関数の呼び出し(引数に括弧の入れ子が無いもの)。無ければ空。
fn string_call_operands(src: &str) -> String {
    let names: Vec<String> = string_funcs(src)
        .iter()
        .map(|f| f.trim_end_matches("()").to_string())
        .collect();
    if names.is_empty() {
        return String::new();
    }
    format!(
        r#"|\b(?:{})\s*\((?:[^()"]|"(?:[^"\\]|\\.)*")*\)"#,
        names.join("|")
    )
}

/// 式全体が、文字列を返す関数の呼び出しか。
fn is_string_call(e: &str, funcs: &[String]) -> bool {
    e.ends_with(')')
        && e.split_once('(')
            .is_some_and(|(f, _)| funcs.contains(&format!("{}()", f.trim())))
}

/// 関数の定義行にある `char *` の引数名(使い方の確認は `string_vars` が行う)。
fn string_params(src: &str) -> Vec<String> {
    let sig = crate::util::rxc(r"^\s*(?:static\s+)?(?:(?:void|int|long long|double|bool)\s+|(?:const\s+)?char\s*\*\s*)\w+\s*\(([^)]*)\)").unwrap();
    let param =
        crate::util::rxc(r"^\s*(?:const\s+)?char\s*\*\s*(?:const\s+)?([A-Za-z_]\w*)\s*$").unwrap();
    src.lines()
        .filter_map(|l| sig.captures(l))
        .flat_map(|c| {
            c[1].split(',')
                .filter_map(|p| param.captures(p).map(|m| m[1].to_string()))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// `main(int argc, char *argv[])` の `argc`・`atoi(argv[i])`・`atof(argv[i])` を、
/// 出力先が補助関数を用意する呼び出しに置き換える。`argv[i]` そのものは `pl_arg(i)`(文字列)になる。
pub(crate) fn lower_args(src: &str) -> String {
    let head = crate::util::rxc(r"\bmain\s*\(\s*int\s+argc\s*,\s*(?:const\s+)?char\s*(?:\*\s*argv\s*\[\s*\]|\*\s*\*\s*argv)\s*\)").unwrap();
    if !head.is_match(src) {
        return src.to_string();
    }
    let src = head.replace(src, "main(void)");
    let num = crate::util::rxc(r"\b(atoi|atof)\s*\(\s*argv\s*\[([^\[\]]*)\]\s*\)").unwrap();
    let src = num.replace_all(&src, "pl_${1}(${2})");
    // 残った `argv[i]` は文字列の引数。`argv[i][j]` は文字の扱いになるので変えない
    let whole = crate::util::rxc(r"\bargv\s*\[([^\[\]]*)\](\s*\[)?").unwrap();
    let src = whole.replace_all(&src, |c: &regex::Captures| {
        if c.get(2).is_some() {
            c[0].to_string()
        } else {
            format!("pl_arg({})", &c[1])
        }
    });
    let src = lower_strcmp(&src);
    // 文字列の中の "argc" は書き換えない
    let word = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|\bargc\b"#).unwrap();
    word.replace_all(&src, |c: &regex::Captures| {
        if &c[0] == "argc" {
            "pl_argc()".to_string()
        } else {
            c[0].to_string()
        }
    })
    .into_owned()
}

/// 関数ごとの中間表現: (名前, 引数, 戻り値の型, 本体)
pub(crate) type Unit = (String, Vec<(String, Ty)>, Option<Ty>, Vec<St>);

/// C のプログラム全体を関数ごとに読む(`main` だけのときは `main` 1 つ)。
pub(crate) fn c_program(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<Unit> {
    let from = rep.len();
    let units = c_program_units(src, name, rep);
    units
        .iter()
        .for_each(|u| report_inner_increments(&u.3, name, rep));
    original_lines(src, &mut rep[from..]);
    units
}

/// 式の中の `++` / `--` は変換していない。出力にそのまま残る(ビルドできない)か TODO になるので、必ず知らせる。
fn report_inner_increments(sts: &[St], name: &str, rep: &mut Vec<String>) {
    let op = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|(\+\+|--)"#).unwrap();
    for s in sts {
        let exprs: Vec<&String> = match s {
            St::Assign { rhs, .. } => vec![rhs],
            St::Decl { init: Some(i), .. } => vec![i],
            St::If(c) | St::ElseIf(c) | St::While(c) | St::Return(c) | St::Call(c) => vec![c],
            St::Print { parts, .. } => parts
                .iter()
                .filter_map(|p| match p {
                    Part::Val { expr, .. } => Some(expr),
                    _ => None,
                })
                .collect(),
            _ => vec![],
        };
        for e in exprs
            .into_iter()
            .filter(|e| op.captures_iter(e).any(|c| c.get(1).is_some()))
        {
            rep.push(format!(
                "{name}:0: 式の中の ++ / -- は未対応。前後の別の文に分けてください `{e}`"
            ));
        }
    }
}

/// レポートの行番号を元のソースの行に合わせる。変換前の書き換え(波括弧の補い、`for` の展開、関数ごとの分割)で
/// 番号がずれるので、引用した行を元のソースから探し直す。見つからないときは番号を外す(誤った番号は出さない)。
fn original_lines(src: &str, rep: &mut [String]) {
    let numbered = crate::util::rxc(r"^([^`]*?):(\d+): ([^`]*`(.*)`.*)$").unwrap();
    let lines: Vec<String> = src.lines().map(bare_code).collect();
    let mut used: HashMap<String, usize> = HashMap::new();
    for r in rep {
        let Some(c) = numbered.captures(r) else {
            continue;
        };
        let quoted = bare_code(&c[4]);
        let short = quoted.strip_suffix('{').unwrap_or(&quoted).trim();
        let short = short.strip_prefix('}').unwrap_or(short).trim();
        let find = |after: usize| {
            let exact = (after..lines.len()).find(|&i| lines[i] == quoted);
            exact.or_else(|| {
                (after..lines.len()).find(|&i| !short.is_empty() && lines[i].contains(short))
            })
        };
        // 同じ内容の行が複数あるときは、出てきた順に対応させる
        let after = used.get(&quoted).copied().unwrap_or(0);
        *r = match find(after).or_else(|| find(0)) {
            Some(i) => {
                used.insert(quoted.clone(), i + 1);
                format!("{}:{}: {}", &c[1], i + 1, &c[3])
            }
            None => format!("{}: {}", &c[1], &c[3]),
        };
    }
}

fn c_program_units(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<Unit> {
    let src = &lower_out_params(&expand_defines(src, name, rep));
    // 文字定数は引数の区切りや波括弧と紛れないよう、先に整数にする
    let src = &lower_strlen(&lower_strcmp(&lower_strcpy(&lower_char_vars(
        &lower_getchar(&lower_fgets(&lower_scan_words(&lower_byte_scans(
            &lower_putchar(&lower_structs(
                &lower_enums(&lower_unsigned(&lower_chars(src))).0,
            )),
        )))),
    ))));
    let units = c_units(src);
    let funcs = string_funcs(src);
    if units.len() < 2 {
        return vec![(
            "main".to_string(),
            vec![],
            None,
            parse_c_with(src, name, rep, true),
        )];
    }
    // Python は整数への暗黙の変換(切り捨て)をしないので、整数の引数と戻り値はキャストを書き足す
    let signatures: Vec<(String, Vec<Ty>, Option<Ty>)> = units
        .iter()
        .map(|u| {
            (
                u.0.clone(),
                u.1.iter()
                    .map(|p| if p.1 == Ty::Double { Ty::Str } else { p.1 })
                    .collect(),
                u.2,
            )
        })
        .collect();
    units
        .into_iter()
        .map(|(n, params, ret, lines)| {
            let lines = f_int_conversions(&lines, &params, ret, &signatures);
            let text = format!("int main(void) {{\n{}\n}}\n", lines.join("\n"));
            let strings: Vec<String> = params
                .iter()
                .filter(|p| p.1 == Ty::Str)
                .map(|p| p.0.clone())
                .chain(funcs.iter().cloned())
                .collect();
            let mut sts = parse_c_body(&text, name, rep, true, &strings, false);
            for (p, _) in params.iter().filter(|(p, _)| p.starts_with('*')) {
                rep.push(format!("{name}: {n} のポインタ引数 `{p}` は未対応"));
                sts.insert(0, St::Todo(format!("ポインタ引数 {p}")));
            }
            // 出力先の構文を壊さないよう、引数名からは `*` を外す
            let params = params
                .into_iter()
                .map(|(p, t)| (p.trim_start_matches('*').to_string(), t))
                .collect();
            (n, params, ret, sts)
        })
        .collect()
}

/// Rust のプログラム全体を関数ごとに読む。関数末尾の式は `return` にする。
pub(crate) fn rust_program(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<Unit> {
    rust_program_except(src, name, rep, None)
}

pub(crate) fn rust_program_except(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    skip: Option<&str>,
) -> Vec<Unit> {
    let from = rep.len();
    let units = rust_program_units(src, name, rep, skip);
    original_lines(src, &mut rep[from..]);
    units
}

fn rust_program_units(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    skip: Option<&str>,
) -> Vec<Unit> {
    let units = rust_units(src);
    if units.len() < 2 && skip.is_none() {
        return vec![("main".to_string(), vec![], None, parse_rust(src, name, rep))];
    }
    let preset: HashMap<String, Ty> = units
        .iter()
        .filter_map(|(n, _, r, _)| r.map(|t| (n.clone(), t)))
        .collect();
    units
        .into_iter()
        .filter(|u| Some(u.0.as_str()) != skip)
        .map(|(n, params, ret, mut lines)| {
            if let Some(last) = lines.iter().rposition(|x| !x.is_empty()) {
                let t = lines[last].clone();
                if ret.is_some() && !t.ends_with(';') && !t.ends_with('{') && !t.ends_with('}') {
                    lines[last] = format!("return {t};");
                }
            }
            let mut vars = preset.clone();
            vars.extend(params.iter().cloned());
            let text = format!("fn main() {{\n{}\n}}\n", lines.join("\n"));
            let sts = parse_rust_with(&text, name, rep, vars);
            (n, params, ret, sts)
        })
        .collect()
}

/// `a[3]` / `a[]` と `{..}` の初期値を読む。長さが定数でない・多次元などは `None`。
fn array_decl(decl: &str, ty: Ty, init: Option<&str>) -> Option<St> {
    let c = crate::util::rxc(r"^([A-Za-z_]\w*)\s*\[\s*(\d*)\s*\]$")
        .unwrap()
        .captures(decl)?;
    let init = match init {
        Some(v) => split_args(v.trim().strip_prefix('{')?.strip_suffix('}')?),
        None => vec![],
    };
    if init.iter().any(|v| v.contains(['{', '"'])) {
        return None;
    }
    let len = if c[2].is_empty() {
        init.len()
    } else {
        c[2].parse().ok()?
    };
    (len > 0 && init.len() <= len).then(|| St::Array {
        name: c[1].to_string(),
        ty,
        len,
        init,
    })
}

/// `g[3][4]` と `{{..}, {..}}` の初期値を読む。波括弧を省いた書き方は `None`。
fn grid_decl(decl: &str, ty: Ty, init: Option<&str>) -> Option<St> {
    let c = crate::util::rxc(r"^([A-Za-z_]\w*)\s*\[\s*(\d+)\s*\]\s*\[\s*(\d+)\s*\]$")
        .unwrap()
        .captures(decl)?;
    let dims: (usize, usize) = (c[2].parse().ok()?, c[3].parse().ok()?);
    let braced = |v: &str| {
        v.trim()
            .strip_prefix('{')?
            .strip_suffix('}')
            .map(split_args)
    };
    let mut rows = vec![];
    if let Some(v) = init {
        for row in braced(v)? {
            // `{0}` は全部 0
            if row.trim() == "0" && rows.is_empty() {
                break;
            }
            let row = braced(&row)?;
            if row.len() > dims.1 || row.iter().any(|x| x.contains(['{', '"'])) {
                return None;
            }
            rows.push(row);
        }
    }
    (dims.0 > 0 && dims.1 > 0 && rows.len() <= dims.0).then(|| St::Grid {
        name: c[1].to_string(),
        ty,
        dims,
        rows,
    })
}

/// 繰り返しの条件が「全部読めた」の `scanf`。
fn while_scanf(line: &str) -> Option<St> {
    let re = crate::util::rxc(r"^while\s*\(\s*(scanf\s*\(.*\))\s*==\s*(\d+)\s*\)\s*\{$").unwrap();
    let c = re.captures(line)?;
    let St::Read { vars } = scanf_stmt(&format!("{};", &c[1]))? else {
        return None;
    };
    (c[2].parse() == Ok(vars.len())).then_some(St::WhileRead { vars })
}

/// 数値と単語(`%s`)を読む `scanf`。数値は `&名前`、単語は配列の名前の形に限る。幅の指定は扱わない。
fn scanf_stmt(line: &str) -> Option<St> {
    let c = crate::util::rxc(r#"^scanf\s*\(\s*"([^"\\]*)"\s*,(.*)\)\s*;$"#)
        .unwrap()
        .captures(line)?;
    let types: Vec<Ty> = c[1]
        .split('%')
        .map(str::trim)
        .enumerate()
        .filter(|(i, s)| !(*i == 0 && s.is_empty()))
        .map(|(i, s)| match (i, s) {
            (0, _) => None,
            (_, "d" | "i") => Some(Ty::Int),
            (_, "ld" | "lld") => Some(Ty::Long),
            (_, "lf") => Some(Ty::Double),
            (_, "s") => Some(Ty::Str),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let name = crate::util::rxc(r"^&\s*([A-Za-z_]\w*)$").unwrap();
    let word = crate::util::rxc(r"^([A-Za-z_]\w*)$").unwrap();
    let args = split_args(&c[2]);
    if args.len() != types.len() {
        return None;
    }
    let names: Vec<String> = args
        .iter()
        .zip(&types)
        .map(|(a, t)| {
            if *t == Ty::Str { &word } else { &name }
                .captures(a.trim())
                .map(|m| m[1].to_string())
        })
        .collect::<Option<_>>()?;
    (!types.is_empty() && types.len() == names.len()).then(|| St::Read {
        vars: names.into_iter().zip(types).collect(),
    })
}

// ---------------- C → 中間表現 ----------------

/// 数値の `#define 名前 値` を、使う場所へ書き込む(行数は変えない)。
/// 引数つきマクロ、数値の式でない値、同じ名前の再定義や `#undef` は書き換えずに知らせる。
pub(crate) fn expand_defines(src: &str, name: &str, rep: &mut Vec<String>) -> String {
    let define = crate::util::rxc(r"^\s*#\s*define\s+([A-Za-z_]\w*)(\(?)(.*)$").unwrap();
    let undef = crate::util::rxc(r"^\s*#\s*undef\s+([A-Za-z_]\w*)").unwrap();
    let number = crate::util::rxc(r"^(\d+(\.\d+)?|\.\d+)$").unwrap();
    let simple = crate::util::rxc(r"^[-+*/%()<>|&^~ \t.0-9A-Za-z_]+$").unwrap();
    // 文字列・文字は読み飛ばし、名前だけを置き換える
    let token =
        crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\b\d[\w.]*|\b[A-Za-z_]\w*"#)
            .unwrap();
    let word = crate::util::rxc(r"\b[A-Za-z_]\w*").unwrap();
    let src = &strip_conditionals(&strip_block_comments(src), name, rep);
    let mut values: HashMap<String, String> = HashMap::new();
    let mut banned: Vec<String> = undef_names(src, &define, &undef);
    banned.dedup();
    let mut out = String::new();
    for (i, line) in src.lines().enumerate() {
        let replace = |t: &str, values: &HashMap<String, String>| {
            token
                .replace_all(t, |c: &regex::Captures| {
                    values
                        .get(&c[0])
                        .cloned()
                        .unwrap_or_else(|| c[0].to_string())
                })
                .into_owned()
        };
        if let Some(c) = define.captures(line) {
            let key = c[1].to_string();
            let body = c[3]
                .split("//")
                .next()
                .unwrap_or("")
                .split("/*")
                .next()
                .unwrap_or("")
                .trim();
            if !body.is_empty() {
                let value = replace(body, &values);
                let known = word
                    .find_iter(&value)
                    .all(|m| value[..m.start()].ends_with(|ch: char| ch.is_ascii_digit()));
                if c[2].is_empty() && !banned.contains(&key) && simple.is_match(&value) && known {
                    let value = if number.is_match(&value) {
                        value
                    } else {
                        format!("({value})")
                    };
                    values.insert(key, value);
                } else {
                    rep.push(format!("{name}:{}: #define は未対応 `{key}`", i + 1));
                }
            }
        } else if line.trim_start().starts_with('#') {
            out.push_str(line);
        } else {
            out.push_str(&replace(line, &values));
        }
        out.push('\n');
    }
    out
}

/// `#ifdef` / `#ifndef` / `#if 0` / `#if defined(X)` で外れる行を空行にする。
/// 式を評価する `#if` や `#elif` は解釈せず、すべての行を残して知らせる。
/// `_` で始まる名前(コンパイラが定義するもの)は未定義とみなして知らせる。
fn strip_conditionals(src: &str, name: &str, rep: &mut Vec<String>) -> String {
    let directive =
        crate::util::rxc(r"^\s*#\s*(ifdef|ifndef|if|elif|else|endif|define|undef)\b\s*(.*)$")
            .unwrap();
    let defined_re = crate::util::rxc(r"^(!?)\s*defined\s*\(?\s*([A-Za-z_]\w*)\s*\)?$").unwrap();
    let ident = crate::util::rxc(r"^[A-Za-z_]\w*").unwrap();
    let mut defined: Vec<String> = vec![];
    // (この枝が有効か, 条件を解釈できたか)
    let mut stack: Vec<(bool, bool)> = vec![];
    let mut out = String::new();
    for (i, line) in src.lines().enumerate() {
        let active = stack.iter().all(|s| s.0);
        let mut keep = active;
        if let Some(c) = directive.captures(line) {
            let rest = c[2]
                .split("//")
                .next()
                .unwrap_or("")
                .split("/*")
                .next()
                .unwrap_or("")
                .trim();
            let key = ident
                .find(rest)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            let mut lookup = |n: &str| {
                if n.starts_with('_') && !defined.iter().any(|d| d == n) {
                    rep.push(format!("{name}:{}: `{n}` は未定義とみなします", i + 1));
                }
                defined.iter().any(|d| d == n)
            };
            match &c[1] {
                "ifdef" | "ifndef" | "if" => {
                    keep = false;
                    let value = match &c[1] {
                        "ifdef" => Some(lookup(&key)),
                        "ifndef" => Some(!lookup(&key)),
                        _ if rest == "0" => Some(false),
                        _ if rest == "1" => Some(true),
                        _ => defined_re
                            .captures(rest)
                            .map(|m| lookup(&m[2]) != (&m[1] == "!")),
                    };
                    if value.is_none() && active {
                        rep.push(format!(
                            "{name}:{}: #if の式は未対応。すべての行を残します",
                            i + 1
                        ));
                    }
                    stack.push((value.unwrap_or(true), value.is_some()));
                }
                "elif" => {
                    keep = false;
                    if let Some(top) = stack.last_mut() {
                        rep.push(format!(
                            "{name}:{}: #elif は未対応。すべての行を残します",
                            i + 1
                        ));
                        *top = (true, false);
                    }
                }
                "else" => {
                    keep = false;
                    if let Some(top) = stack.last_mut() {
                        top.0 = !top.0 || !top.1;
                    }
                }
                "endif" => {
                    keep = false;
                    stack.pop();
                }
                "define" if active => defined.push(key),
                "undef" if active => defined.retain(|d| *d != key),
                _ => {}
            }
        }
        if keep {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

/// `#undef` される名前と、2 回以上定義される名前。
fn undef_names(src: &str, define: &Regex, undef: &Regex) -> Vec<String> {
    let mut seen: Vec<String> = vec![];
    let mut bad = vec![];
    for line in src.lines() {
        if let Some(c) = define.captures(line) {
            let key = c[1].to_string();
            if seen.contains(&key) {
                bad.push(key);
            } else {
                seen.push(key);
            }
        } else if let Some(c) = undef.captures(line) {
            bad.push(c[1].to_string());
        }
    }
    bad.sort();
    bad
}

pub(crate) fn parse_c_with(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    keep_return: bool,
) -> Vec<St> {
    parse_c_body(src, name, rep, keep_return, &[], false)
}

/// `c2f` 用。Python・Go 向けの `printf` の書き換えは使わず、Fortran 向けに読む。
fn parse_c_fortran(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    keep_return: bool,
    strings: &[String],
) -> Vec<St> {
    parse_c_body(src, name, rep, keep_return, strings, true)
}

/// コメントと文字列を除いた行。
fn bare_code(l: &str) -> String {
    let quoted = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).unwrap();
    quoted
        .replace_all(l, "\"\"")
        .split("//")
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// 本体が次の行から始まる見出し(`if (..)`・`else if (..)`・`else`・`for (..)`・`while (..)`)か。
fn is_open_header(code: &str) -> bool {
    let c = code.strip_prefix('}').unwrap_or(code).trim_start();
    if c == "else" {
        return true;
    }
    let c = c.strip_prefix("else ").unwrap_or(c).trim_start();
    let Some(rest) = ["if", "for", "while"]
        .iter()
        .find_map(|k| c.strip_prefix(k))
        .map(str::trim_start)
    else {
        return false;
    };
    if !rest.starts_with('(') {
        return false;
    }
    let mut depth = 0;
    let close = rest.char_indices().find(|(_, x)| {
        depth += match x {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        depth == 0
    });
    close.is_some_and(|(i, _)| i + 1 == rest.len())
}

/// `i` 行目から始まる 1 つの文を、本体を必ず波括弧で囲んだ形にして `out` へ足す。次の行の番号を返す。
fn brace_statement(lines: &[String], i: usize, out: &mut Vec<String>) -> usize {
    let one_line = crate::util::rxc(r"^(?:\}\s*)?(?:else\s+)?if\s*\(.*\)\s*[^{}()\s].*;$").unwrap();
    let plain_else = crate::util::rxc(r"^(\}\s*)?else\s+([^{\s].*;)$").unwrap();
    let mut line = lines[i].trim().to_string();
    let mut code = bare_code(&line);
    let mut next = i + 1;
    let follows_else = |k: usize| {
        lines.get(k).is_some_and(|l| {
            let c = bare_code(l);
            c == "else" || c.starts_with("else ") || c.starts_with("else{")
        })
    };
    // `else 文;` は見出しと本体に分ける
    if let Some(m) = plain_else
        .captures(&line)
        .filter(|m| !m[2].starts_with("if"))
    {
        let header = format!("{}else {{", m.get(1).map_or("", |_| "} "));
        out.extend([header, m[2].to_string(), "}".to_string()]);
        return next;
    }
    // 1 行の `if (c) 文;` に `else` が続くときも分ける
    if follows_else(next) && one_line.is_match(&code) {
        let open = line.find('(').unwrap_or(0);
        let mut depth = 0;
        let close = line[open..].char_indices().find(|(_, x)| {
            depth += match x {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth == 0
        });
        if let Some((c, _)) = close {
            let (h, body) = line.split_at(open + c + 1);
            out.extend([format!("{h} {{"), body.trim().to_string()]);
            let mut closing = lines.to_vec();
            closing[next] = format!("}} {}", lines[next].trim());
            return next + brace_statement(&closing[next..], 0, out);
        }
    }
    if code == "do" && next < lines.len() {
        if lines[next].trim() == "{" {
            line = "do {".to_string();
            code = line.clone();
            next += 1;
        } else {
            out.push("do {".to_string());
            let after = brace_statement(lines, next, out);
            if let Some(w) = lines
                .get(after)
                .map(|l| l.trim())
                .filter(|l| l.starts_with("while"))
            {
                out.push(format!("}} {w}"));
                return after + 1;
            }
            out.push("}".to_string());
            return after;
        }
    }
    if is_open_header(&code) {
        if lines.get(next).is_some_and(|l| l.trim() == "{") {
            line = format!("{line} {{");
            code = format!("{code} {{");
            next += 1;
        } else if next < lines.len() {
            let is_if = code.contains("if");
            out.push(format!("{line} {{"));
            next = brace_statement(lines, next, out);
            if is_if && follows_else(next) {
                let mut joined = lines.to_vec();
                joined[next] = format!("}} {}", lines[next].trim());
                return next + brace_statement(&joined[next..], 0, out);
            }
            out.push("}".to_string());
            return next;
        }
    }
    out.push(line);
    if !code.ends_with('{') {
        return next;
    }
    // 波括弧のある本体: 閉じる行まで、中の文を 1 つずつ
    while next < lines.len() {
        let c = bare_code(&lines[next]);
        if c.starts_with('}') {
            if c.contains("else") {
                return next + brace_statement(&lines[next..], 0, out);
            }
            if follows_else(next + 1) {
                let mut joined = lines.to_vec();
                joined[next + 1] = format!("}} {}", lines[next + 1].trim());
                return next + 1 + brace_statement(&joined[next + 1..], 0, out);
            }
            out.push(lines[next].clone());
            return next + 1;
        }
        next = brace_statement(lines, next, out);
    }
    next
}

/// 式の中の `++i`・`i++`(`--` も)を、別の文に分けて同じ意味になる形だけ書き換える。
/// 対象は、その変数がその文に 1 回だけ現れ、`&&`・`||`・`?:` が無いもの。前置は文の前、後置は文の後に出す。
/// `if (..) {` と `} while (..);` の後置は、条件の結果を変数に取ってから増減する。`while (..) {` の条件は `while (1)` と `break` に開く。
/// `} else if (..) {` は中の `if` に開いてから扱う。`return x++;` は自動変数なら増減を捨てる。
/// `for` などはそのまま残し、レポートに出る。
fn lower_increments(src: &str) -> String {
    let quoted = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).unwrap();
    let token = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|(?:(\+\+|--)\s*([A-Za-z_]\w*))|(?:\b([A-Za-z_]\w*)(\+\+|--))"#).unwrap();
    let alone =
        crate::util::rxc(r"^(?:(?:\+\+|--)\s*[\w\[\]]+|[\w\[\]]+\s*(?:\+\+|--))\s*;$").unwrap();
    let other = crate::util::rxc(r"^(?:for|while|do|else|case|default|switch|goto)\b|^\}").unwrap();
    let mut out = String::new();
    // 後置の条件の結果を、増減の前に取っておく変数の番号
    let mut temps = 0;
    for line in open_else_if(src).lines() {
        let l = strip_comment(line);
        let t = l.trim();
        let code = quoted.replace_all(t, "\"\"").to_string();
        let is_do = code.starts_with("} while") && code.ends_with(';');
        let is_if = code.starts_with("if ") || code.starts_with("if(");
        let simple =
            code.ends_with(';') && code.matches(';').count() == 1 && !code.contains('{') && !is_if;
        let is_while =
            (code.starts_with("while ") || code.starts_with("while(")) && code.ends_with('{');
        let found: Vec<regex::Captures> = token
            .captures_iter(t)
            .filter(|c| c.get(2).is_some() || c.get(3).is_some())
            .collect();
        let usable = found.len() == 1
            && (simple || ((is_if || is_while) && code.ends_with('{')))
            && !(is_do && code.matches(';').count() != 1)
            && (is_while || is_do || !other.is_match(&code))
            && !alone.is_match(&code)
            && !["&&", "||", "?"].iter().any(|x| code.contains(x));
        let rewritten = usable.then(|| {
            let c = &found[0];
            let all = c.get(0)?;
            let (var, op, prefix) = match c.get(2) {
                Some(v) => (v.as_str(), &c[1], true),
                None => (c.get(3)?.as_str(), &c[4], false),
            };
            let before = t[..all.start()].trim_end();
            let after = t[all.end()..].trim_start();
            // 配列の要素・構造体の欄・ポインタに付く `++` は扱わない
            if after.starts_with(['[', '.', '('])
                || after.starts_with("->")
                || before.ends_with(['.', '*', '&'])
                || before.ends_with("->")
            {
                return None;
            }
            let uses = crate::util::rxc(&format!(r"\b{var}\b"))
                .unwrap()
                .find_iter(&code)
                .count();
            if uses != 1 {
                return None;
            }
            if !prefix && code.starts_with("return") {
                // この関数の自動変数なら、戻った後に値は残らないので、後置の増減は捨ててよい
                let local = crate::util::rxc(&format!(
                    r"(?m)^\s*(?:int|long|double|float|char)\b[^;(]*\b{var}\b"
                ))
                .unwrap();
                return local
                    .is_match(src)
                    .then(|| format!("{}{var}{}", &t[..all.start()], &t[all.end()..]));
            }
            let body = format!("{}{var}{}", &t[..all.start()], &t[all.end()..]);
            let step = format!("{var}{op};");
            if is_if || is_do {
                let (head, tail) = if is_if { ("if", "{") } else { ("} while", ";") };
                let cond = body
                    .strip_prefix(head)?
                    .trim()
                    .strip_suffix(tail)?
                    .trim_end()
                    .strip_prefix('(')?
                    .strip_suffix(')')?;
                if prefix {
                    return Some(format!("{step}\n{body}"));
                }
                temps += 1;
                let keep = format!("int pl_c{temps} = ({cond}) != 0;\n{step}");
                return Some(if is_if {
                    format!("{keep}\nif (pl_c{temps}) {{")
                } else {
                    format!("{keep}\n}} while (pl_c{temps});")
                });
            }
            if is_while {
                // 条件は毎回、先頭で調べる。後置は、条件を抜けるときも 1 回増える
                let cond = body
                    .strip_prefix("while")?
                    .trim()
                    .strip_suffix('{')?
                    .trim_end()
                    .strip_prefix('(')?
                    .strip_suffix(')')?;
                return Some(if prefix {
                    format!("while (1) {{\n{step}\nif (!({cond})) {{\nbreak;\n}}")
                } else {
                    format!("while (1) {{\nif (!({cond})) {{\n{step}\nbreak;\n}}\n{step}")
                });
            }
            Some(if prefix {
                format!("{step}\n{body}")
            } else {
                format!("{body}\n{step}")
            })
        });
        match rewritten.flatten() {
            Some(r) => out.push_str(&r),
            None => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// 条件に `++` / `--` のある `} else if (..) {` は、`} else {` と中の `if` に開く(増減の文を置けるように)。
fn open_else_if(src: &str) -> String {
    let head = crate::util::rxc(r"^\}\s*else\s+(if\s*\(.*\)\s*\{)$").unwrap();
    let op = crate::util::rxc(r"\+\+|--").unwrap();
    let mut lines: Vec<String> = src.lines().map(str::to_string).collect();
    let mut i = 0;
    while i < lines.len() {
        let t = strip_comment(&lines[i]).trim().to_string();
        let Some(m) = head.captures(&t).filter(|_| op.is_match(&bare_code(&t))) else {
            i += 1;
            continue;
        };
        // この `if` から続く `else` の連なりが閉じる行
        let mut depth = 1i32;
        let end = (i + 1..lines.len()).find(|&k| {
            let c = bare_code(&lines[k]);
            if depth == 1 && c == "}" {
                return true;
            }
            depth += c.matches('{').count() as i32 - c.matches('}').count() as i32;
            false
        });
        if let Some(end) = end {
            lines.insert(end + 1, "}".to_string());
            let inner = m[1].to_string();
            lines.splice(i..=i, ["} else {".to_string(), inner]);
        }
        i += 1;
    }
    let mut r = lines.join("\n");
    r.push('\n');
    r
}

/// 丸括弧が閉じていない行(複数行にわたる条件や呼び出し)は、閉じる行までを 1 行にまとめる。
/// ブロックコメントが関わる行と、20 行を超えて閉じないものはまとめない。
fn join_conditions(src: &str) -> Vec<String> {
    let open = |l: &str| {
        let c = bare_code(l);
        c.matches('(').count() as i32 - c.matches(')').count() as i32
    };
    let lines: Vec<&str> = src.lines().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        let mut depth = open(lines[i]);
        let mut end = i;
        let comment =
            |l: &str| l.contains("/*") || l.contains("*/") || l.trim_start().starts_with('*');
        while depth > 0 && end + 1 < lines.len() && end - i < 20 && !comment(lines[end]) {
            end += 1;
            depth += open(lines[end]);
        }
        if depth == 0 && end > i && !comment(lines[end]) {
            // 行末の `//` コメントは、つなぐ前に落とす
            let mut joined = strip_comment(lines[i]);
            for l in &lines[i + 1..=end] {
                joined = format!("{joined} {}", strip_comment(l).trim());
            }
            out.push(joined);
            i = end + 1;
        } else {
            out.push(lines[i].to_string());
            i += 1;
        }
    }
    out
}

/// 文字列と `//` コメントの外にある `/* */` を除く。行の数は変えない。
fn strip_block_comments(src: &str) -> String {
    let token =
        crate::util::rxc(r#""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|//[^\n]*|(?s:/\*.*?\*/)"#)
            .unwrap();
    token
        .replace_all(src, |c: &regex::Captures| match c[0].starts_with("/*") {
            true => format!(" {}", "\n".repeat(c[0].matches('\n').count())),
            false => c[0].to_string(),
        })
        .lines()
        .map(|l| format!("{}\n", l.trim_end()))
        .collect()
}

/// 文字列の外にある行末の `//` コメントを除く。
fn strip_comment(l: &str) -> String {
    let token = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|//.*"#).unwrap();
    token
        .replace_all(l, |c: &regex::Captures| {
            if c[0].starts_with("//") {
                String::new()
            } else {
                c[0].to_string()
            }
        })
        .trim_end()
        .to_string()
}

/// 波括弧を省いた `if`・`else`・`for`・`while` の本体を波括弧で囲む。省いたままだと、
/// 条件の行だけが TODO になり、本体が無条件に実行される出力になってしまう。
fn add_braces(src: &str) -> String {
    let lines = join_conditions(src);
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        i = brace_statement(&lines, i, &mut out);
    }
    let mut r = out.join("\n");
    r.push('\n');
    r
}

/// 繰り返しの回数がループの変数の範囲で表せない `for`(条件が `j + 1 < n`、`i < n && x` など)を、
/// `初期化; while (条件) { 本体; 更新; }` に開く。`continue` の前にも更新を置く。
/// 本体に内側の繰り返しと `continue` の両方があるなど、安全に開けない形はそのまま残す(TODO になる)。
fn lower_general_for(src: &str) -> String {
    let head = crate::util::rxc(r"^for\s*\(([^;]*);([^;]*);([^;]*)\)\s*\{$").unwrap();
    let init_var = crate::util::rxc(r"^\s*(?:(?:int|long)\s+)?(\w+)\s*=[^=,]+$").unwrap();
    let range = crate::util::rxc(
        r"^\s*(\w+)\s*(?:<=|<|>=|>)([^<>=!&|?]+|[^<>=!&|?]*(?:<<|>>)[^<>=!&|?]*)$",
    )
    .unwrap();
    let step_var =
        crate::util::rxc(r"^\s*(?:\+\+|--)?\s*(\w+)\s*(?:\+\+|--|\+=.+|-=.+)?\s*$").unwrap();
    let quoted = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).unwrap();
    let loop_word = crate::util::rxc(r"\b(?:for|while|do)\b").unwrap();
    let cont = crate::util::rxc(r"\bcontinue\b").unwrap();
    let one_line_cont = crate::util::rxc(r"^(if\s*\(.*\))\s*continue\s*;$").unwrap();
    let mut lines: Vec<String> = src.lines().map(str::to_string).collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim().to_string();
        let Some(c) = head.captures(&t) else {
            i += 1;
            continue;
        };
        let (init, cond, step) = (c[1].trim(), c[2].trim(), c[3].trim());
        let v = init_var.captures(init).map(|m| m[1].to_string());
        let simple = v.is_some()
            && range.captures(cond).map(|m| m[1].to_string()) == v
            && step_var.captures(step).map(|m| m[1].to_string()) == v;
        // 閉じ括弧の行を探す
        let mut depth = 0i32;
        let end = (i..lines.len()).find(|&k| {
            let l = quoted.replace_all(lines[k].split("//").next().unwrap_or(""), "");
            depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            depth == 0
        });
        let Some(end) = end.filter(|&e| !simple && lines[e].trim() == "}") else {
            i += 1;
            continue;
        };
        // 本体の `if (..) continue;` は波括弧つきに直す
        let mut body = vec![];
        for l in &lines[i + 1..end] {
            match one_line_cont.captures(l.trim()) {
                Some(m) => body.extend([
                    format!("{} {{", &m[1]),
                    "continue;".to_string(),
                    "}".to_string(),
                ]),
                None => body.push(l.clone()),
            }
        }
        let steps: Vec<String> = split_args(step)
            .into_iter()
            .filter(|x| !x.trim().is_empty())
            .map(|x| format!("{};", x.trim()))
            .collect();
        // この繰り返しに属する `continue;` の前にだけ更新を置く(内側の繰り返しのものは対象外)
        let mut blocks: Vec<bool> = vec![];
        let mut opened = vec![];
        let mut safe = true;
        for l in &body {
            let code = quoted
                .replace_all(l.split("//").next().unwrap_or(""), "")
                .trim()
                .to_string();
            let is_loop = loop_word.is_match(&code);
            // 波括弧の無い内側の繰り返しは、どこまでが本体か分からない
            if is_loop
                && !code.ends_with('{')
                && !code.starts_with('}')
                && cont.is_match(&body.join("\n"))
            {
                safe = false;
            }
            if cont.is_match(&code) && !blocks.contains(&true) {
                if code == "continue;" {
                    opened.extend(steps.iter().cloned());
                } else {
                    safe = false;
                }
            }
            opened.push(l.clone());
            for ch in code.chars() {
                match ch {
                    '{' => blocks.push(is_loop),
                    '}' => {
                        blocks.pop();
                    }
                    _ => {}
                }
            }
        }
        if !safe {
            i += 1;
            continue;
        }
        let declares = init.starts_with("int ") || init.starts_with("long ");
        let mut out = vec![];
        if declares {
            // 初期化で宣言した変数は、繰り返しの中だけのもの
            out.push("if (1) {".to_string());
        }
        if declares {
            out.push(format!("{init};"));
        } else {
            out.extend(
                split_args(init)
                    .into_iter()
                    .filter(|x| !x.trim().is_empty())
                    .map(|x| format!("{};", x.trim())),
            );
        }
        out.push(format!(
            "while ({}) {{",
            if cond.is_empty() { "1" } else { cond }
        ));
        out.extend(opened);
        out.extend(steps);
        out.push("}".to_string());
        if declares {
            out.push("}".to_string());
        }
        lines.splice(i..=end, out);
        i += 1;
    }
    let mut r = lines.join("\n");
    r.push('\n');
    r
}

/// `outer` は、この本体の外(関数の引数)で宣言された文字列の名前。
fn parse_c_body(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    keep_return: bool,
    outer: &[String],
    fortran: bool,
) -> Vec<St> {
    let src = &lower_general_for(&lower_increments(&add_braces(src)));
    let mainre = crate::util::rxc(r"^int\s+main\s*\(\s*(void)?\s*\)\s*\{$").unwrap();
    let decl =
        crate::util::rxc(r"^(int|long long|long|double|float|bool|_Bool)\s+([^;(=]+(?:=[^;]*)?);$")
            .unwrap();
    let forre = crate::util::rxc(r"^for\s*\(\s*(?:int\s+|long\s+)?(\w+)\s*=\s*([^;]+);\s*(\w+)\s*(<=|<|>=|>)\s*([^;]+);\s*(\w+)\s*(\+\+|--|\+=\s*(?:\([^()]*\)|[^()]+)|-=\s*(?:\([^()]*\)|[^()]+))\s*\)\s*\{$").unwrap();
    let whilere = crate::util::rxc(r"^while\s*\((.*)\)\s*\{$").unwrap();
    let ifre = crate::util::rxc(r"^(\}\s*else\s+)?if\s*\((.*)\)\s*\{$").unwrap();
    let elsere = crate::util::rxc(r"^\}\s*else\s*\{$").unwrap();
    let printf =
        crate::util::rxc(r#"^printf\s*\(\s*"((?:[^"\\]|\\.)*)"\s*(?:,(.*))?\)\s*;$"#).unwrap();
    let puts = crate::util::rxc(r#"^puts\s*\(\s*"((?:[^"\\]|\\.)*)"\s*\)\s*;$"#).unwrap();
    let assign = crate::util::rxc(
        r"^([A-Za-z_]\w*(?:\[[^\[\]]*\]){0,2})\s*(\+|-|\*|/|%|\||&|\^|<<|>>)?=\s*([^=].*);$",
    )
    .unwrap();
    let incdec = crate::util::rxc(r"^(?:(\w+(?:\[[^\[\]=]*\]){0,2})\s*(\+\+|--)|(\+\+|--)\s*(\w+(?:\[[^\[\]=]*\]){0,2}))\s*;$").unwrap();
    let spec = crate::util::rxc(r"%(-?\d+)?(?:\.(\d+))?(lld|ld|l?f|d|i|g|s|c|%)").unwrap();
    // 文字列変数は、Python・Go へ出すとき(`keep_return`)だけ扱う
    let funcs: Vec<String> = outer
        .iter()
        .filter(|s| s.ends_with("()"))
        .cloned()
        .collect();
    let mut strings = if keep_return || fortran {
        string_vars_with(src, &funcs)
    } else {
        vec![]
    };
    strings.extend_from_slice(outer);
    let string_decl = crate::util::rxc(&format!("^{STRING_DECL}$")).unwrap();
    let mut out = vec![];
    let mut in_main = false;
    let mut depth = 0usize;
    // `do {` の位置(`out` の添字)
    let mut dos: Vec<usize> = vec![];
    let dowhile = crate::util::rxc(r"^\}\s*while\s*\((.*)\)\s*;$").unwrap();
    for (i, line) in lower_switches(src, rep, name) {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("/*") || l.starts_with('*') {
            continue;
        }
        if !in_main {
            if mainre.is_match(l) {
                in_main = true;
                depth = 1;
            } else {
                rep.push(format!("{name}:{}: main の外は未対応 `{l}`", i + 1));
            }
            continue;
        }
        if let Some(c) = dowhile.captures(l) {
            if let Some(start) = dos.pop() {
                end_do_while(&mut out, start, c[1].trim(), rep, name);
                depth -= 1;
                continue;
            }
        }
        if crate::util::rxc(r"^do\s*\{$").unwrap().is_match(l) {
            dos.push(out.len());
            out.push(St::While("1 == 1".into()));
            depth += 1;
            continue;
        }
        let Some(l) = block_line(l, &mut out) else {
            depth -= 1;
            if depth == 0 {
                out.pop();
                in_main = false;
            }
            continue;
        };
        if l.starts_with("return") {
            if keep_return {
                let e = l
                    .trim_start_matches("return")
                    .trim()
                    .trim_end_matches(';')
                    .trim();
                out.push(St::Return(e.to_string()));
            }
            continue;
        }
        if let Some((cond, st)) = loop_jump(&l) {
            push_jump(&mut out, cond, st);
            continue;
        }
        if let Some(c) = forre.captures(&l) {
            let (v, a, cmp, b, s) = (&c[1], c[2].trim(), &c[4], c[5].trim(), c[7].trim());
            if c[3] != *v || c[6] != *v {
                todo(&mut out, rep, "for の形", name, i, &l);
                continue;
            }
            let down = cmp.starts_with('>');
            let step = match s {
                "++" | "--" => "1".to_string(),
                _ => s[2..].trim().to_string(),
            };
            // `i += -2` は `i -= 2` と同じ
            let negative = step.trim_matches(['(', ')']).trim().strip_prefix('-').map(|n| n.trim().to_string());
            let step = match negative {
                Some(n) if !n.is_empty() && n.chars().all(|ch| ch.is_ascii_digit()) => n,
                _ => step,
            };
            let outer = !crate::util::rxc(r"^for\s*\(\s*(?:int|long)\s").unwrap().is_match(&l);
            out.push(St::For { var: v.into(), from: a.into(), to: b.into(), incl: cmp.ends_with('='), down, step, outer });
            depth += 1;
        } else if let Some(c) = ifre.captures(&l) {
            if c.get(1).is_some() {
                out.push(St::ElseIf(c[2].trim().into()));
            } else {
                out.push(St::If(c[2].trim().into()));
                depth += 1;
            }
        } else if elsere.is_match(&l) {
            out.push(St::Else);
        } else if let Some(st) = while_scanf(&l) {
            out.push(st);
            depth += 1;
        } else if let Some(c) = whilere.captures(&l) {
            out.push(St::While(c[1].trim().into()));
            depth += 1;
        } else if let Some(c) = string_decl.captures(&l).filter(|c| strings.iter().any(|v| *v == c[1])) {
            out.push(St::Decl { name: c[1].into(), ty: Ty::Str, init: Some(c[2].into()) });
        } else if let Some(c) = decl.captures(&l) {
            let ty = match &c[1] {
                "int" => Ty::Int,
                "long" | "long long" => Ty::Long,
                "bool" | "_Bool" => Ty::Bool,
                _ => Ty::Double,
            };
            for v in split_args(&c[2]) {
                let (n, init) = match v.split_once('=') {
                    Some((a, b)) => (a.trim().to_string(), Some(b.trim().to_string())),
                    None => (v.trim().to_string(), None),
                };
                if n.contains('[') && !n.contains('*') {
                    if let Some(a) = array_decl(&n, ty, init.as_deref()).or_else(|| grid_decl(&n, ty, init.as_deref())) {
                        out.push(a);
                        continue;
                    }
                }
                if n.contains('[') || n.contains('*') {
                    todo(&mut out, rep, "配列・ポインタ", name, i, &l);
                    break;
                }
                out.push(St::Decl { name: n, ty, init });
            }
        } else if let Some(st) = scanf_stmt(&l) {
            out.push(st);
        } else if let Some(c) = printf.captures(&l) {
            let fmt = &c[1];
            let args = c.get(2).map(|m| split_args(m.as_str())).unwrap_or_default();
            // `c2f`: `%x`・`%c` などを含む書式は、連結の式にして Fortran の補助関数で組み立てられる場合に使う
            let joined = if fortran && crate::util::rxc(r"%[-+ 0]*\d*(?:ll|l)?[xXocu]|%[-+ 0]+\d*(?:\.\d*)?l?f").unwrap().is_match(fmt) {
                format_expr(fmt, &args).map(|e| f_integer_formats(&e)).filter(|e| !e.contains("pl_fmt"))
            } else {
                None
            };
            if let Some(e) = joined {
                push_prints(&mut out, vec![Part::Val { expr: e, ty: Ty::Str, width: None, prec: None, g: false }], false);
                continue;
            }
            let flagged = if fortran { f_flagged_ints(fmt, &args) } else { None };
            let (fmt, args) = match &flagged {
                Some((f, a)) => (f.as_str(), a.clone()),
                None => (fmt, args),
            };
            if needs_format_expr(fmt) {
                // Python・Go へは `sprintf` と同じ連結の式にして出す。他の出力先は黙って違う結果にせず TODO
                match format_expr(fmt, &args).filter(|_| keep_return && !fortran) {
                    Some(e) => push_prints(&mut out, vec![Part::Val { expr: e, ty: Ty::Str, width: None, prec: None, g: false }], false),
                    None => todo(&mut out, rep, "printf の書式", name, i, &l),
                }
                continue;
            }
            let (mut parts, mut last, mut k, mut bad) = (vec![], 0, 0, false);
            for m in spec.captures_iter(fmt) {
                let w = m.get(0).unwrap();
                parts.push(Part::Lit(unescape(&fmt[last..w.start()])));
                last = w.end();
                let conv = &m[3];
                if conv == "%" {
                    parts.push(Part::Lit("%".into()));
                    continue;
                }
                let Some(a) = args.get(k) else {
                    bad = true;
                    break;
                };
                k += 1;
                let width = m.get(1).and_then(|x| x.as_str().parse::<i64>().ok());
                if width.map(|x| x < 0).unwrap_or(false) {
                    bad = true; // 左寄せは未対応
                }
                let ty = match conv {
                    "d" | "i" => Ty::Int,
                    "ld" | "lld" => Ty::Long,
                    "s" | "c" => Ty::Str,
                    _ => Ty::Double,
                };
                if conv == "c" || (conv == "s" && !a.starts_with('"') && !a.starts_with("rs_fmtd(") && !a.starts_with("pl_arg(") && !strings.contains(a) && !is_string_call(a, &strings)) {
                    bad = true;
                }
                let prec = m.get(2).and_then(|x| x.as_str().parse().ok()).or(if conv.ends_with('f') { Some(6) } else { None });
                parts.push(Part::Val { expr: a.clone(), ty, width: width.map(|x| x as usize), prec, g: conv == "g" });
            }
            parts.push(Part::Lit(unescape(&fmt[last..])));
            if bad || k != args.len() {
                todo(&mut out, rep, "printf の書式", name, i, &l);
                continue;
            }
            push_prints(&mut out, parts, false);
        } else if let Some(c) = puts.captures(&l) {
            push_prints(&mut out, vec![Part::Lit(unescape(&c[1]))], true);
        } else if let Some(c) = incdec.captures(&l).filter(|_| l.matches("++").count() + l.matches("--").count() == 1) {
            let (v, op) = match c.get(1) {
                Some(v) => (v.as_str(), &c[2]),
                None => (&c[4], &c[3]),
            };
            out.push(St::Assign { lhs: v.into(), op: op[..1].into(), rhs: "1".into() });
        } else if let Some(c) = assign.captures(&l) {
            out.push(St::Assign { lhs: c[1].into(), op: c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(), rhs: c[3].trim().into() });
        } else if let Some(c) = crate::util::rxc(r"^([A-Za-z_]\w*)\s*\((.*)\)\s*;$").unwrap().captures(&l).filter(|c| {
            // 文字列定数の引数は Python・Go へ出すときだけ受け付ける。定数の中の記号は判定しない
            let bare = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap().replace_all(&c[2], if keep_return || fortran { "0" } else { "\"" });
            !crate::util::rxc(r#""|&|->|[A-Za-z_\]]\."#).unwrap().is_match(&bare)
        } && !["if", "while", "for", "return", "switch", "printf", "puts", "sizeof"].contains(&&c[1])) {
            // 値を使わない関数呼び出し文(`show(a);`)
            let args: Vec<String> = split_args(&c[2]).iter().map(|a| a.trim().to_string()).collect();
            out.push(St::Call(format!("{}({})", &c[1], args.join(", "))));
        } else {
            todo(&mut out, rep, "C", name, i, &l);
        }
    }
    lower_ternaries(out, rep, name)
}

/// `switch` を `if / else if` の行に書き換える。戻り値は (元の行番号, 行)。
/// 各 case が `break;` か `return` で終わる形だけ。それ以外はブロックごと 1 行にして TODO に回す。
fn lower_switches(src: &str, rep: &mut Vec<String>, name: &str) -> Vec<(usize, String)> {
    let lines: Vec<(usize, String)> = src
        .lines()
        .enumerate()
        .map(|(i, l)| (i, l.split("//").next().unwrap_or("").trim().to_string()))
        .collect();
    expand_switches(&lines, rep, name)
}

fn expand_switches(
    lines: &[(usize, String)],
    rep: &mut Vec<String>,
    name: &str,
) -> Vec<(usize, String)> {
    let head = crate::util::rxc(r"^switch\s*\((.*)\)\s*\{$").unwrap();
    let quoted = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#).unwrap();
    let braces = |l: &str| {
        let l = quoted.replace_all(l, "");
        l.matches('{').count() as i32 - l.matches('}').count() as i32
    };
    let mut out = vec![];
    let mut i = 0;
    while i < lines.len() {
        let (no, line) = &lines[i];
        let Some(c) = head.captures(line) else {
            out.push(lines[i].clone());
            i += 1;
            continue;
        };
        let (mut depth, mut end) = (1, i + 1);
        while end < lines.len() {
            depth += braces(&lines[end].1);
            if depth == 0 {
                break;
            }
            end += 1;
        }
        if end == lines.len() {
            out.push(lines[i].clone());
            i += 1;
            continue;
        }
        let body = expand_switches(&lines[i + 1..end], rep, name);
        match switch_to_if(c[1].trim(), &body, &braces) {
            Some(v) => out.extend(v.into_iter().map(|l| (*no, l))),
            None => {
                rep.push(format!("{name}:{}: switch の形は未対応", no + 1));
                out.push((*no, format!("switch ({});", c[1].trim())));
            }
        }
        i = end + 1;
    }
    out
}

fn switch_to_if(
    expr: &str,
    body: &[(usize, String)],
    braces: &dyn Fn(&str) -> i32,
) -> Option<Vec<String>> {
    // 条件を何度も評価するので、副作用のない式だけ
    if !crate::util::rxc(r"^[A-Za-z_]\w*(\s*(%|\+|-|\*|/)\s*(\d+|[A-Za-z_]\w*))?$")
        .unwrap()
        .is_match(expr)
    {
        return None;
    }
    let label = crate::util::rxc(r"^(?:case\s+(-?\d+)|default)\s*:\s*").unwrap();
    let brk = crate::util::rxc(r"(^|;|\})\s*break\s*;$").unwrap();
    let loop_head = crate::util::rxc(r"^(for|while|do)\b").unwrap();
    struct Arm {
        values: Vec<String>,
        default: bool,
        body: Vec<String>,
        closed: bool,
    }
    let mut arms: Vec<Arm> = vec![];
    // case の中のブロック。true は繰り返し(その中の break は switch と無関係)
    let mut blocks: Vec<bool> = vec![];
    // `case 1: {` のように case 全体を波括弧で囲む形
    let mut braced = false;
    for (_, raw) in body {
        let mut l = raw.as_str();
        if blocks.is_empty() {
            while let Some(c) = label.captures(l) {
                if arms.last().is_none_or(|a| !a.body.is_empty() || a.closed) {
                    if arms.last().is_some_and(|a| !a.closed) {
                        return None; // 次の case へ落ちる形
                    }
                    arms.push(Arm {
                        values: vec![],
                        default: false,
                        body: vec![],
                        closed: false,
                    });
                }
                let arm = arms.last_mut()?;
                match c.get(1) {
                    Some(v) => arm.values.push(v.as_str().to_string()),
                    None => arm.default = true,
                }
                l = l[c[0].len()..].trim();
            }
        }
        if l.is_empty() {
            continue;
        }
        let arm = arms.last_mut()?;
        if blocks.is_empty() {
            if l == "{" && arm.body.is_empty() && !braced {
                braced = true;
                continue;
            }
            if l == "}" && braced {
                braced = false;
                continue;
            }
        }
        if arm.closed {
            return None;
        }
        if blocks.is_empty() {
            if let Some(c) = brk.captures(l) {
                let rest = l[..c.get(0)?.start() + c[1].len()].trim();
                if !rest.is_empty() {
                    arm.body.push(rest.to_string());
                }
                arm.closed = true;
                continue;
            }
            if l.starts_with("return") {
                arm.closed = true;
            }
        }
        let in_loop = blocks.contains(&true) || loop_head.is_match(l);
        if !in_loop && crate::util::rxc(r"\bbreak\b").unwrap().is_match(l) {
            return None; // if の中の break は switch を抜ける意味になる
        }
        let n = braces(l);
        if l.starts_with('}') && n == 0 {
            // `} else {`
        } else if n > 0 {
            blocks.extend((0..n).map(|_| loop_head.is_match(l)));
        } else {
            for _ in 0..-n {
                blocks.pop();
            }
        }
        arm.body.push(l.to_string());
    }
    // 最後の case は break がなくてもよい。default は最後に回す
    let n = arms.len();
    if arms.iter().take(n.saturating_sub(1)).any(|a| !a.closed) {
        return None;
    }
    arms.sort_by_key(|a| a.default);
    let mut out = vec![];
    for (k, a) in arms.iter().enumerate() {
        let cond = a
            .values
            .iter()
            .map(|v| format!("{expr} == {v}"))
            .collect::<Vec<_>>()
            .join(" || ");
        match (k, a.default) {
            (0, true) => out.push("if (1 == 1) {".to_string()),
            (0, false) => out.push(format!("if ({cond}) {{")),
            (_, true) => out.push("} else {".to_string()),
            (_, false) => out.push(format!("}} else if ({cond}) {{")),
        }
        out.extend(a.body.iter().cloned());
    }
    if n > 0 {
        out.push("}".to_string());
    }
    Some(out)
}

/// `do { .. } while (c);` を「無限ループの末尾で抜ける」形にする。
/// このループ自身の `continue` は条件の確認を飛ばしてしまうので TODO にする。
fn end_do_while(out: &mut Vec<St>, start: usize, cond: &str, rep: &mut Vec<String>, name: &str) {
    // 内側のブロックごとに「繰り返しかどうか」を積む
    let mut blocks: Vec<bool> = vec![];
    for s in out[start + 1..].iter_mut() {
        match s {
            St::For { .. } | St::While(_) | St::WhileRead { .. } => blocks.push(true),
            St::If(_) => blocks.push(false),
            St::End => {
                blocks.pop();
            }
            St::Continue if !blocks.contains(&true) => {
                rep.push(format!("{name}: do-while の中の continue は未対応"));
                *s = St::Todo("do-while の continue".into());
            }
            _ => {}
        }
    }
    out.extend([St::If(format!("!({cond})")), St::Break, St::End, St::End]);
}

/// 文字列・文字の外で、括弧の外にある `c ? a : b` を 3 つに分ける。全体を囲む括弧は外す。
fn split_ternary(e: &str) -> Option<(String, String, String)> {
    let e = e.trim();
    let (mut depth, mut quote, mut esc) = (0i32, None, false);
    let (mut q, mut nested) = (None, 0);
    let mut closed_early = false;
    for (i, ch) in e.char_indices() {
        if let Some(open) = quote {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' | '[' => depth += 1,
            ')' | ']' => {
                depth -= 1;
                if depth == 0 && i + 1 < e.len() {
                    closed_early = true;
                }
            }
            '?' if depth == 0 && q.is_none() => q = Some(i),
            '?' if depth == 0 => nested += 1,
            ':' if depth == 0 && nested > 0 => nested -= 1,
            ':' if depth == 0 => {
                let q = q?;
                let part = |s: &str| s.trim().to_string();
                return Some((part(&e[..q]), part(&e[q + 1..i]), part(&e[i + 1..])));
            }
            _ => {}
        }
    }
    if e.starts_with('(') && e.ends_with(')') && !closed_early {
        return split_ternary(&e[1..e.len() - 1]);
    }
    None
}

/// 文字列・文字の外に `?` があるか。
fn has_ternary(e: &str) -> bool {
    crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'"#)
        .unwrap()
        .replace_all(e, "")
        .contains('?')
}

/// 値全体が三項演算子の代入・return を `if / else` にする。分けられなければ `None`。
fn branch(e: &str, make: &dyn Fn(String) -> St) -> Option<Vec<St>> {
    if !has_ternary(e) {
        return Some(vec![make(e.to_string())]);
    }
    let (c, a, b) = split_ternary(e)?;
    if has_ternary(&c) {
        return None;
    }
    let mut out = vec![St::If(c)];
    out.extend(branch(&a, make)?);
    out.push(St::Else);
    out.extend(branch(&b, make)?);
    out.push(St::End);
    Some(out)
}

/// 三項演算子を、どの出力先でも書ける形にする。式の一部だけが三項演算子のものは TODO。
fn lower_ternaries(sts: Vec<St>, rep: &mut Vec<String>, name: &str) -> Vec<St> {
    let mut out = vec![];
    let mut unsupported = |out: &mut Vec<St>, e: &str| {
        rep.push(format!("{name}: 三項演算子の形は未対応 `{e}`"));
        out.push(St::Todo(format!("三項演算子: {e}")));
    };
    for st in sts {
        match st {
            St::Assign { lhs, op, rhs } if has_ternary(&rhs) => {
                match branch(&rhs, &|v| St::Assign {
                    lhs: lhs.clone(),
                    op: op.clone(),
                    rhs: v,
                }) {
                    Some(v) => out.extend(v),
                    None => unsupported(&mut out, &rhs),
                }
            }
            St::Decl {
                name: var,
                ty,
                init: Some(e),
            } if has_ternary(&e) => {
                out.push(St::Decl {
                    name: var.clone(),
                    ty,
                    init: None,
                });
                match branch(&e, &|v| St::Assign {
                    lhs: var.clone(),
                    op: String::new(),
                    rhs: v,
                }) {
                    Some(v) => out.extend(v),
                    None => unsupported(&mut out, &e),
                }
            }
            St::Return(e) if has_ternary(&e) => match branch(&e, &St::Return) {
                Some(v) => out.extend(v),
                None => unsupported(&mut out, &e),
            },
            St::Print { ref parts, .. }
                if parts
                    .iter()
                    .any(|p| matches!(p, Part::Val { expr, .. } if has_ternary(expr))) =>
            {
                unsupported(&mut out, "printf の引数")
            }
            // ブロックの対応を崩さないよう、条件はそのままにして知らせる
            St::If(ref c) | St::ElseIf(ref c) | St::While(ref c)
                if has_ternary(c) && !c.contains("TODO") =>
            {
                unsupported(&mut vec![], c);
                out.push(st);
            }
            other => out.push(other),
        }
    }
    out
}

// ---------------- Rust → 中間表現 ----------------

fn rust_expr(e: &str) -> String {
    let cast = crate::util::rxc(
        r"(\([^()]*\)|[A-Za-z_]\w*|\d+(?:\.\d+)?)\s+as\s+(f64|f32|i32|i64|usize|u32|u64)",
    )
    .unwrap();
    let mut s = e.trim().to_string();
    loop {
        let n = cast
            .replace_all(&s, |c: &regex::Captures| {
                let t = match &c[2] {
                    "f64" | "f32" => "double",
                    "i64" | "u64" => "long long",
                    _ => "int",
                };
                format!("(({t}){})", &c[1])
            })
            .to_string();
        if n == s {
            break;
        }
        s = n;
    }
    // 数値の型接尾辞(1i32, 2.0f64, 3_000)
    let suf =
        crate::util::rxc(r"\b(\d[\d_]*(?:\.\d+)?)(?:_?(i32|i64|u32|u64|usize|f64|f32))\b").unwrap();
    let s = suf.replace_all(&s, "$1").to_string();
    crate::util::rxc(r"(\d)_(\d)")
        .unwrap()
        .replace_all(&s, "$1$2")
        .to_string()
}

/// Rust は `& ^ |` が比較より強く、C などは弱い。比較の隣にあるビット演算を括弧で囲み、意味を保つ。
fn rust_precedence(line: &str) -> String {
    let head =
        crate::util::rxc(r"^(\s*(?:(?:else\s+)?if\b|while\b|return\b|else\b)?\s*)(.*?)(\s*)$")
            .unwrap();
    fn walk(c: &[char], i: &mut usize, head: &Regex) -> String {
        let (mut out, mut seg) = (String::new(), String::new());
        let (mut bit, mut after_cmp) = (false, false);
        let flush = |out: &mut String, seg: &mut String, bit: &mut bool, wrap: bool| {
            match head.captures(seg).filter(|_| *bit && wrap) {
                Some(m) => out.push_str(&format!("{}({}){}", &m[1], &m[2], &m[3])),
                None => out.push_str(seg),
            }
            seg.clear();
            *bit = false;
        };
        while *i < c.len() {
            let x = c[*i];
            let two: String = c[*i..(*i + 2).min(c.len())].iter().collect();
            if x == '"' {
                seg.push(x);
                *i += 1;
                while *i < c.len() {
                    seg.push(c[*i]);
                    *i += 1;
                    if c[*i - 1] == '\\' && *i < c.len() {
                        seg.push(c[*i]);
                        *i += 1;
                    } else if c[*i - 1] == '"' {
                        break;
                    }
                }
            } else if x == '(' || x == '[' {
                *i += 1;
                seg.push(x);
                seg.push_str(&walk(c, i, head));
                if *i < c.len() {
                    seg.push(c[*i]);
                    *i += 1;
                }
            } else if x == ')' || x == ']' {
                break;
            } else if two == "<<" || two == ">>" {
                seg.push_str(&two);
                *i += 2;
            } else {
                let cmp = ["==", "!=", "<=", ">="].contains(&two.as_str()) || x == '<' || x == '>';
                let wide = ["==", "!=", "<=", ">=", "&&", "||"].contains(&two.as_str());
                let compound = two.ends_with('=') && "+-*/%&|^".contains(x);
                if cmp || wide || compound || ",;{}=".contains(x) {
                    flush(&mut out, &mut seg, &mut bit, after_cmp || cmp);
                    let n = if wide || compound { 2 } else { 1 };
                    out.extend(&c[*i..*i + n]);
                    *i += n;
                    after_cmp = cmp;
                } else {
                    if "&|^".contains(x)
                        && seg
                            .trim_end()
                            .ends_with(|p: char| p.is_alphanumeric() || "_)]".contains(p))
                    {
                        bit = true;
                    }
                    seg.push(x);
                    *i += 1;
                }
            }
        }
        flush(&mut out, &mut seg, &mut bit, after_cmp);
        out
    }
    let c: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut out = walk(&c, &mut i, &head);
    // 対応しない閉じ括弧があれば、残りはそのまま
    out.extend(&c[i..]);
    out
}

/// Rust の `!` は、整数に使うとビット反転。型が整数だと分かる所は `~` に書き換える。
/// 型が分からない所はそのままにして、`unknown` に返す。
fn rust_bit_not(line: &str, vars: &HashMap<String, Ty>, unknown: &mut Vec<String>) -> String {
    let operand = crate::util::rxc(r"^\s*(?:(\d\w*)|([A-Za-z_]\w*))?\s*").unwrap();
    let c: Vec<char> = line.chars().collect();
    let mut out: Vec<char> = c.clone();
    let mut quoted = false;
    let mut i = 0;
    while i < c.len() {
        if quoted {
            if c[i] == '\\' {
                i += 1;
            } else if c[i] == '"' {
                quoted = false;
            }
        } else if c[i] == '"' {
            quoted = true;
        } else if c[i] == '!'
            && c.get(i + 1) != Some(&'=')
            && !(i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_'))
        {
            // `!!x` は内側の対象で判定する
            let mut j = i + 1;
            while c.get(j).is_some_and(|x| *x == '!' || x.is_whitespace()) {
                j += 1;
            }
            let rest: String = c[j..].iter().collect();
            let m = operand.captures(&rest).unwrap();
            let name = m.get(2).map(|n| n.as_str());
            let tail = &rest[m.get(0).map_or(0, |a| a.end())..];
            let ty = if m.get(1).is_some() {
                Some(Ty::Int)
            } else if let Some(n) = name {
                if n == "true" || n == "false" {
                    Some(Ty::Bool)
                } else if tail.starts_with('.') || tail.starts_with('[') || tail.starts_with("::") {
                    None
                } else {
                    vars.get(n).copied()
                }
            } else if tail.starts_with('(') {
                let mut depth = 0;
                let end = tail.char_indices().find(|(_, x)| {
                    depth += match x {
                        '(' => 1,
                        ')' => -1,
                        _ => 0,
                    };
                    depth == 0
                });
                end.map(|(e, _)| infer(&tail[1..e], vars))
            } else {
                None
            };
            match ty {
                Some(Ty::Int | Ty::Long) => out[i..j]
                    .iter_mut()
                    .filter(|x| **x == '!')
                    .for_each(|x| *x = '~'),
                Some(Ty::Bool) => {}
                _ => unknown.push(line.to_string()),
            }
            i = j;
            continue;
        }
        i += 1;
    }
    out.into_iter().collect()
}

fn infer(e: &str, vars: &HashMap<String, Ty>) -> Ty {
    // シフトは比較ではない
    let e = &e.trim().replace("<<", "+").replace(">>", "+");
    let e = e.as_str();
    if e == "true"
        || e == "false"
        || crate::util::rxc(r"==|!=|<|>|&&|\|\|").unwrap().is_match(e) && !e.contains("?")
    {
        return Ty::Bool;
    }
    if e.contains("(double)")
        || crate::util::rxc(r"\d\.\d|\d\.\s|\d\.$")
            .unwrap()
            .is_match(e)
    {
        return Ty::Double;
    }
    let ids: Vec<&str> = crate::util::rxc(r"[A-Za-z_]\w*")
        .unwrap()
        .find_iter(e)
        .map(|m| m.as_str())
        .collect();
    let tys: Vec<Ty> = ids.iter().filter_map(|i| vars.get(*i).copied()).collect();
    if tys.contains(&Ty::Double) {
        Ty::Double
    } else if tys.contains(&Ty::Long) || e.contains("(long long)") {
        Ty::Long
    } else if ids.len() == 1 && tys == [Ty::Bool] {
        Ty::Bool
    } else {
        Ty::Int
    }
}

pub fn parse_rust(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<St> {
    parse_rust_with(src, name, rep, HashMap::new())
}

/// Splits one-line blocks (`if c { return n; }`, `} else { x = 1; }`) into the multi-line form the line parser reads.
fn expand_one_line_blocks(src: &str) -> String {
    let re = crate::util::rxc(r"^(\}\s*else\s+if\s+.+?|if\s+.+?|while\s+.+?|for\s+.+?|\}\s*else|else)\s*\{\s*([^{}]*;)\s*\}$").unwrap();
    let both = crate::util::rxc(r"^(if\s+.+?)\s*\{\s*([^{}]*;)\s*\}\s*else\s*\{\s*([^{}]*;)\s*\}$")
        .unwrap();
    let mut o = String::with_capacity(src.len() + 64);
    for line in src.lines() {
        let t = line.trim();
        if !t.contains("//") {
            if let Some(c) = both.captures(t) {
                let indent = &line[..line.len() - line.trim_start().len()];
                o.push_str(&format!("{indent}{} {{\n", c[1].trim()));
                for st in c[2]
                    .split_inclusive(';')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                {
                    o.push_str(&format!("{indent}    {st}\n"));
                }
                o.push_str(&format!("{indent}}} else {{\n"));
                for st in c[3]
                    .split_inclusive(';')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                {
                    o.push_str(&format!("{indent}    {st}\n"));
                }
                o.push_str(&format!("{indent}}}\n"));
                continue;
            }
        }
        if t.contains("//") || t.contains('"') && t.contains("//") {
            o.push_str(line);
            o.push('\n');
            continue;
        }
        match re.captures(t) {
            Some(c) => {
                let indent = &line[..line.len() - line.trim_start().len()];
                let head = c[1].trim().trim_start_matches('}').trim();
                let had_close = c[1].trim_start().starts_with('}');
                let head = if head == "else" || head.is_empty() {
                    "else".to_string()
                } else {
                    head.to_string()
                };
                o.push_str(&format!(
                    "{indent}{}{head} {{\n",
                    if had_close { "} " } else { "" }
                ));
                for st in c[2]
                    .split_inclusive(';')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                {
                    o.push_str(&format!("{indent}    {st}\n"));
                }
                if !had_close || true {
                    o.push_str(&format!("{indent}}}\n"));
                }
            }
            None => {
                o.push_str(line);
                o.push('\n');
            }
        }
    }
    o
}

pub(crate) fn parse_rust_with(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    preset: HashMap<String, Ty>,
) -> Vec<St> {
    let expanded = expand_one_line_blocks(src);
    let src = expanded.as_str();
    let retre = crate::util::rxc(r"^return\s*(.*);$").unwrap();
    let mainre = crate::util::rxc(r"^fn\s+main\s*\(\s*\)\s*\{$").unwrap();
    let letre =
        crate::util::rxc(r"^let\s+(mut\s+)?([A-Za-z_]\w*)\s*(?::\s*(\w+))?\s*(?:=\s*(.+))?;$")
            .unwrap();
    let forre = crate::util::rxc(
        r"^for\s+(\w+)\s+in\s+(\(?)(.+?)\s*\.\.(=?)\s*(.+?)(\)?)(?:\.rev\(\))?\s*\{$",
    )
    .unwrap();
    let forrange = crate::util::rxc(r"^for\s+(\w+)\s+in\s+\(\s*(.+?)\s*\.\.(=?)\s*(.+?)\s*\)((?:\s*\.\s*(?:rev\(\)|step_by\([^()]+\)))+)\s*\{$").unwrap();
    let whilere = crate::util::rxc(r"^while\s+(.+)\s*\{$").unwrap();
    let ifre = crate::util::rxc(r"^(\}\s*else\s+)?if\s+(.+)\s*\{$").unwrap();
    let elsere = crate::util::rxc(r"^\}\s*else\s*\{$").unwrap();
    let printre = crate::util::rxc(
        r#"^(println|print)!\s*\(\s*(?:"((?:[^"\\]|\\.)*)"\s*(?:,(.*))?)?\)\s*;$"#,
    )
    .unwrap();
    let assign =
        crate::util::rxc(r"^([A-Za-z_]\w*(?:\[[^\]]+\])?)\s*(\+|-|\*|/|%)?=\s*([^=].*);$").unwrap();
    let hole = crate::util::rxc(r"\{(\w*)(?::(\d+)?(?:\.(\d+))?)?\}").unwrap();
    let mut out = vec![];
    let mut vars: HashMap<String, Ty> = preset;
    let mut in_main = false;
    let mut depth = 0usize;
    for (i, raw) in src.lines().enumerate() {
        let l = raw.split("//").next().unwrap_or("").trim();
        if l.is_empty() || l.starts_with("#[") || l.starts_with("use ") {
            continue;
        }
        if !in_main {
            if mainre.is_match(l) {
                in_main = true;
                depth = 1;
            } else {
                rep.push(format!("{name}:{}: main の外は未対応 `{l}`", i + 1));
            }
            continue;
        }
        let Some(l) = block_line(l, &mut out) else {
            depth -= 1;
            if depth == 0 {
                out.pop();
                in_main = false;
            }
            continue;
        };
        let mut unknown = vec![];
        let l = rust_bit_not(&rust_precedence(&l), &vars, &mut unknown);
        for u in unknown {
            rep.push(format!("{name}:{}: `!` の対象の型が分からないので論理否定にしました。整数ならビット反転(~)に直してください `{u}`", i + 1));
        }
        // Rust の `if c { break; }` は複数行で書かれる前提。ここは単独の break / continue
        if let Some((None, st)) = loop_jump(&l) {
            out.push(st);
            continue;
        }
        if let Some(c) = forrange.captures(&l) {
            // for i in (a..b).rev() / (a..=b).step_by(k) / (a..b).step_by(k).rev() など
            let (v, a, incl, b, tail) = (&c[1], rust_expr(&c[2]), !c[3].is_empty(), rust_expr(&c[4]), c[5].replace(' ', ""));
            let step = crate::util::rxc(r"\.step_by\(([^()]+)\)").unwrap().captures(&tail).map(|x| rust_expr(&x[1]));
            let rev = tail.ends_with(".rev()");
            let rest = crate::util::rxc(r"\.step_by\([^()]+\)|\.rev\(\)").unwrap().replace_all(&tail, "");
            if !rest.is_empty() || (rev && step.is_some()) {
                // step_by の後の rev は最後の値が端数で決まるので未対応
                todo(&mut out, rep, "for の範囲", name, i, &l);
                depth += 1;
                continue;
            }
            vars.insert(v.to_string(), Ty::Int);
            if rev {
                let from = if incl { b } else { format!("{b} - 1") };
                out.push(St::For { var: v.into(), from, to: a, incl: true, down: true, step: "1".into(), outer: false });
            } else {
                out.push(St::For { var: v.into(), from: a, to: b, incl, down: false, step: step.unwrap_or_else(|| "1".into()), outer: false });
            }
            depth += 1;
        } else if let Some(c) = forre.captures(&l) {
            if l.contains(".rev()") || l.contains("step_by") {
                todo(&mut out, rep, "rev/step_by", name, i, &l);
                depth += 1;
                continue;
            }
            vars.insert(c[1].to_string(), Ty::Int);
            out.push(St::For { var: c[1].into(), from: rust_expr(&c[3]), to: rust_expr(&c[5]), incl: !c[4].is_empty(), down: false, step: "1".into(), outer: false });
            depth += 1;
        } else if let Some(c) = ifre.captures(&l) {
            if c.get(1).is_some() {
                out.push(St::ElseIf(rust_expr(&c[2])));
            } else {
                out.push(St::If(rust_expr(&c[2])));
                depth += 1;
            }
        } else if elsere.is_match(&l) {
            out.push(St::Else);
        } else if let Some(c) = whilere.captures(&l) {
            out.push(St::While(rust_expr(&c[1])));
            depth += 1;
        } else if let Some(c) = crate::util::rxc(r"^let\s+(?:mut\s+)?([A-Za-z_]\w*)\s*(?::\s*\[\s*(\w+)\s*;\s*\d+\s*\])?\s*=\s*\[(.*)\]\s*;$").unwrap().captures(&l) {
            // 固定長配列: `[0i64; 8]`(繰り返し)と `[1, 2, 3]`(列挙)。要素の型は注釈か数値の接尾辞から決める
            let body = c[3].trim();
            let (items, len): (Vec<String>, usize) = match body.rsplit_once(';') {
                Some((v, n)) => match n.trim().parse::<usize>() {
                    Ok(n) if n > 0 && n <= 4096 => (vec![v.trim().to_string(); n], n),
                    _ => (vec![], 0),
                },
                None => {
                    let v: Vec<String> = split_args(body).iter().map(|x| x.trim().to_string()).collect();
                    let n = v.len();
                    (v, n)
                }
            };
            let first = items.first().cloned().unwrap_or_default();
            let ty = match c.get(2).map(|m| m.as_str()) {
                Some("i64" | "u64") => Ty::Long,
                Some("f64" | "f32") => Ty::Double,
                Some("bool") => Ty::Bool,
                Some(_) => Ty::Int,
                None if first.ends_with("i64") || first.ends_with("u64") => Ty::Long,
                None if first.ends_with("f64") || first.contains('.') => Ty::Double,
                None => Ty::Int,
            };
            if len == 0 || items.iter().any(|v| v.contains(['"', '[', '('])) {
                todo(&mut out, rep, "配列", name, i, &l);
                continue;
            }
            let strip = crate::util::rxc(r"(i32|i64|u32|u64|usize|f64|f32|u8|i8|i16)$").unwrap();
            let init: Vec<String> = items.iter().map(|v| strip.replace(v.trim(), "").to_string()).map(|v| rust_expr(&v)).collect();
            vars.insert(c[1].to_string(), ty);
            out.push(St::Array { name: c[1].to_string(), ty, len, init });
        } else if let Some(c) = letre.captures(&l) {
            let n = c[2].to_string();
            let init = c.get(4).map(|m| rust_expr(m.as_str()));
            if init.as_deref().map(|e| crate::util::rxc(r#"\w!|\.\w+\(|"|(?:^|[(,=!+*/%<>|^~-]|&&)\s*&[A-Za-z_(\[]|\[|::"#).unwrap().is_match(e)).unwrap_or(false) {
                todo(&mut out, rep, "式", name, i, &l);
                continue;
            }
            let ty = match c.get(3).map(|m| m.as_str()) {
                Some("i32" | "u32" | "usize" | "i16" | "u8" | "i8") => Ty::Int,
                Some("i64" | "u64") => Ty::Long,
                Some("f64" | "f32") => Ty::Double,
                Some("bool") => Ty::Bool,
                Some(_) => {
                    todo(&mut out, rep, "型", name, i, &l);
                    continue;
                }
                None => match &init {
                    Some(e) => infer(e, &vars),
                    None => {
                        todo(&mut out, rep, "型なし宣言", name, i, &l);
                        continue;
                    }
                },
            };
            if vars.contains_key(&n) {
                rep.push(format!("{name}:{}: 同名の let(シャドーイング)は未対応 `{l}`", i + 1));
                out.push(St::Todo(l.clone()));
                continue;
            }
            vars.insert(n.clone(), ty);
            out.push(St::Decl { name: n, ty, init });
        } else if let Some(c) = printre.captures(&l) {
            let nl = &c[1] == "println";
            let fmt = c.get(2).map(|m| m.as_str()).unwrap_or("");
            let args = c.get(3).map(|m| split_args(m.as_str())).unwrap_or_default();
            let (mut parts, mut last, mut k, mut bad) = (vec![], 0, 0, false);
            let fmt2 = fmt.replace("{{", "\u{1}").replace("}}", "\u{2}");
            for m in hole.captures_iter(&fmt2) {
                let w = m.get(0).unwrap();
                parts.push(Part::Lit(unescape(&fmt2[last..w.start()]).replace('\u{1}', "{").replace('\u{2}', "}")));
                last = w.end();
                let e = if !m[1].is_empty() {
                    m[1].to_string()
                } else {
                    let Some(a) = args.get(k) else {
                        bad = true;
                        break;
                    };
                    k += 1;
                    rust_expr(a)
                };
                let ty = infer(&e, &vars);
                let prec: Option<usize> = m.get(3).and_then(|x| x.as_str().parse().ok());
                let ty = if prec.is_some() && ty != Ty::Double { Ty::Double } else { ty };
                // 小数の {} は Rust と同じ最短表記を出す関数 rs_f64 を使う(prec: None かつ g: false)
                parts.push(Part::Val { expr: e, ty, width: m.get(2).and_then(|x| x.as_str().parse().ok()), prec, g: false });
            }
            parts.push(Part::Lit(unescape(&fmt2[last..]).replace('\u{1}', "{").replace('\u{2}', "}")));
            if bad || k != args.len() {
                todo(&mut out, rep, "println の書式", name, i, &l);
                continue;
            }
            push_prints(&mut out, parts, nl);
        } else if let Some(c) = retre.captures(&l) {
            out.push(St::Return(rust_expr(&c[1])));
        } else if let Some(c) = assign.captures(&l) {
            out.push(St::Assign { lhs: c[1].into(), op: c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(), rhs: rust_expr(&c[3]) });
        } else if let Some(c) = crate::util::rxc(r"^([A-Za-z_]\w*)\s*\((.*)\)\s*;$").unwrap().captures(&l).filter(|c| !crate::util::rxc(r#"\.\w+\(|"|&|\[|::|\w!"#).unwrap().is_match(&c[2]) && !["if", "while", "for", "return", "match"].contains(&&c[1])) {
            // 値を使わない関数呼び出し文(`show(a);`)。引数は式として変換する
            let args: Vec<String> = split_args(&c[2]).iter().map(|a| rust_expr(a)).collect();
            out.push(St::Call(format!("{}({})", &c[1], args.join(", "))));
        } else {
            todo(&mut out, rep, "Rust", name, i, &l);
        }
    }
    out
}

// ---------------- 中間表現 → C ----------------

fn c_ty(t: Ty) -> &'static str {
    match t {
        Ty::Int => "int",
        Ty::Long => "long long",
        Ty::Double => "double",
        Ty::Bool => "bool",
        Ty::Str => "const char *",
    }
}

fn c_str(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

pub fn emit_c(sts: &[St], tag: &str, rep: &mut Vec<String>) -> String {
    let sts = &guard_bounds(sts, tag, rep);
    let mut o = format!(
        "/* {} */\n#include <stdio.h>\n#include <stdbool.h>\n\nint main(void) {{\n",
        crate::i18n::cm("hdr", &[("tool", tag)])
    );
    let mut d = 1usize;
    for s in sts {
        let ind = "    ".repeat(d);
        match s {
            St::Decl { name, ty, init } => o.push_str(&format!(
                "{ind}{} {name} = {};\n",
                c_ty(*ty),
                init.clone().unwrap_or_else(|| "0".into())
            )),
            St::Assign { lhs, op, rhs } => o.push_str(&format!("{ind}{lhs} {op}= {rhs};\n")),
            // guard_bounds で TODO に置き換わる(念のための出力)
            St::Read { .. } => o.push_str("/* TODO: scanf */\n"),
            St::Array { name, .. } | St::Grid { name, .. } => {
                o.push_str(&format!("{ind}/* TODO: array {name} */\n"))
            }
            St::For {
                var,
                from,
                to,
                incl,
                down,
                step,
                ..
            } => {
                let cmp = match (down, incl) {
                    (false, false) => "<",
                    (false, true) => "<=",
                    (true, false) => ">",
                    (true, true) => ">=",
                };
                let inc = match (down, step.as_str()) {
                    (false, "1") => format!("{var}++"),
                    (true, "1") => format!("{var}--"),
                    (false, s) => format!("{var} += {s}"),
                    (true, s) => format!("{var} -= {s}"),
                };
                o.push_str(&format!(
                    "{ind}for (int {var} = {from}; {var} {cmp} {to}; {inc}) {{\n"
                ));
                d += 1;
            }
            St::WhileRead { .. } => {}
            St::While(c) => {
                o.push_str(&format!("{ind}while ({c}) {{\n"));
                d += 1;
            }
            St::If(c) => {
                o.push_str(&format!("{ind}if ({c}) {{\n"));
                d += 1;
            }
            St::ElseIf(c) => o.push_str(&format!("{}}} else if ({c}) {{\n", "    ".repeat(d - 1))),
            St::Else => o.push_str(&format!("{}}} else {{\n", "    ".repeat(d - 1))),
            St::End => {
                d = d.saturating_sub(1).max(1);
                o.push_str(&format!("{}}}\n", "    ".repeat(d)));
            }
            St::Print { parts, nl } => {
                let (mut f, mut a) = (String::new(), vec![]);
                for p in parts {
                    match p {
                        Part::Lit(t) => f.push_str(&c_str(t)),
                        Part::Val {
                            expr,
                            ty,
                            width,
                            prec,
                            g,
                        } => {
                            let w = width.map(|x| x.to_string()).unwrap_or_default();
                            match ty {
                                Ty::Int => f.push_str(&format!("%{w}d")),
                                Ty::Long => f.push_str(&format!("%{w}lld")),
                                Ty::Bool => {
                                    f.push_str(&format!("%{w}s"));
                                    a.push(format!("({expr}) ? \"true\" : \"false\""));
                                    continue;
                                }
                                Ty::Str => f.push_str(&format!("%{w}s")),
                                Ty::Double if *g => f.push_str(&format!("%{w}g")),
                                Ty::Double if prec.is_none() => {
                                    f.push_str(&format!("%{w}s"));
                                    a.push(format!("rs_f64({expr})"));
                                    continue;
                                }
                                Ty::Double => f.push_str(&format!("%{w}.{}f", prec.unwrap_or(6))),
                            }
                            a.push(expr.clone());
                        }
                    }
                }
                if *nl {
                    f.push_str("\\n");
                }
                o.push_str(&format!(
                    "{ind}printf(\"{f}\"{});\n",
                    a.iter().map(|x| format!(", {x}")).collect::<String>()
                ));
            }
            St::Return(e) => o.push_str(&format!("{ind}return {e};\n")),
            St::Call(c) => o.push_str(&format!("{ind}{c};\n")),
            St::Break => o.push_str(&format!("{ind}break;\n")),
            St::Continue => o.push_str(&format!("{ind}continue;\n")),
            St::Todo(l) => o.push_str(&format!(
                "{ind}/* TODO({tag}): {} */\n",
                l.replace("*/", "* /")
            )),
        }
    }
    o.push_str("    return 0;\n}\n");
    if o.contains("rs_f64(") {
        // Rust の {} と同じ最短表記(読み戻して同じ値になる最小の桁数、指数表記なし)
        o = o.replacen("int main(void) {", RS_F64_C, 1);
    }
    o
}

const RS_F64_C: &str = "#include <stdlib.h>\n/* Rust の f64 の {} と同じ最短表記 */\nstatic const char *rs_f64(double x) {\n    static char buf[8][400];\n    static int k = 0;\n    char *b = buf[k++ % 8];\n    for (int p = 0; p <= 340; p++) {\n        snprintf(b, 400, \"%.*f\", p, x);\n        if (strtod(b, NULL) == x) break;\n    }\n    return b;\n}\n\nint main(void) {";

const RS_F64_F: &str = "contains\n  ! Rust の f64 の {} と同じ最短表記(読み戻して同じ値になる最小の桁数、指数表記なし)\n  function rs_f64(x) result(r)\n    real(8), intent(in) :: x\n    character(len=:), allocatable :: r\n    character(len=400) :: b\n    character(len=16) :: f\n    integer :: p\n    real(8) :: y\n    do p = 0, 340\n      write(f, '(a,i0,a)') '(f0.', p, ')'\n      write(b, f) x\n      read(b, *) y\n      if (y == x) exit\n    end do\n    r = trim(adjustl(b))\n    if (r(len(r):len(r)) == '.') r = r(1:len(r)-1)\n    if (r(1:1) == '.') r = '0' // r\n    if (len(r) >= 2) then\n      if (r(1:2) == '-.') r = '-0' // r(2:)\n    end if\n  end function rs_f64\n";

// ---------------- 中間表現 → Fortran ----------------

/// ビット演算を含む式を、Fortran の関数(`iand` など)を使う形にする。含まない式、読めない式は `None`。
/// ほかの演算子は C の書き方のまま返し、呼び出し元で直す。
fn f_bits(e: &str) -> Option<String> {
    f_tree(&crate::emit_py::parse(e)?, false)
}

/// `force` でなければ、ビット演算を含むときだけ組み立てる。
fn f_tree(tree: &crate::emit_py::Ex, force: bool) -> Option<String> {
    use crate::emit_py::Ex;
    fn has(e: &Ex) -> bool {
        match e {
            Ex::Bin(op, l, r) => matches!(*op, "&" | "|" | "^" | "<<" | ">>") || has(l) || has(r),
            Ex::Un(op, x) => *op == "~" || has(x),
            // 符号や別の型変換が続く型変換は、文字の置き換えでは直せない
            Ex::Cast(_, x) => matches!(**x, Ex::Un(..) | Ex::Cast(..)) || has(x),
            Ex::Call(_, a) => a.iter().any(has),
            Ex::Index(_, i) => i.len() == 1,
            _ => false,
        }
    }
    fn level(op: &str) -> u8 {
        match op {
            "||" => 1,
            "&&" => 2,
            "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
            "+" | "-" => 4,
            _ => 5,
        }
    }
    fn int(e: &Ex) -> Option<String> {
        let comparison = matches!(e, Ex::Bin(op, ..) if matches!(level(op), 1..=3))
            || matches!(e, Ex::Un("!", _));
        // C の比較は 0 か 1 の整数。Fortran の論理値はそのままでは混ぜられない
        let v = render(e)?;
        Some(if comparison {
            format!("merge(1, 0, {v})")
        } else {
            v
        })
    }
    fn render(e: &Ex) -> Option<String> {
        Some(match e {
            Ex::Atom(a, _) => match a.strip_prefix("0x").or_else(|| a.strip_prefix("0X")) {
                Some(h) => u32::from_str_radix(h.trim_end_matches(['l', 'L', 'u', 'U']), 16)
                    .ok()
                    .and_then(|v| i32::try_from(v).ok())?
                    .to_string(),
                None => a.replace("True", "true").replace("False", "false"),
            },
            Ex::Name(n) => n.clone(),
            Ex::Call(f, a) => format!(
                "{f}({})",
                a.iter().map(render).collect::<Option<Vec<_>>>()?.join(", ")
            ),
            Ex::Index(n, i) if i.len() == 1 => format!("{n}({})", render(&i[0])?),
            Ex::Index(..) => return None,
            Ex::Cast(t, x) => match t {
                Ty::Double => format!("real({}, 8)", render(x)?),
                Ty::Long => format!("int({}, 8)", render(x)?),
                _ => format!("int({})", render(x)?),
            },
            Ex::Un("~", x) => format!("not({})", int(x)?),
            Ex::Un("!", x) if is_bits(x) => format!("!({} != 0)", render(x)?),
            Ex::Un(op, x) => match &**x {
                Ex::Bin(..) => format!("{op}({})", render(x)?),
                _ => format!("{op}{}", render(x)?),
            },
            Ex::Bin(op @ ("&&" | "||"), l, r) => {
                let truth = |c: &Ex| -> Option<String> {
                    let v = render(c)?;
                    Some(if is_bits(c) {
                        format!("{v} != 0")
                    } else if matches!(c, Ex::Bin(o, ..) if level(o) < level(op)) {
                        format!("({v})")
                    } else {
                        v
                    })
                };
                format!("{} {op} {}", truth(l)?, truth(r)?)
            }
            Ex::Bin(op, l, r) => match *op {
                "&" => format!("iand({}, {})", int(l)?, int(r)?),
                "|" => format!("ior({}, {})", int(l)?, int(r)?),
                "^" => format!("ieor({}, {})", int(l)?, int(r)?),
                "<<" => format!("ishft({}, {})", int(l)?, int(r)?),
                // C の符号つき整数の右シフトは算術シフト
                ">>" => format!("shifta({}, {})", int(l)?, int(r)?),
                "%" => format!("mod({}, {})", render(l)?, render(r)?),
                _ => {
                    let side = |c: &Ex, right: bool| -> Option<String> {
                        let v = render(c)?;
                        Some(match c {
                            Ex::Bin(o, ..)
                                if !matches!(*o, "&" | "|" | "^" | "<<" | ">>" | "%")
                                    && (level(o) < level(op)
                                        || (right && level(o) == level(op))) =>
                            {
                                format!("({v})")
                            }
                            _ => v,
                        })
                    };
                    format!("{} {op} {}", side(l, false)?, side(r, true)?)
                }
            },
        })
    }
    if !force && !has(tree) {
        return None;
    }
    render(tree)
}

/// C の式を、真偽値と整数を区別する形にする。`want` は真偽値が要る場所か。
/// 変えた所があれば `changed` を立てる。
fn c_typed(
    e: crate::emit_py::Ex,
    want: bool,
    bools: &[String],
    changed: &mut bool,
) -> crate::emit_py::Ex {
    use crate::emit_py::Ex;
    let zero = || Box::new(Ex::Atom("0".into(), Ty::Int));
    let walk = |x: Box<Ex>, w: bool, changed: &mut bool| Box::new(c_typed(*x, w, bools, changed));
    let (node, boolean) = match e {
        Ex::Bin(op @ ("&&" | "||"), l, r) => {
            let l = walk(l, true, changed);
            (Ex::Bin(op, l, walk(r, true, changed)), true)
        }
        Ex::Bin(op @ ("==" | "!=" | "<" | ">" | "<=" | ">="), l, r) => {
            let l = walk(l, false, changed);
            (Ex::Bin(op, l, walk(r, false, changed)), true)
        }
        Ex::Bin(op, l, r) => {
            let l = walk(l, false, changed);
            (Ex::Bin(op, l, walk(r, false, changed)), false)
        }
        Ex::Un("!", x) => {
            let boolean_x = match &*x {
                Ex::Bin(op, ..) => {
                    matches!(*op, "&&" | "||" | "==" | "!=" | "<" | ">" | "<=" | ">=")
                }
                Ex::Un(op, _) => *op == "!",
                Ex::Name(n) => bools.contains(n),
                _ => false,
            };
            if boolean_x {
                (Ex::Un("!", walk(x, true, changed)), true)
            } else {
                // `!x` は「x が 0」
                *changed = true;
                (Ex::Bin("==", walk(x, false, changed), zero()), true)
            }
        }
        Ex::Un(op, x) => (Ex::Un(op, walk(x, false, changed)), false),
        Ex::Cast(t, x) => (Ex::Cast(t, walk(x, false, changed)), false),
        Ex::Call(f, a) => (
            Ex::Call(
                f,
                a.into_iter()
                    .map(|x| c_typed(x, false, bools, changed))
                    .collect(),
            ),
            false,
        ),
        Ex::Index(n, i) => (
            Ex::Index(
                n,
                i.into_iter()
                    .map(|x| c_typed(x, false, bools, changed))
                    .collect(),
            ),
            false,
        ),
        Ex::Name(n) => {
            let b = bools.contains(&n);
            (Ex::Name(n), b)
        }
        Ex::Atom(a, t) => (Ex::Atom(a, t), t == Ty::Bool),
    };
    match (want, boolean) {
        (true, false) => {
            *changed = true;
            Ex::Bin("!=", Box::new(node), zero())
        }
        (false, true) => {
            *changed = true;
            Ex::Call(
                "merge".into(),
                vec![
                    Ex::Atom("1".into(), Ty::Int),
                    Ex::Atom("0".into(), Ty::Int),
                    node,
                ],
            )
        }
        _ => node,
    }
}

/// C から Fortran にする式。直す所が無ければ元の書き方のまま。
fn c_value(expr: &str, want: bool, bools: &[String]) -> String {
    let Some(tree) = crate::emit_py::parse(expr) else {
        return expr.to_string();
    };
    let mut changed = false;
    let tree = c_typed(tree, want, bools, &mut changed);
    changed
        .then(|| f_tree(&tree, true))
        .flatten()
        .unwrap_or_else(|| expr.to_string())
}

/// 結果が整数のビット演算か。
fn is_bits(e: &crate::emit_py::Ex) -> bool {
    use crate::emit_py::Ex;
    matches!(
        e,
        Ex::Bin("&" | "|" | "^" | "<<" | ">>", ..) | Ex::Un("~", _)
    )
}

/// 条件の式。C はビット演算の結果が 0 でなければ真なので、Fortran では比較にする。
fn f_cond(c: &str) -> String {
    if crate::emit_py::parse(c).is_some_and(|e| is_bits(&e)) {
        f_expr(&format!("({c}) != 0"))
    } else {
        f_expr(c)
    }
}

/// C の `~x` を Fortran の `not(x)` へ。
fn f_bit_not(e: &str) -> String {
    let mut s = e.to_string();
    let head = crate::util::rxc(r"^\s*(\w*)\s*").unwrap();
    while let Some(i) = s.rfind('~') {
        let rest = s[i + 1..].to_string();
        let mut end = head.find(&rest).map_or(0, |m| m.end());
        if rest[end..].starts_with('(') {
            let mut depth = 0;
            let close = rest[end..].char_indices().find(|(_, x)| {
                depth += match x {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                depth == 0
            });
            end += close.map_or(rest.len() - end, |(c, _)| c + 1);
        }
        let x = rest[..end].trim();
        let x = x
            .strip_prefix('(')
            .and_then(|v| v.strip_suffix(')'))
            .unwrap_or(x);
        s = format!("{}not({x}){}", &s[..i], &rest[end..]);
    }
    s
}

/// C の書き方の式を Fortran へ(演算子・小数リテラルを倍精度に・型変換)。
/// C の型変換を Fortran の `real(x, 8)`・`int(x, 8)`・`int(x)` にする。対象は括弧の組か、名前(呼び出し・添字を含む)。
fn f_casts(s: &str) -> String {
    let cast = crate::util::rxc(r"\(\s*(double|long long|long|int)\s*\)\s*").unwrap();
    let mut s = s.to_string();
    // 内側(右側)から順に置き換える
    let mut limit = s.len();
    while let Some(c) = cast
        .captures_iter(&s[..])
        .filter(|c| c.get(0).unwrap().start() < limit)
        .last()
    {
        let m = c.get(0).unwrap();
        let (from, start, ty) = (m.start(), m.end(), c[1].to_string());
        limit = from;
        let word = s[start..]
            .find(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '.'))
            .map_or(s.len(), |i| start + i);
        let mut end = word;
        while let Some(open) = s[end..].chars().next().filter(|c| *c == '(' || *c == '[') {
            let close = if open == '(' { ')' } else { ']' };
            let mut depth = 0;
            let Some(i) = s[end..].char_indices().find_map(|(i, ch)| {
                depth += if ch == open {
                    1
                } else if ch == close {
                    -1
                } else {
                    0
                };
                (depth == 0).then_some(i)
            }) else {
                break;
            };
            end += i + 1;
            if word == start {
                break;
            }
        }
        if end == start {
            continue;
        }
        let x = &s[start..end];
        let new = match ty.as_str() {
            "double" => format!("real({x}, 8)"),
            "int" => format!("int({x})"),
            _ => format!("int({x}, 8)"),
        };
        s.replace_range(from..end, &new);
    }
    s
}

pub fn f_expr(e: &str) -> String {
    // 文字列定数の中身は式の書き換えの対象にしないので、先に取り出しておく
    let literal = crate::util::rxc(r#""(?:[^"\\]|\\.)*""#).unwrap();
    let mut literals = vec![];
    let e = literal.replace_all(e, |c: &regex::Captures| {
        literals.push(f_literal(&c[0]));
        format!("pLsTr{}q", literals.len() - 1)
    });
    let e = e.as_ref();
    let mut s = f_bits(e).unwrap_or_else(|| e.to_string());
    s = f_casts(&s);
    s = crate::util::rxc(r"(\([^()]*\)|\w+)\s*%\s*(\([^()]*\)|\w+)")
        .unwrap()
        .replace_all(&s, "mod($1, $2)")
        .to_string();
    s = s
        .replace("&&", " .and. ")
        .replace("||", " .or. ")
        .replace("!=", "/=");
    s = crate::util::rxc(r"!\s*")
        .unwrap()
        .replace_all(&s, ".not. ")
        .to_string();
    s = f_bit_not(&s);
    s = crate::util::rxc(r"\btrue\b")
        .unwrap()
        .replace_all(&s, ".true.")
        .to_string();
    s = crate::util::rxc(r"\bfalse\b")
        .unwrap()
        .replace_all(&s, ".false.")
        .to_string();
    // 1.5 → 1.5d0(倍精度)。指数付き 1e3 → 1d3
    s = crate::util::rxc(r"\b(\d+\.\d*)([eE]([-+]?\d+))?")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            format!("{}d{}", &c[1], c.get(3).map(|m| m.as_str()).unwrap_or("0"))
        })
        .to_string();
    // C の `1000L` `5LL` は 8 バイトの整数
    s = crate::util::rxc(r"\b(\d+)[lL]{1,2}\b")
        .unwrap()
        .replace_all(&s, "${1}_8")
        .to_string();
    // int に収まらない整数リテラルは 8 バイト(_8)に
    s = crate::util::rxc(r"\b\d{10,}\b")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if c[0]
                .parse::<i64>()
                .map(|v| v > i32::MAX as i64)
                .unwrap_or(true)
            {
                format!("{}_8", &c[0])
            } else {
                c[0].to_string()
            }
        })
        .to_string();
    let mut s = crate::util::rxc(r"\s+")
        .unwrap()
        .replace_all(s.trim(), " ")
        .to_string();
    for (i, l) in literals.iter().enumerate() {
        s = s.replace(&format!("pLsTr{i}q"), l);
    }
    s
}

/// `c2f` 用: 文字列変数・文字列定数の `strlen` と、`strcmp` の一致・不一致を補助関数の呼び出しにする。
/// Fortran の `==` は末尾の空白を無視し、`len` は変数名と紛れるので、どちらも専用の関数にする。大小の比較は変えない。
fn f_lower_string_calls(src: &str) -> String {
    let mut operand = r#""(?:[^"\\]|\\.)*""#.to_string();
    for v in string_vars(src) {
        operand.push_str(&format!(r"|\b{v}\b"));
    }
    operand.push_str(&string_call_operands(src));
    let length = crate::util::rxc(&format!(r"\bstrlen\s*\(\s*({operand})\s*\)")).unwrap();
    let call = format!(r"\bstrcmp\s*\(\s*({operand})\s*,\s*({operand})\s*\)");
    let compared = crate::util::rxc(&format!(r"{call}\s*([=!])=\s*0\b")).unwrap();
    let negated = crate::util::rxc(&format!(r"!\s*{call}")).unwrap();
    let src = length.replace_all(src, "rs_len($1)");
    let src = compared.replace_all(&src, |c: &regex::Captures| {
        format!(
            "rs_streq({}, {}) == {}",
            &c[1],
            &c[2],
            if &c[3] == "=" { 1 } else { 0 }
        )
    });
    negated
        .replace_all(&src, "rs_streq($1, $2) == 1")
        .into_owned()
}

const PL_CAT_F: &str = r"  ! C の strcat と同じ連結
  function pl_cat(a, b) result(r)
    character(len=*), intent(in) :: a, b
    character(len=:), allocatable :: r
    r = a // b
  end function pl_cat
";

/// C の `%x`(kind 1)・`%X`(2)・`%o`(3)。フラグは 1: `-`、2: `0`。
fn rs_hex_f(name: &str, ty: &str) -> String {
    format!(
        "  ! C の printf の %x・%X・%o と同じ文字列
  function {name}(v, w, flags, kind) result(r)
    {ty}, intent(in) :: v
    integer, intent(in) :: w, flags, kind
    character(len=:), allocatable :: r
    character(len=32) :: b
    integer :: i, c
    intrinsic :: len, trim, repeat, iand, iachar, achar
    if (kind == 3) then
      write(b, '(o0)') v
    else
      write(b, '(z0)') v
    end if
    r = trim(b)
    if (kind == 1) then
      do i = 1, len(r)
        c = iachar(r(i:i))
        if (c >= 65 .and. c <= 70) r(i:i) = achar(c + 32)
      end do
    end if
    if (len(r) < w) then
      if (iand(flags, 1) /= 0) then
        r = r // repeat(' ', w - len(r))
      else if (iand(flags, 2) /= 0) then
        r = repeat('0', w - len(r)) // r
      else
        r = repeat(' ', w - len(r)) // r
      end if
    end if
  end function {name}
"
    )
}

/// C の `%.Nf`。フラグは 1: `-`、2: `0`、4: `+`、8: 空白。
const RS_FMTF_F: &str = r"  ! C の printf の %f・%.2f・%-8.3f などと同じ文字列
  function rs_fmtf(v, w, p, flags) result(r)
    real(8), intent(in) :: v
    integer, intent(in) :: w, p, flags
    character(len=:), allocatable :: r
    character(len=400) :: b
    character(len=16) :: f
    character(len=1) :: s
    integer :: n
    intrinsic :: len, trim, adjustl, repeat, iand, abs, sign, len_trim
    write(f, '(a,i0,a)') '(f0.', p, ')'
    write(b, f) abs(v)
    r = trim(adjustl(b))
    if (r(1:1) == '.') r = '0' // r
    if (p == 0 .and. r(len(r):len(r)) == '.') r = r(1:len(r) - 1)
    s = ''
    if (sign(1d0, v) < 0) then
      s = '-'
    else if (iand(flags, 4) /= 0) then
      s = '+'
    else if (iand(flags, 8) /= 0) then
      r = ' ' // r
    end if
    n = len(r) + len_trim(s)
    if (iand(flags, 3) == 2 .and. w > n) r = repeat('0', w - n) // r
    if (s /= '') r = s // r
    if (len(r) < w) then
      if (iand(flags, 1) /= 0) then
        r = r // repeat(' ', w - len(r))
      else
        r = repeat(' ', w - len(r)) // r
      end if
    end if
  end function rs_fmtf
";

/// C の `%u`: 32 ビットの値を符号なしにする。
const RS_U32_F: &str = r"  ! C の %u と同じ符号なしの値
  function rs_u32(v) result(r)
    integer, intent(in) :: v
    integer(8) :: r
    intrinsic :: iand, int
    r = iand(int(v, 8), 4294967295_8)
  end function rs_u32
";

/// C の `%lu`。64 ビットの符号なしは `integer(8)` に入らないので、最後の 1 桁を分けて書く。
const RS_FMTUL_F: &str = r"  ! C の printf の %lu と同じ文字列
  function rs_fmtul(v, w, flags) result(r)
    integer(8), intent(in) :: v
    integer, intent(in) :: w, flags
    character(len=:), allocatable :: r
    character(len=32) :: b
    integer(8) :: q
    intrinsic :: len, trim, repeat, iand, ishft
    if (v >= 0) then
      write(b, '(i0)') v
    else
      q = ishft(v, -1) / 5_8
      write(b, '(i0,i0)') q, v - q * 10_8
    end if
    r = trim(b)
    if (len(r) < w) then
      if (iand(flags, 1) /= 0) then
        r = r // repeat(' ', w - len(r))
      else if (iand(flags, 2) /= 0) then
        r = repeat('0', w - len(r)) // r
      else
        r = repeat(' ', w - len(r)) // r
      end if
    end if
  end function rs_fmtul
";

const PL_CHR_F: &str = r"  ! C の %c と同じ 1 バイトの文字
  function pl_chr(c) result(r)
    integer, intent(in) :: c
    character(len=1) :: r
    intrinsic :: char, iand
    r = char(iand(c, 255))
  end function pl_chr
";

const PL_ITOA_F: &str = r"  ! C の sprintf の %d と同じ文字列
  function pl_itoa(v) result(r)
    integer, intent(in) :: v
    character(len=:), allocatable :: r
    character(len=32) :: b
    write(b, '(i0)') v
    r = trim(b)
  end function pl_itoa
";

const PL_TRUNC_F: &str = r"  ! C の snprintf と同じく、大きさ n から終端の 1 バイトを引いた長さに切り詰める
  function pl_trunc(s, n) result(r)
    character(len=*), intent(in) :: s
    integer, intent(in) :: n
    character(len=:), allocatable :: r
    intrinsic :: len, min
    r = s(1:min(len(s), n - 1))
  end function pl_trunc
";

const PL_PAD_F: &str = r"  ! C の %5s(右寄せ)と %-5s(負の幅、左寄せ)
  function pl_pad(s, w) result(r)
    character(len=*), intent(in) :: s
    integer, intent(in) :: w
    character(len=:), allocatable :: r
    intrinsic :: len, abs, repeat
    r = s
    if (len(s) < abs(w)) then
      if (w < 0) then
        r = s // repeat(' ', -w - len(s))
      else
        r = repeat(' ', w - len(s)) // s
      end if
    end if
  end function pl_pad
";

const RS_LEN_F: &str = r"  ! C の strlen と同じくバイト数
  function rs_len(s) result(r)
    character(len=*), intent(in) :: s
    integer :: r
    intrinsic :: len
    r = len(s)
  end function rs_len
";

const RS_STREQ_F: &str = r"  ! C の strcmp(a, b) == 0 なら 1。Fortran の == と違い、末尾の空白も区別する
  function rs_streq(a, b) result(r)
    character(len=*), intent(in) :: a, b
    integer :: r
    intrinsic :: len
    r = 0
    if (len(a) == len(b)) then
      if (a == b) r = 1
    end if
  end function rs_streq
";

/// C の文字列定数(引用符つき)を Fortran の文字列にする。`\n`・`\t` は連結にする。
fn f_literal(c: &str) -> String {
    let mut parts: Vec<String> = vec![];
    let mut text = String::new();
    let mut chars = c[1..c.len() - 1].chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            text.push(ch);
            continue;
        }
        match chars.next() {
            Some(e @ ('n' | 't')) => {
                if !text.is_empty() {
                    parts.push(format!("\"{}\"", std::mem::take(&mut text)));
                }
                parts.push(if e == 'n' {
                    "achar(10)".into()
                } else {
                    "achar(9)".into()
                });
            }
            Some('"') => text.push_str("\"\""),
            Some(e @ ('\\' | '\'')) => text.push(e),
            Some(e) => {
                text.push('\\');
                text.push(e);
            }
            None => text.push('\\'),
        }
    }
    if !text.is_empty() || parts.is_empty() {
        parts.push(format!("\"{text}\""));
    }
    parts.join(" // ")
}

/// 関数の戻り値の型。文字列は長さが呼び出しごとに変わるので可変長にする。
fn f_result_ty(t: Ty) -> &'static str {
    if t == Ty::Str {
        "character(len=:), allocatable"
    } else {
        f_ty(t)
    }
}

fn f_ty(t: Ty) -> &'static str {
    match t {
        Ty::Int => "integer",
        Ty::Long => "integer(8)",
        Ty::Double => "real(8)",
        Ty::Bool => "logical",
        Ty::Str => "character(len=256)",
    }
}

pub fn emit_f(sts: &[St], tag: &str, prog: &str, rep: &mut Vec<String>) -> String {
    let sts = &guard_bounds(sts, tag, rep);
    let mut o = format!(
        "! {}\nprogram {prog}\n  implicit none\n",
        crate::i18n::cm_f("hdr", &[("tool", tag)], "")
    );
    // 宣言は先頭へまとめる(Fortran の決まり)。for の変数も integer として宣言
    let mut seen: Vec<String> = vec![];
    for s in sts {
        let (n, t) = match s {
            St::Decl { name, ty, .. } => (name.clone(), *ty),
            St::For { var, .. } => (var.clone(), Ty::Int),
            // 添字は C と同じ 0 始まり
            St::Array { name, ty, len, .. } => (format!("{name}(0:{})", len - 1), *ty),
            _ => continue,
        };
        if !seen.iter().any(|x| x.eq_ignore_ascii_case(&n)) {
            // C の文字列変数は長さが変わるので、末尾の空白が足されない可変長にする
            let ty = if tag == "c2f" && t == Ty::Str {
                "character(len=:), allocatable"
            } else {
                f_ty(t)
            };
            o.push_str(&format!("  {ty} :: {n}\n"));
            seen.push(n);
        }
    }
    let bools: Vec<String> = sts
        .iter()
        .filter_map(|s| match s {
            St::Decl {
                name, ty: Ty::Bool, ..
            } => Some(name.clone()),
            _ => None,
        })
        .collect();
    // C は真偽値も整数。Fortran は区別するので、C からの変換だけ書き分ける
    let value = |e: &str, want: bool| {
        if tag == "c2f" {
            f_expr(&c_value(e, want, &bools))
        } else {
            f_expr(e)
        }
    };
    let cond = |c: &str| {
        if tag == "c2f" {
            f_expr(&c_value(c, true, &bools))
        } else {
            f_cond(c)
        }
    };
    let mut d = 1usize;
    for s in sts {
        let ind = "  ".repeat(d);
        match s {
            St::Decl { name, ty, init } => {
                let v = init.clone().unwrap_or_else(|| {
                    if *ty == Ty::Bool {
                        "false".into()
                    } else {
                        "0".into()
                    }
                });
                o.push_str(&format!("{ind}{name} = {}\n", value(&v, *ty == Ty::Bool)));
            }
            St::Assign { lhs, op, rhs } => {
                let r = value(rhs, op.is_empty() && bools.contains(lhs));
                let v = match op.as_str() {
                    "" => r,
                    "&" | "|" | "^" | "<<" | ">>" => f_expr(&format!("{lhs} {op} ({rhs})")),
                    "%" => format!("mod({}, {r})", f_expr(lhs)),
                    o => format!("{} {o} ({r})", f_expr(lhs)),
                };
                o.push_str(&format!("{ind}{} = {v}\n", f_expr(lhs)));
            }
            St::Read { .. } => o.push_str("/* TODO: scanf */\n"),
            St::Array { name, init, .. } => {
                // 初期値の足りない要素は 0
                o.push_str(&format!("{ind}{name} = 0\n"));
                for (k, v) in init.iter().enumerate() {
                    o.push_str(&format!("{ind}{name}({k}) = {}\n", value(v, false)));
                }
            }
            St::Grid { name, .. } => o.push_str(&format!("{ind}! TODO: array {name}\n")),
            St::For {
                var,
                from,
                to,
                incl,
                down,
                step,
                ..
            } => {
                let (f, t, st) = (f_expr(from), f_expr(to), f_expr(step));
                let t = match (incl, down) {
                    (true, _) => t,
                    (false, false) => format!("{t} - 1"),
                    (false, true) => format!("{t} + 1"),
                };
                let st = match (down, st.as_str()) {
                    (false, "1") => String::new(),
                    (false, s) => format!(", {s}"),
                    (true, s) => format!(", -{s}"),
                };
                o.push_str(&format!("{ind}do {var} = {f}, {t}{st}\n"));
                d += 1;
            }
            St::WhileRead { .. } => {}
            St::While(c) => {
                o.push_str(&format!("{ind}do while ({})\n", cond(c)));
                d += 1;
            }
            St::If(c) => {
                o.push_str(&format!("{ind}if ({}) then\n", cond(c)));
                d += 1;
            }
            St::ElseIf(c) => o.push_str(&format!(
                "{}else if ({}) then\n",
                "  ".repeat(d - 1),
                cond(c)
            )),
            St::Else => o.push_str(&format!("{}else\n", "  ".repeat(d - 1))),
            St::End => {
                d = d.saturating_sub(1).max(1);
                // 直前に開いたのが do か if かを数えて閉じ方を決める
                o.push_str(&format!("{}{}\n", "  ".repeat(d), "END_PLACEHOLDER"));
            }
            St::Print { parts, nl } => {
                let (mut f, mut a) = (vec![], vec![]);
                for p in parts {
                    match p {
                        Part::Lit(t) => {
                            f.push("a".to_string());
                            a.push(format!("'{}'", t.replace('\'', "''")));
                        }
                        Part::Val {
                            expr,
                            ty,
                            width,
                            prec,
                            g,
                        } => {
                            let w = width.unwrap_or(0);
                            match ty {
                                Ty::Int | Ty::Long => f.push(format!("i{w}")),
                                Ty::Bool => {
                                    f.push("a".into());
                                    a.push(format!(
                                        "trim(merge('true ', 'false', {}))",
                                        f_expr(expr)
                                    ));
                                    continue;
                                }
                                Ty::Str => f.push("a".into()),
                                Ty::Double if prec.is_none() && !*g => {
                                    f.push("a".into());
                                    if width.is_some() {
                                        rep.push(format!(
                                            "{prog}: 小数の {{:N}} の幅は無視しました"
                                        ));
                                    }
                                    a.push(format!("rs_f64({})", f_expr(expr)));
                                    continue;
                                }
                                Ty::Double if *g => {
                                    f.push("g0".into());
                                    rep.push(format!("{prog}: %g の小数は g0 にしました(桁数・表記が C と違う場合あり)"));
                                }
                                Ty::Double => f.push(format!("f{w}.{}", prec.unwrap_or(6))),
                            }
                            a.push(
                                if matches!(ty, Ty::Int | Ty::Long) || expr.starts_with("rs_fmtd(")
                                {
                                    value(expr, false)
                                } else {
                                    f_expr(expr)
                                },
                            );
                        }
                    }
                }
                let adv = if *nl { "" } else { ", advance='no'" };
                if f.is_empty() {
                    o.push_str(&format!("{ind}write(*, '(a)'{adv}) ''\n"));
                } else {
                    // gfortran は 132 桁を超える行を拒否するので、長いときは引数ごとに `&` で継続する
                    let mut line = format!("{ind}write(*, '({})'{adv}) ", f.join(","));
                    let mut first = true;
                    for (k, arg) in a.iter().enumerate() {
                        let piece = if k + 1 < a.len() {
                            format!("{arg}, ")
                        } else {
                            arg.to_string()
                        };
                        if !first && line.len() + piece.len() > 100 {
                            o.push_str(&format!("{line}&\n"));
                            line = format!("{ind}    & ");
                        }
                        line.push_str(&piece);
                        first = false;
                    }
                    o.push_str(&format!("{line}\n"));
                }
            }
            // `return;`(値なし、void 関数)は `return` だけ。値ありは `rs_ret = 式` のあとに `return`
            St::Return(e) if e.trim().is_empty() => o.push_str(&format!("{ind}return\n")),
            St::Return(e) => {
                o.push_str(&format!("{ind}rs_ret = {}\n{ind}return\n", value(e, false)))
            }
            St::Call(c) => o.push_str(&format!(
                "{ind}call {}\n",
                if tag == "c2f" {
                    value(c, false)
                } else {
                    c.clone()
                }
            )),
            St::Break => o.push_str(&format!("{ind}exit\n")),
            St::Continue => o.push_str(&format!("{ind}cycle\n")),
            St::Todo(l) => o.push_str(&format!("{ind}! TODO({tag}): {l}\n")),
        }
    }
    // END_PLACEHOLDER を、開いた構文に合わせて end do / end if に置き換える
    let mut stack: Vec<&str> = vec![];
    let mut res = String::new();
    for line in o.lines() {
        let t = line.trim_start();
        if t.starts_with("do ") {
            stack.push("end do");
        } else if t.starts_with("if (") && t.ends_with("then") {
            stack.push("end if");
        }
        if t == "END_PLACEHOLDER" {
            let e = stack.pop().unwrap_or("end");
            res.push_str(&line.replace("END_PLACEHOLDER", e));
        } else {
            res.push_str(line);
        }
        res.push('\n');
    }
    let helpers = f_helpers(&res);
    if !helpers.is_empty() {
        res.push_str("contains\n");
        res.push_str(&helpers);
    }
    res.push_str(&format!("end program {prog}\n"));
    res
}

/// 出力が使っている Fortran の補助関数(`contains` より後に書く部分)。
fn f_helpers(code: &str) -> String {
    let mut h = String::new();
    if code.contains("rs_f64(") {
        h.push_str(RS_F64_F.trim_start_matches("contains\n"));
    }
    if code.contains("rs_fmtd(") {
        h.push_str(RS_FMTD_F);
    }
    if code.contains("rs_len(") {
        h.push_str(RS_LEN_F);
    }
    if code.contains("rs_u32(") {
        h.push_str(RS_U32_F);
    }
    if code.contains("rs_fmtul(") {
        h.push_str(RS_FMTUL_F);
    }
    if code.contains("rs_fmtf(") {
        h.push_str(RS_FMTF_F);
    }
    if code.contains("rs_hex(") {
        h.push_str(&rs_hex_f("rs_hex", "integer"));
    }
    if code.contains("rs_hexl(") {
        h.push_str(&rs_hex_f("rs_hexl", "integer(8)"));
    }
    if code.contains("pl_chr(") {
        h.push_str(PL_CHR_F);
    }
    if code.contains("pl_itoa(") {
        h.push_str(PL_ITOA_F);
    }
    if code.contains("pl_trunc(") {
        h.push_str(PL_TRUNC_F);
    }
    if code.contains("pl_pad(") {
        h.push_str(PL_PAD_F);
    }
    if code.contains("pl_cat(") {
        h.push_str(PL_CAT_F);
    }
    if code.contains("rs_streq(") {
        h.push_str(RS_STREQ_F);
    }
    h
}

/// C の `%d` のフラグ(1: `-`、2: `0`、4: `+`、8: 空白)と幅を再現する。
const RS_FMTD_F: &str = r"  ! C の printf の %-4d・%04d・%+d・% d と同じ文字列
  function rs_fmtd(v, w, flags) result(r)
    integer(8), intent(in) :: v
    integer, intent(in) :: w, flags
    character(len=:), allocatable :: r
    character(len=32) :: b
    character(len=1) :: s
    integer :: n
    write(b, '(i0)') abs(v)
    r = trim(b)
    s = ''
    if (v < 0) then
      s = '-'
    else if (iand(flags, 4) /= 0) then
      s = '+'
    end if
    n = len(r) + len_trim(s)
    if (s == '' .and. v >= 0 .and. iand(flags, 8) /= 0) n = n + 1
    if (iand(flags, 3) == 2 .and. w > n) r = repeat('0', w - n) // r
    if (s /= '') then
      r = s // r
    else if (iand(flags, 8) /= 0) then
      r = ' ' // r
    end if
    if (len(r) < w) then
      if (iand(flags, 1) /= 0) then
        r = r // repeat(' ', w - len(r))
      else
        r = repeat(' ', w - len(r)) // r
      end if
    end if
  end function rs_fmtd
";

pub(crate) fn base(name: &str) -> String {
    let b = name.rsplit('/').next().unwrap_or(name);
    b.rsplit_once('.').map(|x| x.0).unwrap_or(b).to_string()
}

fn prog_name(name: &str) -> String {
    let b: String = base(name)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if b.chars()
        .next()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
    {
        b
    } else {
        format!("p_{b}")
    }
}

/// C の `for` は上限と増分を毎回評価し、Rust の範囲は最初に 1 回だけ評価する。
/// 本体で上限や増分の変数を変えるループを、評価の仕方が違う言語へ写すと結果が変わるため、
/// その場合はループの前に TODO を入れてレポートに残す。
pub(crate) fn guard_bounds(sts: &[St], tag: &str, rep: &mut Vec<String>) -> Vec<St> {
    let mut out = sts.to_vec();
    if matches!(tag, "c2f" | "rust2c" | "c2cpp" | "rust2f") {
        for s in out.iter_mut() {
            if let St::Array {
                name,
                ty,
                len,
                init,
            } = s
            {
                // 固定長の1次元配列は Fortran へ写せる
                if tag == "c2f" {
                    continue;
                }
                rep.push(format!("配列 {name} は未対応({tag})"));
                let v = if init.is_empty() {
                    String::new()
                } else {
                    format!(" = {{{}}}", init.join(", "))
                };
                *s = St::Todo(format!("{} {name}[{len}]{v};", c_ty(*ty)));
            }
            if let St::Grid { name, ty, dims, .. } = s {
                rep.push(format!("配列 {name} は未対応({tag})"));
                *s = St::Todo(format!("{} {name}[{}][{}];", c_ty(*ty), dims.0, dims.1));
            }
        }
    }
    if !matches!(tag, "c2py" | "c2go") {
        for s in out.iter_mut() {
            if let St::Read { vars } = s {
                rep.push(format!("scanf は未対応({tag})"));
                let names: Vec<&str> = vars.iter().map(|v| v.0.as_str()).collect();
                *s = St::Todo(format!("scanf: {}", names.join(", ")));
            }
            if matches!(s, St::WhileRead { .. }) {
                // ブロックの対応を崩さないよう、実行されない while にする
                rep.push(format!("scanf は未対応({tag})"));
                *s = St::While("1 == 0 /* TODO: scanf */".into());
            }
        }
    }
    if !matches!(tag, "c2py" | "c2f" | "rust2c" | "rust2go") {
        return out;
    }
    let word = crate::util::rxc(r"[A-Za-z_]\w*").unwrap();
    for (i, s) in sts.iter().enumerate().rev() {
        let St::For { to, step, .. } = s else {
            continue;
        };
        let mut depth = 1;
        let changed = sts[i + 1..]
            .iter()
            .take_while(|s| {
                match s {
                    St::For { .. } | St::While(_) | St::WhileRead { .. } | St::If(_) => depth += 1,
                    St::End => depth -= 1,
                    _ => {}
                }
                depth > 0
            })
            .find_map(|s| match s {
                St::Assign { lhs, .. } => {
                    let base = lhs.split('[').next().unwrap_or(lhs);
                    word.find_iter(to)
                        .chain(word.find_iter(step))
                        .any(|w| w.as_str() == base)
                        .then(|| base.to_string())
                }
                _ => None,
            });
        if let Some(v) = changed {
            rep.push(format!(
                "for の本体で上限の変数 {v} を変えています。while に直してください({tag})"
            ));
            out.insert(
                i,
                St::Todo(format!(
                    "for bound {v} changes inside the loop; rewrite as while"
                )),
            );
        }
    }
    out
}

pub(crate) fn summary(rep: &mut Vec<String>, name: &str, sts: &[St], tag: &str) {
    let n = sts.iter().filter(|s| matches!(s, St::Todo(_))).count();
    if n > 0 {
        rep.push(format!(
            "{name}: 未対応の行 {n} 個(TODO({tag}) として残しました)"
        ));
    }
}

/// Fortran の出力に(読めない式などで)残ったビット演算(`& | ^ << >>`)を知らせる。
fn report_f_bits(files: &[(String, String)], tag: &str, rep: &mut Vec<String>) {
    let text = crate::util::rxc(r"'[^']*'|!.*").unwrap();
    let op = crate::util::rxc(r"[\w)]\s*(?:&|\||\^|<<|>>)\s*[\w(~-]").unwrap();
    for (name, body) in files {
        for l in body.lines() {
            if op.is_match(&text.replace_all(l, "")) {
                rep.push(format!("{name}: 未対応({tag}) ビット演算は Fortran の iand/ior/ieor/ishft に直してください `{}`", l.trim()));
            }
        }
    }
}

pub fn c2f(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let files = c2f_files(src, name, rep);
    report_f_bits(&files, "c2f", rep);
    files
}

fn c2f_files(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let from = rep.len();
    let files = c2f_converted(src, name, rep);
    original_lines(src, &mut rep[from..]);
    files
}

fn c2f_converted(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let files = c2f_unwrapped(src, name, rep);
    files
        .iter()
        .for_each(|(_, code)| report_c_library_calls(code, name, rep));
    files
        .into_iter()
        .map(|(n, code)| (n, f_wrap(&code)))
        .collect()
}

/// 書き換えられず Fortran の式に残った C の文字列関数は、ビルドできないので知らせる。
fn report_c_library_calls(code: &str, name: &str, rep: &mut Vec<String>) {
    let call = crate::util::rxc(r#""(?:[^"\n]|"")*"|'(?:[^'\n]|'')*'|\b(str[a-z]+)\s*\("#).unwrap();
    for line in code.lines().filter(|l| !l.trim_start().starts_with('!')) {
        if call.captures_iter(line).any(|c| c.get(1).is_some()) {
            rep.push(format!(
                "{name}: 未対応の C の文字列関数が残っています(c2f) `{}`",
                line.trim()
            ));
        }
    }
}

/// gfortran は 132 桁を超える行を拒否するので、長い行は文字列の外の `, ` か `(` の後ろで `&` を使って継続する。
fn f_wrap(code: &str) -> String {
    let mut out = String::new();
    for line in code.split_inclusive('\n') {
        let mut rest = line.trim_end_matches('\n').to_string();
        while rest.len() > 128 && !rest.trim_start().starts_with('!') {
            let (mut quote, mut cut) = (None, None);
            let mut previous = ' ';
            for (i, c) in rest.char_indices() {
                if i > 120 {
                    break;
                }
                match quote {
                    Some(q) if c == q => quote = None,
                    Some(_) => {}
                    None if c == '\'' || c == '"' => quote = Some(c),
                    // `, ` の後ろ、または呼び出しの `(` の後ろで切る
                    None if c == ' ' && previous == ',' && i > 40 => cut = Some((i, i + 1)),
                    None if c == '(' && i > 40 => cut = Some((i + 1, i + 1)),
                    None => {}
                }
                previous = c;
            }
            let Some((end, next)) = cut else { break };
            out.push_str(&rest[..end]);
            out.push_str(" &\n");
            // 名前や式の途中ではないので、継続行の `&` の後ろに空白を置いてよい
            rest = format!("      & {}", &rest[next..]);
        }
        out.push_str(&rest);
        if line.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

fn c2f_unwrapped(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let src = &f_lower_string_calls(&lower_buffer_writes(&lower_unsigned(src), true));
    if let Some(c) = c2f_units(src, name, rep) {
        return vec![(format!("{}.f90", base(name)), c)];
    }
    let sts = parse_c_fortran(&expand_defines(src, name, rep), name, rep, false, &[]);
    summary(rep, name, &sts, "c2f");
    report_inner_increments(&sts, name, rep);
    vec![(
        format!("{}.f90", base(name)),
        emit_f(&sts, "c2f", &prog_name(name), rep),
    )]
}

/// `fn name(a: i32, b: f64) -> i32 { ... }` を含む Rust を C へ(関数ごとに分けて変換)。
pub(crate) fn rust_units(src: &str) -> Vec<(String, Vec<(String, Ty)>, Option<Ty>, Vec<String>)> {
    let sig = crate::util::rxc(r"^(?:pub\s+)?fn\s+(\w+)\s*\(([^)]*)\)\s*(?:->\s*(\w+))?\s*\{\s*$")
        .unwrap();
    let mut units = vec![];
    let mut cur: Option<(String, Vec<(String, Ty)>, Option<Ty>, Vec<String>)> = None;
    let mut depth = 0i32;
    let ty_of = |t: &str| match t {
        "i64" | "u64" => Ty::Long,
        "f64" | "f32" => Ty::Double,
        "bool" => Ty::Bool,
        _ => Ty::Int,
    };
    for raw in src.lines() {
        let l = raw.split("//").next().unwrap_or("").trim();
        if cur.is_none() {
            if let Some(c) = sig.captures(l) {
                let params = c[2]
                    .split(',')
                    .filter_map(|p| {
                        p.split_once(':').map(|(n, t)| {
                            (
                                n.trim().trim_start_matches("mut ").to_string(),
                                ty_of(t.trim()),
                            )
                        })
                    })
                    .collect();
                cur = Some((
                    c[1].to_string(),
                    params,
                    c.get(3).map(|m| ty_of(m.as_str())),
                    vec![],
                ));
                depth = 1;
            }
            continue;
        }
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
        if depth <= 0 {
            units.push(cur.take().unwrap());
        } else if let Some(u) = cur.as_mut() {
            u.3.push(l.to_string());
        }
    }
    units
}

pub fn rust2c_units(src: &str, name: &str, rep: &mut Vec<String>) -> Option<String> {
    let units = rust_units(src);
    if units.len() < 2 {
        return None;
    }
    let mut preset: HashMap<String, Ty> = HashMap::new();
    for (n, _, r, _) in &units {
        if let Some(t) = r {
            preset.insert(n.clone(), *t);
        }
    }
    let mut protos = String::new();
    let mut bodies = String::new();
    let mut helper = false;
    for (n, params, ret, mut lines) in units {
        if let Some(last) = lines.iter().rposition(|x| !x.is_empty()) {
            let t = lines[last].clone();
            if ret.is_some() && !t.ends_with(';') && !t.ends_with('{') && !t.ends_with('}') {
                lines[last] = format!("return {t};");
            }
        }
        let mut vars = preset.clone();
        for (p, t) in &params {
            vars.insert(p.clone(), *t);
        }
        let text = format!("fn main() {{\n{}\n}}\n", lines.join("\n"));
        let sts = parse_rust_with(&text, name, rep, vars);
        summary(rep, name, &sts, "rust2c");
        let c = emit_c(&sts, "rust2c", rep);
        let Some(a) = c.find("int main(void) {\n") else {
            continue;
        };
        let b = c.rfind("    return 0;\n}\n").unwrap_or(c.len());
        helper |= c.contains("rs_f64(");
        let body = &c[a + "int main(void) {\n".len()..b];
        let ps = if params.is_empty() {
            "void".to_string()
        } else {
            params
                .iter()
                .map(|(p, t)| format!("{} {p}", c_ty(*t)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let sg = format!("{} {n}({ps})", ret.map(c_ty).unwrap_or("void"));
        if n == "main" {
            bodies.push_str(&format!("int main(void) {{\n{body}    return 0;\n}}\n\n"));
        } else {
            protos.push_str(&format!("{sg};\n"));
            bodies.push_str(&format!(
                "/* {} */\n{sg} {{\n{body}}}\n\n",
                crate::i18n::cm(
                    "fn_from",
                    &[("from", "Rust"), ("n", &n), ("tool", "rust2c")]
                )
            ));
        }
    }
    let mut o = format!(
        "/* {} */\n#include <stdio.h>\n#include <stdbool.h>\n",
        crate::i18n::cm("hdr", &[("tool", "rust2c")])
    );
    if helper {
        o.push_str(RS_F64_C.trim_end_matches("int main(void) {"));
    }
    o.push('\n');
    o.push_str(&protos);
    o.push('\n');
    o.push_str(&bodies);
    Some(o)
}

pub fn rust2c(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let from = rep.len();
    let files = rust2c_converted(src, name, rep);
    original_lines(src, &mut rep[from..]);
    files
}

fn rust2c_converted(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    if let Some(c) = rust2c_units(src, name, rep) {
        return vec![(format!("{}.c", base(name)), c)];
    }
    let sts = parse_rust(src, name, rep);
    summary(rep, name, &sts, "rust2c");
    vec![(format!("{}.c", base(name)), emit_c(&sts, "rust2c", rep))]
}

pub fn rust2f(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let files = rust2f_files(src, name, rep);
    report_f_bits(&files, "rust2f", rep);
    files
}

fn rust2f_files(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let from = rep.len();
    let files = rust2f_converted(src, name, rep);
    original_lines(src, &mut rep[from..]);
    files
}

fn rust2f_converted(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    if let Some(c) = rust2f_units(src, name, rep) {
        return vec![(format!("{}.f90", base(name)), c)];
    }
    let sts = parse_rust(src, name, rep);
    summary(rep, name, &sts, "rust2f");
    vec![(
        format!("{}.f90", base(name)),
        emit_f(&sts, "rust2f", &prog_name(name), rep),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: &str = "#include <stdio.h>\nint main(void) {\n    int s = 0, n = 10;\n    double x = 1.5;\n    for (int i = 0; i < n; i++) {\n        if (i % 2 == 0 && i != 4) {\n            s += i;\n        } else if (i > 7) {\n            s -= 1;\n        } else {\n            x = x * 2.0;\n        }\n    }\n    while (n > 0) {\n        n -= 3;\n    }\n    printf(\"s=%d x=%.2f n=%5d\\n\", s, x, n);\n    return 0;\n}\n";
    #[test]
    fn c2f_basic() {
        let mut r = vec![];
        let t = &c2f(C, "a.c", &mut r)[0].1;
        for want in [
            "integer :: s",
            "real(8) :: x",
            "x = 1.5d0",
            "do i = 0, n - 1",
            "if (mod(i, 2) == 0 .and. i /= 4) then",
            "else if (i > 7) then",
            "s = s + (i)",
            "x = x * 2.0d0",
            "end if",
            "end do",
            "do while (n > 0)",
            "write(*, '(a,i0,a,f0.2,a,a)') 's=', s, ' x=', x, ' n=', rs_fmtd(int((n), 8), 5, 0)",
            "function rs_fmtd",
            "end program a",
        ] {
            assert!(t.contains(want), "missing {want}\n{t}");
        }
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn report_lines_point_at_the_original_source() {
        // 波括弧の補いと関数の分割があっても、行番号は元のソースのもの
        let src = "#include <stdio.h>\nint twice(int x) {\n    return x * 2;\n}\nint main(void) {\n    int i;\n    for (i = 0; i < 3; i++)\n        printf(\"%d\\n\", twice(i));\n    foo(&i);\n    return 0;\n}\n";
        let mut r = vec![];
        c2f(src, "n.c", &mut r);
        assert!(
            r.iter()
                .any(|x| x.starts_with("n.c:9:") && x.contains("foo(&i);")),
            "{r:?}"
        );
    }
    #[test]
    fn rust_report_lines_point_at_the_original_source() {
        let src = "fn twice(x: i32) -> i32 {\n    x * 2\n}\nfn main() {\n    let v = vec![1];\n    println!(\"{}\", twice(2));\n}\n";
        for convert in [rust2c, rust2f] {
            let mut r = vec![];
            convert(src, "n.rs", &mut r);
            assert!(
                r.iter()
                    .any(|x| x.starts_with("n.rs:5:") && x.contains("vec!")),
                "{r:?}"
            );
        }
    }
    #[test]
    fn increments_inside_expressions_are_reported() {
        let src = "#include <stdio.h>\nint main(void) {\n    int i = 0;\n    int s = 0;\n    s += ++i + i;\n    printf(\"a--b %d\\n\", s);\n    return 0;\n}\n";
        let mut r = vec![];
        c2f(src, "n.c", &mut r);
        let hits: Vec<&String> = r.iter().filter(|x| x.contains("++ / --")).collect();
        assert!(hits.len() == 1 && hits[0].starts_with("n.c:5:"), "{r:?}");
        let mut r = vec![];
        c_program(src, "n.c", &mut r);
        assert!(r.iter().any(|x| x.contains("++i + i")), "{r:?}");
    }
    #[test]
    fn c2f_todo_kept() {
        let mut r = vec![];
        let t = &c2f(
            "int main(void) {\n    int a[3];\n    foo(&a);\n}\n",
            "b.c",
            &mut r,
        )[0]
        .1;
        assert!(
            t.contains("integer :: a(0:2)") && t.contains("! TODO(c2f): foo(&a);") && r.len() >= 2,
            "{t}\n{r:?}"
        );
    }
    const R: &str = "fn main() {\n    let mut s: i64 = 0;\n    let n = 5;\n    let mut x = 0.5;\n    for i in 1..=n {\n        if i % 2 == 1 {\n            s += i as i64 * 3_000;\n        } else {\n            x *= 2.0;\n        }\n    }\n    let ok = s > 10;\n    println!(\"s={} x={:.3} n={:4} ok={}\", s, x, n, ok);\n    print!(\"{{done}}\");\n    println!();\n}\n";
    #[test]
    fn rust2c_basic() {
        let mut r = vec![];
        let t = &rust2c(R, "r.rs", &mut r)[0].1;
        for want in [
            "long long s = 0;",
            "int n = 5;",
            "double x = 0.5;",
            "for (int i = 1; i <= n; i++) {",
            "s += ((long long)i) * 3000;",
            "x *= 2.0;",
            "bool ok = s > 10;",
            "printf(\"s=%lld x=%.3f n=%4d ok=%s\\n\", s, x, n, (ok) ? \"true\" : \"false\");",
            "printf(\"{done}\");",
            "printf(\"\\n\");",
        ] {
            assert!(t.contains(want), "missing {want}\n{t}");
        }
        assert!(r.is_empty(), "{r:?}");
    }
    #[test]
    fn rust2f_basic() {
        let mut r = vec![];
        let t = &rust2f(R, "r.rs", &mut r)[0].1;
        for want in [
            "integer(8) :: s",
            "integer :: i",
            "logical :: ok",
            "do i = 1, n",
            "s = s + ((int(i, 8)) * 3000)",
            "x = x * (2.0d0)",
            "write(*, '(a,i0,a,f0.3,a,i4,a,a)')",
            "write(*, '(a)', advance='no') '{done}'",
        ] {
            assert!(t.contains(want), "missing {want}\n{t}");
        }
    }
    #[test]
    fn rust_unsupported() {
        let mut r = vec![];
        let t = &rust2c(
            "fn f() {}\nfn main() {\n    let v = vec![1];\n    let x = 1;\n    let x = 2;\n}\n",
            "u.rs",
            &mut r,
        )[0]
        .1;
        assert!(t.contains("TODO(rust2c)") && r.len() >= 2, "{t}\n{r:?}");
    }
}
#[cfg(test)]
mod big_lit {
    #[test]
    fn big_int_literal_is_kind8() {
        assert_eq!(
            super::f_expr("((long long)i) * 3000000000"),
            "(int(i, 8)) * 3000000000_8"
        );
    }
}
#[cfg(test)]
mod rev_step {
    #[test]
    fn rust_rev_and_step_by() {
        let mut r = vec![];
        let src = "fn main() {\n    for i in (0..5).rev() {\n    }\n    for j in (1..=10).step_by(3) {\n    }\n    for k in (0..9).step_by(2).rev() {\n    }\n}\n";
        let t = &super::rust2c(src, "s.rs", &mut r)[0].1;
        assert!(
            t.contains("for (int i = 5 - 1; i >= 0; i--) {")
                && t.contains("for (int j = 1; j <= 10; j += 3) {")
                && t.contains("TODO(rust2c): for k"),
            "{t}"
        );
        let f = &super::rust2f(src, "s.rs", &mut vec![])[0].1;
        assert!(
            f.contains("do i = 5 - 1, 0, -1") && f.contains("do j = 1, 10, 3"),
            "{f}"
        );
    }
}
#[cfg(test)]
mod long_write {
    #[test]
    fn rust2f_long_println_is_wrapped_under_132_columns() {
        let src = "fn main() {\n    let s: i64 = 1;\n    let x: f64 = 1.5;\n    let n: i32 = 3;\n    println!(\"s={} x={:.3} n={:4} ok={} half={} more={} and={} again={}\", s, x, n, true, x / 4.0, s + 1, n + 2, s * 3);\n}\n";
        let f = &super::rust2f(src, "s.rs", &mut vec![])[0].1;
        assert!(f.lines().all(|l| l.len() <= 132), "{f}");
    }
}

#[cfg(test)]
mod fn_tests {
    use super::*;
    #[test]
    fn rust2c_functions() {
        let src = "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\nfn half(x: f64) -> f64 {\n    return x / 2.0;\n}\nfn main() {\n    let s = add(3, 4);\n    println!(\"{}\", s);\n}\n";
        let mut r = vec![];
        let c = &rust2c(src, "a.rs", &mut r)[0].1;
        for w in [
            "int add(int a, int b)",
            "return a + b;",
            "double half(double x)",
            "return x / 2.0;",
            "int main(void)",
        ] {
            assert!(c.contains(w), "missing {w}\n{c}");
        }
    }
}

/// 関数を含む Rust を Fortran へ(関数は program の `contains` の中の function にする)。
pub fn rust2f_units(src: &str, name: &str, rep: &mut Vec<String>) -> Option<String> {
    let units = rust_units(src);
    if units.len() < 2 {
        return None;
    }
    let preset: HashMap<String, Ty> = units
        .iter()
        .filter_map(|(n, _, r, _)| r.map(|t| (n.clone(), t)))
        .collect();
    let decl = crate::util::rxc(r"^  \S.* :: \w+(?:\(0:\d+\))?$").unwrap();
    let mut main_o = String::new();
    let mut funcs = String::new();
    let mut helper = false;
    for (n, params, ret, mut lines) in units {
        if let Some(last) = lines.iter().rposition(|x| !x.is_empty()) {
            let t = lines[last].clone();
            if ret.is_some() && !t.ends_with(';') && !t.ends_with('{') && !t.ends_with('}') {
                lines[last] = format!("return {t};");
            }
        }
        let mut vars = preset.clone();
        for (p, t) in &params {
            vars.insert(p.clone(), *t);
        }
        let text = format!("fn main() {{\n{}\n}}\n", lines.join("\n"));
        let sts = parse_rust_with(&text, name, rep, vars);
        summary(rep, name, &sts, "rust2f");
        let f = emit_f(&sts, "rust2f", "u", rep);
        helper |= f.contains("rs_f64(");
        let a = f
            .find("  implicit none\n")
            .map(|i| i + "  implicit none\n".len())
            .unwrap_or(0);
        let b = f
            .find("contains\n")
            .or_else(|| f.rfind("end program"))
            .unwrap_or(f.len());
        let body = &f[a..b];
        if n == "main" {
            main_o = body.to_string();
            continue;
        }
        let (mut decls, mut stmts) = (String::new(), String::new());
        for l in body.lines() {
            if decl.is_match(l) && !params.iter().any(|(p, _)| l.ends_with(&format!(":: {p}"))) {
                decls.push_str(&format!("  {l}\n"));
            } else {
                stmts.push_str(&format!("  {l}\n"));
            }
        }
        let pn = params
            .iter()
            .map(|(p, _)| p.clone())
            .collect::<Vec<_>>()
            .join(", ");
        // 戻り値なし(void)は subroutine、ある場合は function(`call 名前(...)` と対応する)
        if ret.is_none() {
            funcs.push_str(&format!(
                "  ! {}\n  subroutine {n}({pn})\n",
                crate::i18n::cm_f(
                    "fn_from_void",
                    &[("from", "Rust"), ("n", &n), ("tool", "rust2f")],
                    "  "
                )
            ));
        } else {
            funcs.push_str(&format!(
                "  ! {}\n  function {n}({pn}) result(rs_ret)\n",
                crate::i18n::cm_f(
                    "fn_from",
                    &[("from", "Rust"), ("n", &n), ("tool", "rust2f")],
                    "  "
                )
            ));
        }
        for (p, t) in &params {
            funcs.push_str(&format!("    {}, intent(in) :: {p}\n", f_ty(*t)));
        }
        if ret.is_none() {
            funcs.push_str(&format!("{decls}{stmts}  end subroutine {n}\n\n"));
        } else {
            funcs.push_str(&format!(
                "    {} :: rs_ret\n{decls}{stmts}  end function {n}\n\n",
                f_ty(ret.unwrap_or(Ty::Int))
            ));
        }
    }
    let prog = prog_name(name);
    let mut o = format!(
        "! {}\nprogram {prog}\n  implicit none\n{main_o}contains\n{funcs}",
        crate::i18n::cm_f("hdr", &[("tool", "rust2f")], "")
    );
    if helper {
        o.push_str(RS_F64_F.trim_start_matches("contains\n"));
    }
    o.push_str(&format!("end program {prog}\n"));
    Some(o)
}

#[cfg(test)]
mod fn_tests_f {
    use super::*;
    #[test]
    fn rust2f_functions() {
        let src = "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\nfn main() {\n    let s = add(3, 4);\n    println!(\"{}\", s);\n}\n";
        let mut r = vec![];
        let f = &rust2f(src, "a.rs", &mut r)[0].1;
        for w in [
            "function add(a, b) result(rs_ret)",
            "rs_ret = a + b",
            "contains",
            "end function add",
            "s = add(3, 4)",
        ] {
            assert!(f.contains(w), "missing {w}\n{f}");
        }
    }
}

/// C の関数(`int add(int a, int b) { ... }`)を含むソースの分割。
/// 出力引数を長さ 1 の配列に書き換える。
/// 呼ばれる側の `int *p` と `*p` は `int p[]` と `p[0]`、呼ぶ側の `&x` は配列にした `x` になる。
/// 書き換えられない形はそのまま残し、後の段階で未対応として知らせる。
fn lower_out_params(src: &str) -> String {
    let sig = crate::util::rxc(
        r"^(?:static\s+)?(?:void|int|long long|double|bool)\s+\w+\s*\(([^)]*)\)\s*\{\s*$",
    )
    .unwrap();
    let mut lines: Vec<String> = src.lines().map(str::to_string).collect();
    let (mut start, mut depth) = (None, 0i32);
    for i in 0..lines.len() {
        let l = lines[i].split("//").next().unwrap_or("").trim().to_string();
        if start.is_none() {
            if sig.is_match(&l) {
                (start, depth) = (Some(i), 1);
            }
            continue;
        }
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
        if depth <= 0 {
            if let Some(a) = start.take() {
                box_out_params(&mut lines[a..i], &sig);
                box_addressed_locals(&mut lines[a..i]);
            }
        }
    }
    lines.join("\n") + "\n"
}

/// 文字列・文字の外にある名前 `n` を、前後の文字を見て置き換える。
fn replace_name(line: &str, n: &str, make: &dyn Fn(&str, &str) -> Option<String>) -> String {
    let token = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\b[A-Za-z_]\w*"#).unwrap();
    let (mut out, mut last) = (String::new(), 0);
    for m in token.find_iter(line).filter(|m| m.as_str() == n) {
        out.push_str(&line[last..m.start()]);
        last = m.end();
        match make(&out, &line[m.end()..]) {
            Some(new) => out = new,
            None => out.push_str(n),
        }
    }
    out + &line[last..]
}

/// `before` の末尾の `*` が掛け算ではなく間接参照なら、`*` を除いた前半を返す。
fn strip_deref(before: &str) -> Option<&str> {
    let head = before.trim_end().strip_suffix('*')?;
    let t = head.trim_end();
    let operand = t.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ')' || c == ']');
    (!operand || t.ends_with("return")).then_some(head)
}

fn box_out_params(f: &mut [String], sig: &Regex) {
    let Some(params) = sig.captures(f[0].trim()).map(|c| c[1].to_string()) else {
        return;
    };
    let pointer =
        crate::util::rxc(r"^\s*(int|long long|double|bool)\s*\*\s*([A-Za-z_]\w*)\s*$").unwrap();
    for p in params.split(',') {
        let Some(c) = pointer.captures(p) else {
            continue;
        };
        let n = &c[2];
        let word = crate::util::rxc(&format!(r"\b{n}\b")).unwrap();
        let body = f[1..].join("\n");
        let (mut derefs, mut other) = (0, false);
        for m in word.find_iter(&body) {
            let (before, after) = (body[..m.start()].trim_end(), body[m.end()..].trim_start());
            if strip_deref(before).is_some()
                && !after.starts_with("++")
                && !after.starts_with("--")
                && !after.starts_with('[')
            {
                derefs += 1;
            } else if !(before.ends_with(['(', ',']) && after.starts_with([',', ')'])) {
                other = true;
            }
        }
        if derefs == 0 || other {
            continue;
        }
        f[0] = f[0].replace(
            p,
            &format!(
                "{} {n}[]",
                if p.starts_with(' ') {
                    format!(" {}", &c[1])
                } else {
                    c[1].to_string()
                }
            ),
        );
        for line in f[1..].iter_mut() {
            *line = replace_name(line, n, &|before, _| {
                strip_deref(before).map(|head| format!("{head}{n}[0]"))
            });
        }
    }
}

fn box_addressed_locals(f: &mut [String]) {
    let address = crate::util::rxc(r"[(,]\s*&\s*([A-Za-z_]\w*)\s*[,)]").unwrap();
    let mut names: Vec<String> = vec![];
    for line in f[1..].iter().filter(|l| !l.contains("scanf")) {
        // 隣り合う引数 `(&a, &b)` は区切りを共有するので、1 文字ずつ進める
        let mut at = 0;
        while let Some(c) = address.captures_at(line, at) {
            at = c.get(1).map_or(line.len(), |m| m.end());
            if !names.contains(&c[1].to_string()) {
                names.push(c[1].to_string());
            }
        }
    }
    for n in names {
        let decl = crate::util::rxc(&format!(
            r"^(\s*)(int|long long|double|bool)\s+{n}\s*(?:=\s*([^,;]+))?;\s*$"
        ))
        .unwrap();
        let scanned = crate::util::rxc(&format!(r"scanf.*&\s*{n}\b")).unwrap();
        let Some(at) = f.iter().position(|l| decl.is_match(l)) else {
            continue;
        };
        if f.iter().any(|l| scanned.is_match(l)) {
            continue;
        }
        for (i, line) in f.iter_mut().enumerate().skip(1) {
            if i == at {
                *line = decl
                    .replace(line, |c: &regex::Captures| {
                        format!(
                            "{}{} {n}[1] = {{{}}};",
                            &c[1],
                            &c[2],
                            c.get(3).map_or("0", |v| v.as_str())
                        )
                    })
                    .into_owned();
            } else if i > at {
                *line = replace_name(line, &n, &|before, after| {
                    if before.ends_with('.') || before.ends_with("->") {
                        return None;
                    }
                    let head = before.trim_end();
                    match head.strip_suffix('&') {
                        Some(h)
                            if h.trim_end().ends_with(['(', ','])
                                && after.trim_start().starts_with([',', ')']) =>
                        {
                            Some(format!("{h}{n}"))
                        }
                        _ => Some(format!("{before}{n}[0]")),
                    }
                });
            }
        }
    }
}

/// 添字で使うか、そのまま別の関数へ渡すだけのポインタ引数は、配列の引数 `名前[]` にする。
fn pointers_as_arrays(params: &mut [(String, Ty)], body: &[String]) {
    let text = body.join("\n");
    for (p, _) in params.iter_mut() {
        let Some(n) = p
            .strip_prefix('*')
            .filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_'))
        else {
            continue;
        };
        let word = crate::util::rxc(&format!(r"\b{n}\b")).unwrap();
        let test =
            crate::util::rxc(&format!(r"\b(if|while)\s*\(\s*!?\s*{n}\s*\)|&\s*{n}\b")).unwrap();
        let as_array = word.find_iter(&text).all(|m| {
            let (before, after) = (text[..m.start()].trim_end(), text[m.end()..].trim_start());
            after.starts_with('[')
                || (before.ends_with(['(', ',']) && after.starts_with([',', ')']))
        });
        if as_array && !test.is_match(&text) {
            *p = format!("{n}[]");
        }
    }
}

pub(crate) fn c_units(src: &str) -> Vec<(String, Vec<(String, Ty)>, Option<Ty>, Vec<String>)> {
    let sig = crate::util::rxc(r"^(?:(void|int|long long int|long long|long int|long|double|bool)\s+|(?:const\s+)?char\s*\*\s*)(\w+)\s*\(([^)]*)\)\s*\{\s*$").unwrap();
    let ty_of = |t: &str| match t.trim() {
        "long" | "long int" | "long long" | "long long int" => Ty::Long,
        "double" | "float" => Ty::Double,
        "bool" => Ty::Bool,
        _ => Ty::Int,
    };
    let strings = string_vars(src);
    let mut units = vec![];
    let mut cur: Option<(String, Vec<(String, Ty)>, Option<Ty>, Vec<String>)> = None;
    let mut depth = 0i32;
    for raw in src.lines() {
        let l = raw.split("//").next().unwrap_or("").trim();
        if cur.is_none() {
            if let Some(c) = sig.captures(l) {
                let ps = c[3].trim();
                let params = if ps.is_empty() || ps == "void" {
                    vec![]
                } else {
                    ps.split(',')
                        .filter_map(|p| {
                            // `const` を外し、`int* a` の `*` は名前の側へ寄せる
                            let p = p.replace("const ", "");
                            let p = match p.split_once('*') {
                                Some((t, n)) => format!("{} *{}", t.trim(), n.replace(' ', "")),
                                None => p.trim().to_string(),
                            };
                            p.rsplit_once(' ').map(|(t, n)| {
                                if let Some(s) = n.strip_prefix('*').filter(|s| {
                                    t.trim() == "char" && strings.iter().any(|v| v == s)
                                }) {
                                    return (s.to_string(), Ty::Str);
                                }
                                // 1 次元配列の引数は `名前[]` にそろえる
                                let n = n.trim();
                                let n = match n.split_once('[') {
                                    Some((base, rest)) if !rest.contains('[') => {
                                        format!("{base}[]")
                                    }
                                    _ => n.to_string(),
                                };
                                (n, ty_of(t))
                            })
                        })
                        .collect()
                };
                cur = Some((
                    c[2].to_string(),
                    params,
                    match c.get(1).map(|m| m.as_str()) {
                        Some("void") => None,
                        Some(t) => Some(ty_of(t)),
                        None => Some(Ty::Str),
                    },
                    vec![],
                ));
                depth = 1;
            }
            continue;
        }
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
        if depth <= 0 {
            let mut u = cur.take().unwrap();
            pointers_as_arrays(&mut u.1, &u.3);
            units.push(u);
        } else if let Some(u) = cur.as_mut() {
            u.3.push(l.to_string());
        }
    }
    units
}

/// 関数の中で `long` / `long long` として宣言された名前(引数を含む)。
fn f_long_names(params: &[(String, Ty)], lines: &[String]) -> Vec<String> {
    let decl = crate::util::rxc(r"\blong(?:\s+long)?(?:\s+int)?\s+([^;()]+)[;)]").unwrap();
    let mut names: Vec<String> = params
        .iter()
        .filter(|p| p.1 == Ty::Long)
        .map(|p| p.0.clone())
        .collect();
    for c in lines.iter().flat_map(|l| decl.captures_iter(l)) {
        for v in split_args(&c[1]) {
            names.push(v.split(['=', '[']).next().unwrap_or("").trim().to_string());
        }
    }
    names
}

/// 関数の中で `double` として宣言された名前(引数を含む)。
fn f_double_names(params: &[(String, Ty)], lines: &[String]) -> Vec<String> {
    let decl = crate::util::rxc(r"\b(?:double|float)\s+([^;()]+)[;)]").unwrap();
    let mut names: Vec<String> = params
        .iter()
        .filter(|p| p.1 == Ty::Double)
        .map(|p| p.0.clone())
        .collect();
    for c in lines.iter().flat_map(|l| decl.captures_iter(l)) {
        for v in split_args(&c[1]) {
            names.push(v.split(['=', '[']).next().unwrap_or("").trim().to_string());
        }
    }
    names
}

/// `a` の最初の `(` が末尾の `)` と対になっているか。
fn f_closes_at_end(a: &str) -> bool {
    let mut depth = 0;
    for (i, ch) in a.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1 == a.len();
                }
            }
            _ => {}
        }
    }
    false
}

/// Fortran は引数の型を自動で変換しないので、C の暗黙の変換をキャストとして書き足す。
/// `double` の引数には小数の定数と `double` の名前以外すべて、整数の引数には小数を含む式だけ。
fn f_cast_args(
    line: &str,
    signatures: &[(String, Vec<Ty>, Option<Ty>)],
    doubles: &[String],
    longs: &[String],
) -> String {
    let found = crate::util::rxc(r#""(?:[^"\\]|\\.)*"|\b([A-Za-z_]\w*)\s*\("#).unwrap();
    let decimal = crate::util::rxc(r"^-?(?:\d+\.\d*|\.\d+)$").unwrap();
    for c in found.captures_iter(line) {
        let Some(sig) = c
            .get(1)
            .and_then(|n| signatures.iter().find(|s| s.0 == n.as_str()))
        else {
            continue;
        };
        let start = c.get(0).unwrap().end();
        let (mut depth, mut quote, mut previous) = (1, false, ' ');
        let end = line[start..].char_indices().find_map(|(i, ch)| {
            match ch {
                '"' if previous != '\\' => quote = !quote,
                '(' if !quote => depth += 1,
                ')' if !quote => depth -= 1,
                _ => {}
            }
            previous = ch;
            (depth == 0).then_some(start + i)
        });
        let Some(end) = end else { break };
        let args: Vec<String> = split_args(&line[start..end])
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let a = f_cast_args(a, signatures, doubles, longs);
                let call = signatures.iter().any(|s| {
                    s.2 == Some(Ty::Double)
                        && a.starts_with(&format!("{}(", s.0))
                        && f_closes_at_end(&a)
                });
                let is_double = call || doubles.iter().any(|d| d == &a) || decimal.is_match(&a);
                let has_double = f_has_double(&a, signatures, doubles);
                let long_call = signatures.iter().any(|s| {
                    s.2 == Some(Ty::Long)
                        && a.starts_with(&format!("{}(", s.0))
                        && f_closes_at_end(&a)
                });
                match sig.1.get(i) {
                    Some(Ty::Double) if !is_double => format!("(double)({a})"),
                    Some(Ty::Int)
                        if (has_double || longs.iter().any(|d| d == &a))
                            && !a.starts_with("(int)") =>
                    {
                        format!("(int)({a})")
                    }
                    Some(Ty::Long)
                        if !longs.iter().any(|d| d == &a)
                            && !long_call
                            && !a.starts_with("(long)") =>
                    {
                        format!("(long)({a})")
                    }
                    _ => a,
                }
            })
            .collect();
        // 先頭の呼び出しを書き換えたら、残りは後ろの文字列として続ける
        return format!(
            "{}{}){}",
            &line[..start],
            args.join(", "),
            f_cast_args(&line[end + 1..], signatures, doubles, longs)
        );
    }
    line.to_string()
}

/// 整数の引数へ渡す小数の式と、整数を返す関数の小数の `return` に `(int)` を書き足す。
fn f_int_conversions(
    lines: &[String],
    params: &[(String, Ty)],
    ret: Option<Ty>,
    signatures: &[(String, Vec<Ty>, Option<Ty>)],
) -> Vec<String> {
    let doubles = f_double_names(params, lines);
    let longs = f_long_names(params, lines);
    let returns = crate::util::rxc(r"\breturn\s+([^;]+);").unwrap();
    lines
        .iter()
        .map(|l| {
            let l = f_cast_args(l, signatures, &doubles, &longs);
            if ret != Some(Ty::Int) {
                return l;
            }
            returns
                .replace_all(&l, |c: &regex::Captures| {
                    if f_has_double(&c[1], signatures, &doubles) && !c[1].starts_with("(int)") {
                        format!("return (int)({});", &c[1])
                    } else {
                        c[0].to_string()
                    }
                })
                .into_owned()
        })
        .collect()
}

/// 式に小数の定数、`double` の名前、`double` を返す関数の呼び出しがあるか。
fn f_has_double(e: &str, signatures: &[(String, Vec<Ty>, Option<Ty>)], doubles: &[String]) -> bool {
    let word = |w: &str, after: &str| {
        crate::util::rxc(&format!(r"\b{}\b{after}", regex::escape(w)))
            .unwrap()
            .is_match(e)
    };
    crate::util::rxc(r"\d\.\d").unwrap().is_match(e)
        || doubles.iter().any(|d| word(d, ""))
        || signatures
            .iter()
            .any(|s| s.2 == Some(Ty::Double) && word(&s.0, r"\s*\("))
}

/// 値を返す C の関数(名前、Fortran の型、直接または呼び先で出力するか)。
fn f_value_funcs(
    units: &[(String, Vec<(String, Ty)>, Option<Ty>, Vec<String>)],
) -> Vec<(String, &'static str, bool)> {
    let output = crate::util::rxc(r"\b(?:printf|puts|putchar)\s*\(").unwrap();
    let mut prints: Vec<bool> = units
        .iter()
        .map(|u| u.3.iter().any(|l| output.is_match(l)))
        .collect();
    loop {
        let mut changed = false;
        for i in 0..units.len() {
            let calls = |j: usize| {
                let re =
                    crate::util::rxc(&format!(r"\b{}\s*\(", regex::escape(&units[j].0))).unwrap();
                units[i].3.iter().any(|l| re.is_match(l))
            };
            if !prints[i] && (0..units.len()).any(|j| prints[j] && calls(j)) {
                prints[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    units
        .iter()
        .zip(prints)
        .filter(|(u, _)| u.0 != "main")
        .filter_map(|(u, p)| u.2.map(|t| (u.0.clone(), f_result_ty(t), p)))
        .collect()
}

/// `s` の中の `name(..)` の呼び出し(文字列の外)の範囲。
fn f_call_spans(s: &str, name: &str) -> Vec<(usize, usize)> {
    let re = crate::util::rxc(&format!(r"'(?:[^'\n]|'')*'|\b{}\(", regex::escape(name))).unwrap();
    let mut v = vec![];
    for m in re.find_iter(s).filter(|m| !m.as_str().starts_with('\'')) {
        let (mut depth, mut quote) = (1, false);
        for (i, c) in s[m.end()..].char_indices() {
            match c {
                '\'' => quote = !quote,
                '(' if !quote => depth += 1,
                ')' if !quote => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                v.push((m.start(), m.end() + i + 1));
                break;
            }
        }
    }
    v
}

/// Fortran では関数を `call` できず、出力中の `write` から出力する関数も呼べないので、`block` の一時変数に受ける。
fn f_fix_calls(code: &str, rets: &[(String, &'static str, bool)], rep: &mut Vec<String>) -> String {
    let call = crate::util::rxc(r"^( *)call (\w+)\((.*)\)$").unwrap();
    let mut out = String::new();
    let mut lines = code.split_inclusive('\n');
    while let Some(line) = lines.next() {
        let mut stmt = line.trim_end_matches('\n').to_string();
        while stmt.ends_with('&') {
            let Some(next) = lines.next() else { break };
            stmt.push('\n');
            stmt.push_str(next.trim_end_matches('\n'));
        }
        let ind = &stmt[..stmt.len() - stmt.trim_start().len()];
        let block = |ty: &str, first: String, then: Option<String>| {
            let mut b = format!("{ind}block\n{ind}  {ty} :: rs_tmp\n{ind}  {first}\n");
            if let Some(t) = then {
                b.push_str(&format!("{ind}  {t}\n"));
            }
            b.push_str(&format!("{ind}end block"));
            b
        };
        let replaced = if let Some((c, r)) = call
            .captures(&stmt)
            .and_then(|c| rets.iter().find(|r| r.0 == c[2]).map(|r| (c, r)))
        {
            Some(block(r.1, format!("rs_tmp = {}({})", &c[2], &c[3]), None))
        } else if stmt.trim_start().starts_with("write(*,") {
            let found: Vec<_> = rets
                .iter()
                .filter(|r| r.2)
                .flat_map(|r| f_call_spans(&stmt, &r.0).into_iter().map(move |s| (s, r)))
                .collect();
            match found.as_slice() {
                [] => None,
                [((a, b), r)] => {
                    let write = format!("{}rs_tmp{}", &stmt[ind.len()..*a], &stmt[*b..]);
                    Some(block(
                        r.1,
                        format!("rs_tmp = {}", &stmt[*a..*b]),
                        Some(write),
                    ))
                }
                _ => {
                    rep.push(format!(
                        "出力する関数を 1 つの printf の中で 2 回以上呼ぶ式は未対応(c2f) `{}`",
                        stmt.trim()
                    ));
                    Some(format!(
                        "{ind}! TODO(c2f): {}",
                        stmt.trim().replace('\n', " ")
                    ))
                }
            }
        } else {
            None
        };
        out.push_str(replaced.as_deref().unwrap_or(&stmt));
        out.push('\n');
    }
    out
}

/// `&x` を引数にする呼び出しが、このソースで定義した関数(と `scanf`)だけか。
fn addresses_only_to_defined(src: &str) -> bool {
    let defined: Vec<String> = c_units(src).into_iter().map(|u| u.0).collect();
    let call = crate::util::rxc(r"\b([A-Za-z_]\w*)\s*\((?:[^()]*,)?\s*&\s*[A-Za-z_]").unwrap();
    let found = call
        .captures_iter(src)
        .all(|c| matches!(&c[1], "scanf" | "if" | "while") || defined.iter().any(|d| d == &c[1]));
    found
}

pub fn c2f_units(src: &str, name: &str, rep: &mut Vec<String>) -> Option<String> {
    let src = &expand_defines(src, name, rep);
    // 定義の無い関数へ `&x` を渡すソースは書き換えない(書き換えると未対応の呼び出しがレポートから消える)
    let src = &if addresses_only_to_defined(src) {
        lower_out_params(src)
    } else {
        src.clone()
    };
    let units = c_units(src);
    if units.len() < 2 {
        return None;
    }
    let decl = crate::util::rxc(r"^  \S.* :: \w+(?:\(0:\d+\))?$").unwrap();
    let (mut main_o, mut funcs, mut helpers) = (String::new(), String::new(), String::new());
    // 値を返す関数(名前、Fortran の型、中で出力するか)
    let rets = f_value_funcs(&units);
    let string_returns = string_funcs(src);
    // 配列の引数は型変換の対象外
    let signatures: Vec<(String, Vec<Ty>, Option<Ty>)> = units
        .iter()
        .map(|u| {
            (
                u.0.clone(),
                u.1.iter()
                    .map(|p| if p.0.contains('[') { Ty::Str } else { p.1 })
                    .collect(),
                u.2,
            )
        })
        .collect();
    for (n, params, ret, lines) in units {
        let is_main = n == "main";
        // 書き換えられなかったポインタ引数は、Fortran の構文を壊さないよう `*` を外して知らせる
        for (p, _) in params.iter().filter(|(p, _)| p.starts_with('*')) {
            rep.push(format!("{n}: ポインタ引数 `{p}` は未対応(c2f)"));
        }
        let params: Vec<(String, Ty)> = params
            .into_iter()
            .map(|(p, t)| (p.trim_start_matches('*').to_string(), t))
            .collect();
        let doubles = f_double_names(&params, &lines);
        let longs = f_long_names(&params, &lines);
        let lines: Vec<String> = lines
            .iter()
            .map(|l| f_cast_args(l, &signatures, &doubles, &longs))
            .collect();
        let text = format!("int main(void) {{\n{}\n}}\n", lines.join("\n"));
        if params
            .iter()
            .any(|(p, t)| p.contains('[') && (!p.ends_with("[]") || *t == Ty::Str))
        {
            rep.push(format!("{n}: 多次元・文字列の配列の引数は未対応(c2f)"));
        }
        let strings: Vec<String> = params
            .iter()
            .filter(|p| p.1 == Ty::Str)
            .map(|p| p.0.clone())
            .chain(string_returns.iter().cloned())
            .collect();
        let sts = parse_c_fortran(&text, name, rep, !is_main, &strings);
        summary(rep, name, &sts, "c2f");
        report_inner_increments(&sts, name, rep);
        let f = emit_f(&sts, "c2f", "u", rep);
        helpers.push_str(&f);
        let a = f
            .find("  implicit none\n")
            .map(|i| i + "  implicit none\n".len())
            .unwrap_or(0);
        let b = f
            .find("contains\n")
            .or_else(|| f.rfind("end program"))
            .unwrap_or(f.len());
        let body = &f[a..b];
        if is_main {
            main_o = body.to_string();
            continue;
        }
        let (mut decls, mut stmts) = (String::new(), String::new());
        for l in body.lines() {
            if decl.is_match(l) && !params.iter().any(|(p, _)| l.ends_with(&format!(":: {p}"))) {
                decls.push_str(&format!("  {l}\n"));
            } else {
                stmts.push_str(&format!("  {l}\n"));
            }
        }
        let pn = params
            .iter()
            .map(|(p, _)| p.trim_end_matches("[]").to_string())
            .collect::<Vec<_>>()
            .join(", ");
        // 戻り値なし(void)は subroutine、ある場合は function(`call 名前(...)` と対応する)
        if ret.is_none() {
            funcs.push_str(&format!(
                "  ! {}\n  subroutine {n}({pn})\n",
                crate::i18n::cm_f(
                    "fn_from_void",
                    &[("from", "C"), ("n", &n), ("tool", "c2f")],
                    "  "
                )
            ));
        } else {
            funcs.push_str(&format!(
                "  ! {}\n  function {n}({pn}) result(rs_ret)\n",
                crate::i18n::cm_f(
                    "fn_from",
                    &[("from", "C"), ("n", &n), ("tool", "c2f")],
                    "  "
                )
            ));
        }
        for (p, t) in &params {
            // 配列は C と同じく 0 始まりで長さを持たない。書き換えは呼び出し元に反映されるので intent は付けない
            match p.strip_suffix("[]") {
                // 文字列の引数は、渡された長さのまま受ける
                None if *t == Ty::Str => {
                    funcs.push_str(&format!("    character(len=*), intent(in) :: {p}\n"))
                }
                Some(a) => funcs.push_str(&format!("    {} :: {a}(0:*)\n", f_ty(*t))),
                None => {
                    // 中で書き換える引数は、C と同じく値の写しにする
                    let written =
                        crate::util::rxc(&format!(r"(?m)(?:^[ \t]*|\) |\bdo ){p}[ \t]*=[^=]"))
                            .unwrap();
                    let attribute = if written.is_match(&stmts) {
                        "value"
                    } else {
                        "intent(in)"
                    };
                    funcs.push_str(&format!("    {}, {attribute} :: {p}\n", f_ty(*t)));
                }
            }
        }
        if ret.is_none() {
            funcs.push_str(&format!("{decls}{stmts}  end subroutine {n}\n\n"));
        } else {
            funcs.push_str(&format!(
                "    {} :: rs_ret\n{decls}{stmts}  end function {n}\n\n",
                f_result_ty(ret.unwrap_or(Ty::Int))
            ));
        }
    }
    let (main_o, funcs) = (
        f_fix_calls(&main_o, &rets, rep),
        f_fix_calls(&funcs, &rets, rep),
    );
    let prog = prog_name(name);
    let mut o = format!(
        "! {}\nprogram {prog}\n  implicit none\n{main_o}contains\n{funcs}",
        crate::i18n::cm_f("hdr", &[("tool", "c2f")], "")
    );
    o.push_str(&f_helpers(&helpers));
    o.push_str(&format!("end program {prog}\n"));
    Some(o)
}

#[cfg(test)]
mod fn_tests_c2f {
    use super::*;
    #[test]
    fn c2f_functions() {
        let src = "int add(int a, int b) {\n    return a + b;\n}\nint main(void) {\n    int s = add(3, 4);\n    printf(\"%d\n\", s);\n    return 0;\n}\n";
        let mut r = vec![];
        let f = &c2f(src, "a.c", &mut r)[0].1;
        for w in [
            "function add(a, b) result(rs_ret)",
            "rs_ret = a + b",
            "s = add(3, 4)",
            "contains",
        ] {
            assert!(f.contains(w), "missing {w}\n{f}");
        }
    }
}

#[cfg(test)]
mod one_line_block_tests {
    use super::expand_one_line_blocks;

    #[test]
    fn splits_if_and_else_blocks() {
        let got = expand_one_line_blocks("fn f(n: i64) -> i64 {\n    if n < 2 { return n; }\n    if n > 5 { n = 1; } else { n = 2; }\n    n\n}\n");
        assert!(
            got.contains("    if n < 2 {\n        return n;\n    }\n"),
            "{got}"
        );
        assert!(got.contains("if n > 5 {\n        n = 1;\n    }"), "{got}");
    }

    #[test]
    fn leaves_multi_line_and_comment_lines_alone() {
        let src = "if a {\n    b();\n}\nlet x = 1; // if c { d; }\n";
        assert_eq!(expand_one_line_blocks(src), src);
    }
}
