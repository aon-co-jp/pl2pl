//! `pl2pl py2rust`: 簡単な Python 3 スクリプト(int/float/str の変数、算術、print、if/elif/else、while、
//! `for i in range(...)`、`def f(a, b): return ...`)を Rust へ変換する最初の一歩。
//! 型は最初の代入から推定(`/` か小数点があれば f64、なければ i64、文字列リテラルは &str)。
//! 負数の `//` と `%` は Python と違う向き(床/切り捨て)になり得るので、`//` と `%` は Python と同じ向きの `__fdiv` / `__mod` にする
//! (どちらも非負の値では Python と一致)。変換できない行は TODO として残しレポートに載せる。
use regex::Regex;
use std::collections::HashMap;

/// Memoized `Regex::new`: patterns built inside per-line loops were recompiled on every line (quadratic time on real repositories).
fn rxc(p: &str) -> Result<Regex, regex::Error> {
    thread_local! { static CACHE: std::cell::RefCell<std::collections::HashMap<String, Regex>> = std::cell::RefCell::new(std::collections::HashMap::new()); }
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(p) {
            return Ok(r.clone());
        }
        let r = Regex::new(p)?;
        c.borrow_mut().insert(p.to_string(), r.clone());
        Ok(r)
    })
}

#[derive(Clone, Copy, PartialEq)]
enum T {
    I,
    F,
    S,
    B,
}

fn tname(t: T) -> &'static str {
    match t {
        T::I => "i64",
        T::F => "f64",
        T::S => "String",
        T::B => "bool",
    }
}

fn is_float(e: &str, vars: &HashMap<String, T>, fns: &HashMap<String, T>) -> bool {
    let s = e.replace("//", "  ");
    let s = rxc(r"\bint\([^()]*\)")
        .unwrap()
        .replace_all(&s, "0")
        .into_owned();
    // count() は要素の型によらず整数。
    let s = rxc(r"\b\w+\.(count|index)\([^()]*\)")
        .unwrap()
        .replace_all(&s, "0")
        .into_owned();
    let s = rxc(r"\bround\([^(),]*\)")
        .unwrap()
        .replace_all(&s, "0")
        .into_owned();
    if s.contains("float(") {
        return true;
    }
    if s.contains("math.") {
        return true;
    }
    if rxc(r"\bself\.(\w+)")
        .unwrap()
        .captures_iter(&s)
        .any(|c| FFIELDS.with(|f| f.borrow().iter().any(|x| *x == c[1])))
    {
        return true;
    }
    let s = rxc(r"\blen\(\w+\)")
        .unwrap()
        .replace_all(&s, "0")
        .into_owned();
    if FLISTS.with(|l| {
        l.borrow().iter().any(|n| {
            rxc(&format!(r"\b{}\b", regex::escape(n)))
                .unwrap()
                .is_match(&s)
        })
    }) {
        return true;
    }
    let s = rxc(r"len(w+)").unwrap().replace_all(&s, "0").into_owned();
    if FLISTS.with(|l| {
        l.borrow().iter().any(|n| {
            rxc(&format!(r"{}", regex::escape(n)))
                .unwrap()
                .is_match(&s)
        })
    }) {
        return true;
    }
    if rxc(r"\d\.\d|\d\.|\.\d").unwrap().is_match(&s) || s.contains('/') {
        return true;
    }
    for m in rxc(r"[A-Za-z_]\w*").unwrap().find_iter(&s) {
        if vars.get(m.as_str()) == Some(&T::F) {
            return true;
        }
        if fns.get(m.as_str()) == Some(&T::F) {
            return true;
        }
    }
    false
}

/// 整数リストの any / all / sum を生成式のまま書いた形(条件は「v 比較 整数」まで)を反復子にする。
fn gen_aggs(e: &str) -> String {
    let ints = |n: &str| {
        LISTS.with(|l| l.borrow().contains(&n.to_string()))
            && !FLISTS.with(|l| l.borrow().contains(&n.to_string()))
            && !SLISTS.with(|l| l.borrow().contains(&n.to_string()))
    };
    let e = rxc(r"\b(any|all)\((\w+) (==|!=|<=|>=|<|>) (-?\d+) for (\w+) in (\w+)\)")
        .unwrap()
        .replace_all(e, |c: &regex::Captures| {
            if c[2] != c[5] || !ints(&c[6]) {
                return c[0].to_string();
            }
            format!(
                "{}.iter().{}(|{v}| *{v} {} {})",
                &c[6],
                &c[1],
                &c[3],
                &c[4],
                v = &c[5]
            )
        })
        .into_owned();
    // "AB" in [文字列内包表記]・not in
    let e = rxc(r#"(?:"([^"'\\{}]*)"|'([^"'\\{}]*)')( not)? in (\[[^\[\]]+\])"#)
        .unwrap()
        .replace_all(&e, |c: &regex::Captures| {
            let Some(v) = str_comp(&c[4]) else {
                return c[0].to_string();
            };
            let neg = if c.get(3).is_some() { "!" } else { "" };
            format!(
                "{neg}({v}).contains(&\"{}\".to_string())",
                c.get(1).or(c.get(2)).unwrap().as_str()
            )
        })
        .into_owned();
    // "-".join(["a", "b"])
    let e = Regex::new(r#"("[^"\\{}]*")\.join\((\[\s*"[^"\\]*"(?:\s*,\s*"[^"\\]*")*\s*\])\)"#)
        .unwrap()
        .replace_all(&e, "$2.join($1)")
        .into_owned();
    // "-".join([文字列内包表記])
    let e = rxc(r#"(?:"([^"'\\{}]*)"|'([^"'\\{}]*)')\.join\((\[[^\[\]]+\])\)"#)
        .unwrap()
        .replace_all(&e, |c: &regex::Captures| {
            let Some(v) = str_comp(&c[3]) else {
                return c[0].to_string();
            };
            format!(
                "({v}).join(\"{}\")",
                c.get(1).or(c.get(2)).unwrap().as_str()
            )
        })
        .into_owned();
    // len/sum/max/min([内包表記])
    let e = rxc(r"\b(len|sum|max|min)\((\[[^\[\]]* for [^\[\]]*\])\)")
        .unwrap()
        .replace_all(&e, |c: &regex::Captures| {
            if let Some(v) = str_comp(&c[2]) {
                return match &c[1] {
                    "len" => format!("(({v}).len() as i64)"),
                    f @ ("max" | "min") => format!("({v}).into_iter().{f}().unwrap()"),
                    _ => c[0].to_string(),
                };
            }
            let Some(v) = int_comp(&c[2]) else {
                return c[0].to_string();
            };
            match &c[1] {
                "len" => format!("({v}.len() as i64)"),
                "sum" => format!("{v}.iter().sum::<i64>()"),
                f => format!("{v}.into_iter().{f}().unwrap()"),
            }
        })
        .into_owned();
    // 文字列リスト: any/all(w == "x")、sum/max/min(len(w))(長さは文字数)。
    let strs = |n: &str| SLISTS.with(|l| l.borrow().contains(&n.to_string()));
    let e = rxc(r#"\b(any|all)\((\w+) (==|!=) ("[^"]*"|'[^']*') for (\w+) in (\w+)\)"#)
        .unwrap()
        .replace_all(&e, |c: &regex::Captures| {
            if c[2] != c[5] || !strs(&c[6]) {
                return c[0].to_string();
            }
            format!(
                "{}.iter().{}(|{v}| {v}.as_str() {} \"{}\")",
                &c[6],
                &c[1],
                &c[3],
                &c[4][1..c[4].len() - 1],
                v = &c[5]
            )
        })
        .into_owned();
    let e = rxc(r"\b(sum|max|min)\(len\((\w+)\) for (\w+) in (\w+)\)")
        .unwrap()
        .replace_all(&e, |c: &regex::Captures| {
            if c[2] != c[3] || !strs(&c[4]) {
                return c[0].to_string();
            }
            let tail = if &c[1] == "sum" {
                "sum::<i64>()".to_string()
            } else {
                format!("{}().unwrap()", &c[1])
            };
            format!(
                "{}.iter().map(|{v}| {v}.chars().count() as i64).{tail}",
                &c[4],
                v = &c[3]
            )
        })
        .into_owned();
    rxc(r"\b(sum|max|min)\((1|\w+(?: [*+-] \w+)?) for (\w+) in (\w+)(?: if (\w+) (==|!=|<=|>=|<|>) (-?\d+))?\)").unwrap().replace_all(&e, |c: &regex::Captures| {
        let (f, x, v, src) = (&c[1], &c[2], &c[3], &c[4]);
        let known = |w: &str| w == v || w.parse::<i64>().is_ok();
        let parts: Vec<&str> = x.split(' ').collect();
        if !ints(src) || !known(parts[0]) || parts.get(2).is_some_and(|w| !known(w)) || c.get(5).is_some_and(|m| m.as_str() != v) { return c[0].to_string(); }
        let filter = c.get(6).map(|op| { let l = if &c[5] == v { format!("**{v}") } else { c[5].replacen(&format!("({v},"), &format!("(**{v},"), 1) }; format!(".filter(|{v}| {l} {} {})", op.as_str(), &c[7]) }).unwrap_or_default();
        if f == "sum" && x == "1" { return format!("({src}.iter(){filter}.count() as i64)"); }
        let map = if x == v { String::from(".copied()") } else if x == "1" { return c[0].to_string() } else { format!(".map(|&{v}| {x})") };
        if f != "sum" { return format!("{src}.iter(){filter}{map}.{f}().unwrap()"); }
        format!("{src}.iter(){filter}{map}.sum::<i64>()")
    }).into_owned()
}

fn conv_expr(e: &str, want: T, vars: &HashMap<String, T>) -> String {
    if let Some(c) = rxc(r"^(.+?)\s+if\s+(.+?)\s+else\s+(.+)$")
        .unwrap()
        .captures(e.trim())
    {
        let cf = if rxc(r"\d\.\d|/").unwrap().is_match(&c[2]) {
            T::F
        } else {
            T::I
        };
        return format!(
            "(if {} {{ {} }} else {{ {} }})",
            conv_expr(&c[2], cf, vars),
            conv_expr(&c[1], want, vars),
            conv_expr(&c[3], want, vars)
        );
    }
    let mut s = gen_aggs(&join_lists(&dict_fix(e.trim()), vars));
    // max / min は引数が3つ以上でも順に畳む
    s = rxc(r"\b(max|min)\(([^()]*,[^()]*)\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            let ty = if want == T::F { "f64" } else { "i64" };
            let mut a = c[2].split(',').map(str::trim).filter(|x| !x.is_empty());
            let first = a.next().unwrap_or("").to_string();
            a.fold(first, |acc, x| format!("{ty}::{}({acc}, {x})", &c[1]))
        })
        .into_owned();
    // 文字列リテラルからの数値化と、整数リテラルの str()。
    s = rxc(r#"\b(int|float)\(("[^"\\]*")\)"#)
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            format!(
                "{}.trim().parse::<{}>().unwrap()",
                &c[2],
                if &c[1] == "int" { "i64" } else { "f64" }
            )
        })
        .into_owned();
    s = rxc(r"\bstr\((\d+)\)")
        .unwrap()
        .replace_all(&s, "$1.to_string()")
        .into_owned();
    s = rxc(r"\bint\(([^()]*)\)")
        .unwrap()
        .replace_all(&s, "(($1) as i64)")
        .into_owned();
    s = rxc(r"\bfloat\(([^()]*)\)")
        .unwrap()
        .replace_all(&s, "(($1) as f64)")
        .into_owned();
    s = rxc(r"math\.sqrt\(([^()]*)\)")
        .unwrap()
        .replace_all(&s, "f64::sqrt($1)")
        .into_owned();
    s = rxc(r"math\.pi\b")
        .unwrap()
        .replace_all(&s, "std::f64::consts::PI")
        .into_owned();
    s = rxc(r"\babs\(([^()]*)\)")
        .unwrap()
        .replace_all(
            &s,
            if want == T::F {
                "f64::abs($1)"
            } else {
                "i64::abs($1)"
            },
        )
        .into_owned();
    s = rxc(r"\bround\(([^(),]*)\)")
        .unwrap()
        .replace_all(&s, "((($1) as f64).round_ties_even() as i64)")
        .into_owned();
    if want != T::F {
        s = rxc(r"(-?\w+|\([^()]*\))\s*//\s*(-?\w+|\([^()]*\))")
            .unwrap()
            .replace_all(&s, "__fdiv($1, $2)")
            .into_owned();
    } else {
        // 小数の式の中の `//` は床への切り捨て
        s = rxc(r"(-?(?:[\w:.]*\([^()]*\)|[\w.]+))\s*//\s*(-?(?:[\w:.]*\([^()]*\)|[\w.]+))")
            .unwrap()
            .replace_all(&s, "f64::floor($1 / $2)")
            .into_owned();
    }
    s = s.replace("//", "/");
    s = rxc(r"\bTrue\b")
        .unwrap()
        .replace_all(&s, "true")
        .into_owned();
    s = rxc(r"\bFalse\b")
        .unwrap()
        .replace_all(&s, "false")
        .into_owned();
    s = rxc(r"\band\b").unwrap().replace_all(&s, "&&").into_owned();
    s = rxc(r"\bor\b").unwrap().replace_all(&s, "||").into_owned();
    s = rxc(r"\bnot\s+").unwrap().replace_all(&s, "!").into_owned();
    if want == T::F {
        // len(リスト) は変数の as f64 より先に退避する (退避しないと len((xs as f64)) になる)
        let mut lens: Vec<String> = vec![];
        s = Regex::new(r"\blen\(([A-Za-z_]\w*)\)")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if !LISTS.with(|l| l.borrow().iter().any(|n| n == &c[1])) {
                    return c[0].to_string();
                }
                lens.push(format!("({}.len() as f64)", &c[1]));
                format!("__len{}__", lens.len() - 1)
            })
            .into_owned();
        // 整数リテラルは小数に、整数変数は as f64 で包む
        s = rxc(r"\b(\d+)\b(\.\d)?")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if c.get(2).is_some() {
                    c[0].to_string()
                } else {
                    format!("{}.0", &c[1])
                }
            })
            .into_owned();
        s = rxc(r"\b[A-Za-z_]\w*\b")
            .unwrap()
            .replace_all(&s, |c: &regex::Captures| {
                if vars.get(&c[0]) == Some(&T::I) {
                    format!("({} as f64)", &c[0])
                } else {
                    c[0].to_string()
                }
            })
            .into_owned();
        for (i, l) in lens.iter().enumerate() {
            s = s.replace(&format!("__len{i}__"), l);
        }
    }
    s = rxc(r"(\d+\.\d+|\w+|\([^()]*\))\s*\*\*\s*(\d+\.\d+|\w+)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if want == T::F {
                format!("f64::powf({}, {} as f64)", &c[1], &c[2])
            } else {
                format!("i64::pow({}, {} as u32)", &c[1], &c[2])
            }
        })
        .into_owned();
    s = rxc(r"(-?[\w.]+|\([^()]*\))\s*%\s*(-?[\w.]+|\([^()]*\))")
        .unwrap()
        .replace_all(
            &s,
            if want == T::F {
                "__modf($1, $2)"
            } else {
                "__mod($1, $2)"
            },
        )
        .into_owned();
    let s = rxc(r"\blen\((\w+)\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if vars.get(&c[1]) == Some(&T::S) {
                format!("({}.chars().count() as i64)", &c[1])
            } else {
                c[0].to_string()
            }
        })
        .into_owned();
    let s = rxc(r"\blen\(([\w\.]+)\)")
        .unwrap()
        .replace_all(&s, "($1.len() as i64)")
        .into_owned();
    let s = rxc(r"\b([\w\.]+)\.pop\(\)")
        .unwrap()
        .replace_all(&s, "$1.pop().unwrap()")
        .into_owned();
    let s = rxc(r"\b([\w\.]+)\.pop\(([^()]+)\)")
        .unwrap()
        .replace_all(&s, "$1.remove(($2) as usize)")
        .into_owned();
    // 数値リストの count(x)(文字列の count は別の所で扱う)。
    // リスト 1 個を渡す min(xs)・max(xs)。
    let s = rxc(r"(^|[^.\w])(min|max)\((\w+)\)")
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            let n = c[3].to_string();
            let (pre, f) = (&c[1], &c[2]);
            if FLISTS.with(|l| l.borrow().contains(&n)) {
                format!("{pre}({n}.iter().copied().reduce(f64::{f}).unwrap())")
            } else if SLISTS.with(|l| l.borrow().contains(&n)) {
                format!("{pre}({n}.iter().{f}().unwrap().clone())")
            } else if LISTS.with(|l| l.borrow().contains(&n)) {
                format!("{pre}(*{n}.iter().{f}().unwrap())")
            } else {
                c[0].to_string()
            }
        })
        .into_owned();
    let s = rxc(r#"\b(\w+)\.(count|index)\(("[^"\\]*"|-?[\w.]+)\)"#)
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            let n = c[1].to_string();
            if !LISTS.with(|l| l.borrow().contains(&n)) && !SLISTS.with(|l| l.borrow().contains(&n))
            {
                return c[0].to_string();
            }
            let v = if FLISTS.with(|l| l.borrow().contains(&n)) {
                format!("(({}) as f64)", &c[3])
            } else {
                c[3].to_string()
            };
            if &c[2] == "count" {
                format!("({n}.iter().filter(|e| **e == {v}).count() as i64)")
            } else {
                format!("({n}.iter().position(|e| *e == {v}).unwrap() as i64)")
            }
        })
        .into_owned();
    // x in xs[a:b]・x not in xs[a:b](整数のみ、負も可)
    let s = rxc(r#"("[^"]*"|\b\w+)\s+(!\s*|not\s+)?in\s+(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?\]"#).unwrap().replace_all(&s, |c: &regex::Captures| {
        let n = c[3].to_string();
        if !LISTS.with(|l| l.borrow().contains(&n)) { return c[0].to_string(); }
        let lhs = if c[1].starts_with('"') { format!("{}.to_string()", &c[1]) } else if FLISTS.with(|l| l.borrow().contains(&n)) { format!("(({}) as f64)", &c[1]) } else { c[1].to_string() };
        let ops = slice_ops(&n, &c[4], &c[5]);
        format!("{}{n}.iter(){ops}.any(|e| *e == {lhs})", if c.get(2).is_some() { "!" } else { "" })
    }).into_owned();
    let s = rxc(r#"("[^"]*"|\b\w+)\s+(not\s+)?in\s+([\w\.]+)\b"#)
        .unwrap()
        .replace_all(&s, |c: &regex::Captures| {
            if LISTS.with(|l| l.borrow().contains(&c[3].to_string())) {
                let lhs = if c[1].starts_with('"') {
                    format!("{}.to_string()", &c[1])
                } else {
                    c[1].to_string()
                };
                format!(
                    "{}{}.contains(&{})",
                    if c.get(2).is_some() { "!" } else { "" },
                    &c[3],
                    lhs
                )
            } else {
                c[0].to_string()
            }
        })
        .into_owned();
    str_ops(&str_args(&list_fix(&fill_defaults(&s))), vars)
}

/// 文字列リストの結合のうち、並べ替え・逆順・スライスを先に Vec にする(添字の書き換えより前に行う)。
fn join_lists(e: &str, vars: &HashMap<String, T>) -> String {
    // sep.join(内包表記): 要素は v・str(v)・v.upper() など、条件は「v 比較 整数」まで。
    let e = rxc(r#"("[^"]*"|'[^']*'|\b\w+)\.join\(\[?(str\((\w+)\)|(\w+)(?:\.(upper|lower|strip)\(\))?) for (\w+) in (\w+)(?: if (\w+) (==|!=|<=|>=|<|>) (-?\d+))?\]?\)"#).unwrap().replace_all(e, |c: &regex::Captures| {
        let (v, src) = (&c[6], c[7].to_string());
        let strs = SLISTS.with(|l| l.borrow().contains(&src));
        let ints = !strs && LISTS.with(|l| l.borrow().contains(&src)) && !FLISTS.with(|l| l.borrow().contains(&src));
        let lit = c[1].starts_with('"') || c[1].starts_with('\'');
        let same = c.get(3).or(c.get(4)).map(|m| m.as_str()) == Some(v) && c.get(8).is_none_or(|m| m.as_str() == v);
        let map = match (c.get(3).is_some(), c.get(5).map(|m| m.as_str())) {
            (true, _) if strs || ints => "to_string()",
            (false, Some("upper")) if strs => "to_uppercase()",
            (false, Some("lower")) if strs => "to_lowercase()",
            (false, Some("strip")) if strs => "trim().to_string()",
            (false, None) if strs => "clone()",
            _ => return c[0].to_string(),
        };
        if !same || (c.get(8).is_some() && !ints) || !(lit || vars.get(&c[1]) == Some(&T::S)) { return c[0].to_string(); }
        let filter = c.get(9).map(|op| format!(".filter(|{v}| **{v} {} {})", op.as_str(), &c[10])).unwrap_or_default();
        let sep = if lit { format!("\"{}\"", &c[1][1..c[1].len() - 1]) } else { format!("&{}[..]", &c[1]) };
        format!("{src}.iter(){filter}.map(|{v}| {v}.{map}).collect::<Vec<String>>().join({sep})")
    }).into_owned();
    let e: &str = &e;
    // sep.join(sorted(ws))・join(ws[::-1])・join(ws[a:b]) は先に Vec を作る。
    rxc(r#"("[^"]*"|'[^']*'|\b\w+)\.join\((?:sorted\((\w+)\)|(\w+)\[::-1\]|(\w+)\[(-?\w*):(-?\w*)(?::([1-9]\d*))?\])\)"#).unwrap().replace_all(e, |c: &regex::Captures| {
        let src = c.get(2).or(c.get(3)).or(c.get(4)).unwrap().as_str();
        if !SLISTS.with(|l| l.borrow().contains(&src.to_string())) { return c[0].to_string(); }
        let v = if c.get(2).is_some() {
            format!("{{ let mut v = {src}.clone(); v.sort(); v }}")
        } else if c.get(3).is_some() {
            format!("{src}.iter().rev().cloned().collect::<Vec<_>>()")
        } else {
            let step = c.get(7).map(|k| format!(".step_by({})", k.as_str())).unwrap_or_default();
            format!("{src}.iter(){}{step}.cloned().collect::<Vec<_>>()", slice_ops(src, &c[5], &c[6]))
        };
        if c[1].starts_with('"') || c[1].starts_with('\'') { format!("{v}.join(\"{}\")", &c[1][1..c[1].len() - 1]) }
        else if vars.get(&c[1]) == Some(&T::S) { format!("{v}.join(&{}[..])", &c[1]) }
        else { c[0].to_string() }
    }).into_owned()
}

/// `str` 変数の添字・スライス・メソッドを Rust の形にする(位置は文字単位)。
fn str_ops(e: &str, vars: &HashMap<String, T>) -> String {
    let mut o = rxc(r#"("[^"]*"|'[^']*'|\b\w+)\.join\((\w+)\)"#)
        .unwrap()
        .replace_all(e, |c: &regex::Captures| {
            let lit = c[1].starts_with('"') || c[1].starts_with('\'');
            if !SLISTS.with(|l| l.borrow().contains(&c[2].to_string()))
                || !(lit || vars.get(&c[1]) == Some(&T::S))
            {
                c[0].to_string()
            } else if lit {
                format!("{}.join(\"{}\")", &c[2], &c[1][1..c[1].len() - 1])
            } else {
                format!("{}.join(&{}[..])", &c[2], &c[1])
            }
        })
        .into_owned();
    for (n, _) in vars.iter().filter(|(_, t)| **t == T::S) {
        let n = regex::escape(n);
        let rev = rxc(&format!(r"(^|[^.\w]){n}\[\s*:\s*:\s*-1\s*\]")).unwrap();
        o = rev
            .replace_all(
                &o,
                format!("${{1}}{n}.chars().rev().collect::<String>()").as_str(),
            )
            .into_owned();
        let slice = rxc(&format!(r"(^|[^.\w]){n}\[([^\[\]:]*):([^\[\]:]*)\]")).unwrap();
        o = slice
            .replace_all(&o, |c: &regex::Captures| {
                let b = |x: &str| {
                    if x.trim().is_empty() {
                        "None".to_string()
                    } else {
                        format!("Some({})", x.trim())
                    }
                };
                format!("{}__sslice(&{n}, {}, {})", &c[1], b(&c[2]), b(&c[3]))
            })
            .into_owned();
        let at = rxc(&format!(r"(^|[^.\w&]){n}\[([^\[\]:]+)\]")).unwrap();
        o = at
            .replace_all(&o, format!("${{1}}__sat(&{n}, $2)").as_str())
            .into_owned();
        for (from, to) in [
            ("upper()", "to_uppercase()"),
            ("lower()", "to_lowercase()"),
            ("strip()", "trim().to_string()"),
            ("lstrip()", "trim_start().to_string()"),
            ("rstrip()", "trim_end().to_string()"),
            ("startswith(", "starts_with("),
            ("endswith(", "ends_with("),
        ] {
            let re = rxc(&format!(r"(^|[^.\w]){n}\.{}", regex::escape(from))).unwrap();
            o = re
                .replace_all(&o, format!("${{1}}{n}.{to}").as_str())
                .into_owned();
        }
        let find = rxc(&format!(r#"(^|[^.\w]){n}\.find\(("[^"]*"|\w+)\)"#)).unwrap();
        o = find
            .replace_all(&o, format!("${{1}}__sfind(&{n}, &$2)").as_str())
            .into_owned();
    }
    for (n, _) in vars.iter().filter(|(_, t)| **t == T::S) {
        let n = regex::escape(n);
        let cnt = rxc(&format!(r#"(^|[^.\w]){n}\.count\(("[^"]*"|\w+)\)"#)).unwrap();
        o = cnt
            .replace_all(
                &o,
                format!("${{1}}({n}.matches(&$2[..]).count() as i64)").as_str(),
            )
            .into_owned();
        for (m, f) in [
            ("isdigit", "__isdigit"),
            ("isalpha", "__isalpha"),
            ("title", "__title"),
            ("isupper", "__isupper"),
            ("islower", "__islower"),
            ("swapcase", "__swapcase"),
        ] {
            let re = rxc(&format!(r"(^|[^.\w]){n}\.{m}\(\)")).unwrap();
            o = re
                .replace_all(&o, format!("${{1}}{f}(&{n})").as_str())
                .into_owned();
        }
        let rfind = rxc(&format!(r#"(^|[^.\w]){n}\.rfind\(("[^"]*"|\w+)\)"#)).unwrap();
        o = rfind
            .replace_all(&o, format!("${{1}}__srfind(&{n}, &$2)").as_str())
            .into_owned();
        let zfill = rxc(&format!(r"(^|[^.\w]){n}\.zfill\((\w+)\)")).unwrap();
        o = zfill
            .replace_all(&o, format!("${{1}}__zfill(&{n}, $2)").as_str())
            .into_owned();
        let times = rxc(&format!(r"(^|[^.\w*]\s*){n}\s*\*\s*(\d+)\b")).unwrap();
        o = times
            .replace_all(&o, format!("${{1}}{n}.repeat($2)").as_str())
            .into_owned();
        let has = rxc(&format!(r#"("[^"]*"|\b\w+)\s+(!\s*|not\s+)?in\s+{n}\b"#)).unwrap();
        o = has
            .replace_all(&o, |c: &regex::Captures| {
                format!(
                    "{}{n}.contains(&{}[..])",
                    if c.get(2).is_some() { "!" } else { "" },
                    &c[1]
                )
            })
            .into_owned();
        let int = rxc(&format!(r"\(\({n}\) as i64\)")).unwrap();
        o = int
            .replace_all(&o, format!("{n}.trim().parse::<i64>().unwrap()").as_str())
            .into_owned();
    }
    // `s[0] * 3`・`s[1:3] * 2` は繰り返し
    o = rxc(r"(__(?:sat|sslice)\((?:[^()]|\([^()]*\))*\))\s*\*\s*(\d+)\b")
        .unwrap()
        .replace_all(&o, "$1.repeat($2)")
        .into_owned();
    let chain = rxc(r"((?:to_string|to_uppercase|to_lowercase)\(\)|\.replace\([^()]*\))\.(upper\(\)|lower\(\)|strip\(\)|startswith\(|endswith\()").unwrap();
    loop {
        let next = chain
            .replace_all(&o, |c: &regex::Captures| {
                let to = match &c[2] {
                    "upper()" => "to_uppercase()",
                    "lower()" => "to_lowercase()",
                    "strip()" => "trim().to_string()",
                    "startswith(" => "starts_with(",
                    _ => "ends_with(",
                };
                format!("{}.{to}", &c[1])
            })
            .into_owned();
        if next == o {
            break;
        }
        o = next;
    }
    o
}

/// 文字列の真偽値の式(`x in s`・`s.isdigit()`)かどうか。
fn is_str_bool(e: &str, vars: &HashMap<String, T>) -> bool {
    let e = e.trim();
    let s = |n: &str| vars.get(n) == Some(&T::S);
    rxc(r"^(\w+)\.(isdigit|isalpha|isupper|islower)\(\)$")
        .unwrap()
        .captures(e)
        .is_some_and(|c| s(&c[1]))
        || rxc(r#"^("[^"]*"|\w+)\s+(not\s+)?in\s+(\w+)$"#)
            .unwrap()
            .captures(e)
            .is_some_and(|c| s(&c[3]))
}

/// 添字・スライス・文字列を返すメソッドの式かどうか。
fn is_str_op(e: &str, vars: &HashMap<String, T>) -> bool {
    if rxc(r#"^("[^"]*"|'[^']*')\.join\(\[?[^\[\]]* for \w+ in \w+[^\[\]]*\]?\)$"#)
        .unwrap()
        .is_match(e.trim())
    {
        return true;
    }
    if rxc(r"^(\w+)\[[^\[\]]*\]\s*\*\s*\d+$")
        .unwrap()
        .captures(e.trim())
        .is_some_and(|c| vars.get(&c[1]) == Some(&T::S))
    {
        return true;
    }
    if rxc(r#"^("[^"]*"|'[^']*')\.join\((\w+|sorted\(\w+\)|\w+\[[^\[\]]*\])\)$"#)
        .unwrap()
        .is_match(e.trim())
    {
        return true;
    }
    if rxc(r"^(\w+)\.join\((?:\w+|sorted\(\w+\)|\w+\[[^\[\]]*\])\)$")
        .unwrap()
        .captures(e.trim())
        .is_some_and(|c| vars.get(&c[1]) == Some(&T::S))
    {
        return true;
    }
    rxc(r"^(\w+)(\[[^\[\]]*\]|\.(upper|lower|strip|lstrip|rstrip|title|swapcase)\(\)|\.replace\([^()]*\)|\.zfill\(\w+\))+$|^(\w+)\s*\*\s*\d+$")
        .unwrap()
        .captures(e.trim())
        .and_then(|c| c.get(1).or_else(|| c.get(3)))
        .is_some_and(|m| vars.get(m.as_str()) == Some(&T::S))
}

#[cfg(test)]
mod str_op_tests {
    use super::*;

    #[test]
    fn repeat_without_suffix_does_not_panic() {
        let mut vars = HashMap::new();
        vars.insert("s".to_string(), T::S);
        assert!(is_str_op("s * 3", &vars));
        assert!(!is_str_op("n * 3600", &vars));
    }
}

fn split_args(s: &str) -> Vec<String> {
    let (mut v, mut cur, mut d) = (vec![], String::new(), 0i32);
    let mut q = ' ';
    for ch in s.chars() {
        if q != ' ' {
            cur.push(ch);
            if ch == q {
                q = ' ';
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                q = ch;
                cur.push(ch);
            }
            '(' | '[' => {
                d += 1;
                cur.push(ch);
            }
            ')' | ']' => {
                d -= 1;
                cur.push(ch);
            }
            ',' if d == 0 => {
                v.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

/// `x.upper()` や文字列リテラルだけを返す関数の呼び出しは、文字列の引数とみなす
fn is_str_call(a: &str, src: &str) -> bool {
    if Regex::new(
        r"\.(upper|lower|strip|lstrip|rstrip|title|capitalize|replace|join|format)\([^()]*\)$",
    )
    .unwrap()
    .is_match(a)
    {
        return true;
    }
    let Some(c) = Regex::new(r"^(\w+)\(.*\)$").unwrap().captures(a) else {
        return false;
    };
    if &c[1] == "str" {
        return true;
    }
    let def = Regex::new(&format!(
        r"^([ \t]*)def[ \t]+{}[ \t]*\(",
        regex::escape(&c[1])
    ))
    .unwrap();
    let mut ind: Option<usize> = None;
    let mut rets = vec![];
    for l in src.lines() {
        if def.is_match(l) {
            ind = Some(indent_of(l));
            continue;
        }
        let Some(i) = ind else { continue };
        if !l.trim().is_empty() && indent_of(l) <= i {
            break;
        }
        if let Some(r) = l.trim().strip_prefix("return ") {
            rets.push(r.trim());
        }
    }
    !rets.is_empty()
        && rets.iter().all(|r| {
            r.len() >= 2
                && ((r.starts_with('"') && r.ends_with('"'))
                    || (r.starts_with('\'') && r.ends_with('\'')))
        })
}

fn indent_of(l: &str) -> usize {
    l.len() - l.trim_start().len()
}

thread_local! { static FFIELDS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }

thread_local! { static RTUPLE: std::cell::RefCell<HashMap<String, Vec<T>>> = std::cell::RefCell::new(HashMap::new()); }

/// `return a, b` / `return (a, b)` の要素。タプルでなければ None。
fn tuple_parts(r: &str) -> Option<Vec<String>> {
    let r = r.trim();
    let mut parts = split_args(r);
    if parts.len() == 1 && r.starts_with('(') && r.ends_with(')') {
        parts = split_args(&r[1..r.len() - 1]);
    }
    let parts: Vec<String> = parts
        .iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    (parts.len() > 1).then_some(parts)
}

thread_local! { static BPARAMS: std::cell::RefCell<HashMap<String, Vec<bool>>> = std::cell::RefCell::new(HashMap::new()); }

fn is_bparam(f: &str, k: usize) -> bool {
    BPARAMS.with(|m| {
        m.borrow()
            .get(f)
            .and_then(|v| v.get(k).copied())
            .unwrap_or(false)
    })
}

thread_local! { static FPARAMS: std::cell::RefCell<HashMap<String, Vec<bool>>> = std::cell::RefCell::new(HashMap::new()); }

fn is_fparam(f: &str, k: usize) -> bool {
    FPARAMS.with(|m| {
        m.borrow()
            .get(f)
            .and_then(|v| v.get(k).copied())
            .unwrap_or(false)
    })
}

thread_local! { static SPARAMS: std::cell::RefCell<HashMap<String, Vec<bool>>> = std::cell::RefCell::new(HashMap::new()); }

fn is_sparam(f: &str, k: usize) -> bool {
    SPARAMS.with(|m| {
        m.borrow()
            .get(f)
            .and_then(|v| v.get(k).copied())
            .unwrap_or(false)
    })
}

/// `str` 注釈の引数へは String を渡す(リテラルは `.to_string()`、変数は `.clone()`)。
fn str_args(s: &str) -> String {
    let names: Vec<String> = SPARAMS.with(|m| {
        m.borrow()
            .iter()
            .filter(|(_, v)| v.contains(&true))
            .map(|(k, _)| k.clone())
            .collect()
    });
    if names.is_empty() {
        return s.to_string();
    }
    let call = rxc(r"^(\w+)\(").unwrap();
    let mut out = String::new();
    let mut i = 0;
    let mut quote: Option<char> = None;
    let mut prev = ' ';
    while i < s.len() {
        let ch = s[i..].chars().next().unwrap();
        if let Some(q) = quote {
            if ch == q && prev != '\\' {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if !(prev.is_alphanumeric() || prev == '_') {
            if let Some(c) = call.captures(&s[i..]) {
                let n = c[1].to_string();
                let open = i + n.len();
                if let (true, Some(close)) = (names.contains(&n), matching_paren(s, open)) {
                    let args: Vec<String> = split_args(&s[open + 1..close])
                        .into_iter()
                        .enumerate()
                        .map(|(k, x)| str_arg(&n, k, x.trim()))
                        .collect();
                    out.push_str(&format!("{n}({})", args.join(", ")));
                    i = close + 1;
                    prev = ')';
                    continue;
                }
            }
        }
        out.push(ch);
        prev = if prev == '\\' && ch == '\\' { ' ' } else { ch };
        i += ch.len_utf8();
    }
    out
}

fn str_arg(n: &str, k: usize, x: &str) -> String {
    let x = str_args(x);
    let lit_len = Regex::new(r#"\blen\(("[^"\\]*"|'[^'\\]*')\)"#).unwrap();
    let x = lit_len
        .replace_all(&x, |c: &regex::Captures| {
            format!("{}_i64", c[1].chars().count() - 2)
        })
        .into_owned();
    if !is_sparam(n, k) {
        x
    } else if x.len() >= 2
        && ((x.starts_with('"') && x.ends_with('"')) || (x.starts_with('\'') && x.ends_with('\'')))
    {
        format!("\"{}\".to_string()", &x[1..x.len() - 1])
    } else if !x.is_empty() && x.chars().all(|ch| ch.is_alphanumeric() || ch == '_') {
        format!("{x}.clone()")
    } else {
        x
    }
}

/// Byte index of the ')' closing the '(' at `open`, skipping string literals.
fn matching_paren(s: &str, open: usize) -> Option<usize> {
    let (mut depth, mut quote, mut escaped) = (0usize, None, false);
    for (i, ch) in s[open..].char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
        } else {
            match ch {
                '"' | '\'' => quote = Some(ch),
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(open + i);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// def 行の型注釈(`a: int`、`-> int`)を外し、利用者の `main` は Rust の main と重ならないよう `py_main` にする。
fn strip_hints(src: &str) -> String {
    // `float` 注釈の引数の位置を先に覚える(self は数えない)
    FPARAMS.with(|m| m.borrow_mut().clear());
    BPARAMS.with(|m| m.borrow_mut().clear());
    RTUPLE.with(|m| m.borrow_mut().clear());
    SPARAMS.with(|m| m.borrow_mut().clear());
    for c in rxc(r"(?m)^[ \t]*def[ \t]+(\w+)[ \t]*\(([^()\n]*)\)")
        .unwrap()
        .captures_iter(src)
    {
        let fl: Vec<bool> = c[2]
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty() && *p != "self")
            .map(|p| {
                p.split_once(':')
                    .is_some_and(|(_, t)| t.split('=').next().unwrap_or("").trim() == "float")
            })
            .collect();
        let sl: Vec<bool> = c[2]
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty() && *p != "self")
            .map(|p| {
                p.split_once(':')
                    .is_some_and(|(_, t)| t.split('=').next().unwrap_or("").trim() == "str")
            })
            .collect();
        if &c[1] == "__init__" {
            let names: Vec<&str> = c[2]
                .split(',')
                .map(|p| p.split([':', '=']).next().unwrap_or("").trim())
                .filter(|p| !p.is_empty() && *p != "self")
                .collect();
            SPARAMS.with(|m| {
                m.borrow_mut()
                    .insert(format!("__init__:{}", names.join(",")), sl.clone())
            });
        }
        SPARAMS.with(|m| m.borrow_mut().insert(c[1].to_string(), sl));
        FPARAMS.with(|m| m.borrow_mut().insert(c[1].to_string(), fl));
    }
    // 注釈のない関数引数も、文字列の既定値があるか呼び出し側で文字列リテラルを渡していれば str とみなす
    let is_quoted = |a: &str| {
        a.len() >= 2
            && ((a.starts_with('"') && a.ends_with('"'))
                || (a.starts_with('\'') && a.ends_with('\'')))
    };
    for c in Regex::new(r"(?m)^[ \t]*def[ \t]+(\w+)[ \t]*\(([^()\n]*)\)")
        .unwrap()
        .captures_iter(src)
    {
        let fname = c[1].to_string();
        if fname == "__init__" {
            continue;
        }
        let params: Vec<(&str, Option<&str>)> = c[2]
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty() && *p != "self")
            .map(|p| match p.split_once('=') {
                Some((n, d)) => (n.trim(), Some(d.trim())),
                None => (p, None),
            })
            .collect();
        let mut found: Vec<bool> = params
            .iter()
            .map(|(n, d)| !n.contains(':') && d.is_some_and(is_quoted))
            .collect();
        let call = Regex::new(&format!(r"(?m)(?:^|[^.\w]){}\(", regex::escape(&fname))).unwrap();
        for cm in call.find_iter(src) {
            let line = src[cm.end()..].lines().next().unwrap_or("");
            let Some(end) = matching_paren(&src[..cm.end() + line.len()], cm.end() - 1) else {
                continue;
            };
            for (k, a) in split_args(&src[cm.end()..end]).iter().enumerate() {
                let (k, a) = match a.split_once('=') {
                    Some((n, v)) if params.iter().any(|(p, _)| *p == n.trim()) => (
                        params.iter().position(|(p, _)| *p == n.trim()).unwrap_or(k),
                        v.trim(),
                    ),
                    _ => (k, a.trim()),
                };
                if k < found.len()
                    && !params[k].0.contains(':')
                    && (is_quoted(a) || is_str_call(a, src))
                {
                    found[k] = true;
                }
            }
        }
        SPARAMS.with(|m| {
            let mut m = m.borrow_mut();
            let v = m.entry(fname.clone()).or_default();
            v.resize(v.len().max(found.len()), false);
            for (k, f) in found.iter().enumerate() {
                v[k] |= *f;
            }
        });
    }
    // 注釈がなくても、`Class("文字列")` の呼び出しで文字列リテラルを渡している `__init__` の引数は str とみなす
    {
        let (clsr, initr) = (
            rxc(r"^class\s+(\w+)").unwrap(),
            rxc(r"^\s+def\s+__init__\s*\(([^()]*)\)").unwrap(),
        );
        let mut cur = String::new();
        let mut inits: Vec<(String, Vec<String>)> = vec![];
        for l in src.lines() {
            if let Some(c) = clsr.captures(l) {
                cur = c[1].to_string();
            }
            if let Some(c) = initr.captures(l) {
                let names: Vec<String> = c[1]
                    .split(',')
                    .map(|p| p.split([':', '=']).next().unwrap_or("").trim().to_string())
                    .filter(|p| !p.is_empty() && p != "self")
                    .collect();
                inits.push((cur.clone(), names));
            }
        }
        for (cn, names) in inits {
            let key = format!("__init__:{}", names.join(","));
            for c in rxc(&format!(r"\b{}\(([^()]*)\)", regex::escape(&cn)))
                .unwrap()
                .captures_iter(src)
            {
                for (k, a) in split_args(&c[1]).iter().enumerate() {
                    let a = a.trim();
                    let quoted = a.len() >= 2
                        && ((a.starts_with('"') && a.ends_with('"'))
                            || (a.starts_with('\'') && a.ends_with('\'')));
                    let is_float_lit = rxc(r"^-?\d+\.\d*$|^-?\.\d+$").unwrap().is_match(a);
                    if a == "True" || a == "False" {
                        BPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(key.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                    if is_float_lit {
                        FPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(key.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                    if quoted {
                        SPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(key.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                }
            }
        }
    }
    // `super().__init__(name, 4)` へ str の引数をそのまま渡しているときは、親の `__init__` の対応する引数も str とみなす
    {
        let parents: Vec<(String, String)> = rxc(r"(?m)^class\s+(\w+)\s*\(\s*(\w+)\s*\)")
            .unwrap()
            .captures_iter(src)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect();
        let init_names = |cn: &str| -> Option<Vec<String>> {
            let mut cur = String::new();
            for l in src.lines() {
                if let Some(c) = rxc(r"^class\s+(\w+)").unwrap().captures(l) {
                    cur = c[1].to_string();
                }
                if cur == cn {
                    if let Some(c) = rxc(r"^\s+def\s+__init__\s*\(([^()]*)\)")
                        .unwrap()
                        .captures(l)
                    {
                        return Some(
                            c[1].split(',')
                                .map(|p| {
                                    p.split([':', '=']).next().unwrap_or("").trim().to_string()
                                })
                                .filter(|p| !p.is_empty() && p != "self")
                                .collect(),
                        );
                    }
                }
            }
            None
        };
        for (child, parent) in parents {
            let (Some(cn), Some(pn)) = (init_names(&child), init_names(&parent)) else {
                continue;
            };
            let (ck, pk) = (
                format!("__init__:{}", cn.join(",")),
                format!("__init__:{}", pn.join(",")),
            );
            let mut in_child = false;
            for l in src.lines() {
                if let Some(c) = rxc(r"^class\s+(\w+)").unwrap().captures(l) {
                    in_child = c[1] == child;
                }
                let Some(s) = rxc(r"super\(\)\.__init__\((.*)\)")
                    .unwrap()
                    .captures(l)
                    .filter(|_| in_child)
                else {
                    continue;
                };
                for (k, a) in split_args(&s[1]).iter().enumerate() {
                    let at = a.trim();
                    let quoted = at.len() >= 2
                        && ((at.starts_with('"') && at.ends_with('"'))
                            || (at.starts_with('\'') && at.ends_with('\'')));
                    let ci = cn.iter().position(|n| n == at);
                    let flit = rxc(r"^-?\d+\.\d*$|^-?\.\d+$").unwrap().is_match(at);
                    let blit = at == "True" || at == "False";
                    if ci.is_none() && !quoted && !flit && !blit {
                        continue;
                    }
                    let is_s = quoted
                        || SPARAMS.with(|m| {
                            m.borrow()
                                .get(&ck)
                                .and_then(|v| v.get(ci.unwrap_or(0)).copied())
                                .unwrap_or(false)
                        });
                    let is_f = rxc(r"^-?\d+\.\d*$|^-?\.\d+$").unwrap().is_match(at)
                        || ci.is_some_and(|ci| {
                            FPARAMS.with(|m| {
                                m.borrow()
                                    .get(&ck)
                                    .and_then(|v| v.get(ci).copied())
                                    .unwrap_or(false)
                            })
                        });
                    let is_b = blit
                        || ci.is_some_and(|ci| {
                            BPARAMS.with(|m| {
                                m.borrow()
                                    .get(&ck)
                                    .and_then(|v| v.get(ci).copied())
                                    .unwrap_or(false)
                            })
                        });
                    if is_b {
                        BPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(pk.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                    if is_f {
                        FPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(pk.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                    if is_s {
                        SPARAMS.with(|m| {
                            let mut m = m.borrow_mut();
                            let v = m.entry(pk.clone()).or_default();
                            if v.len() <= k {
                                v.resize(k + 1, false);
                            }
                            v[k] = true;
                        });
                    }
                }
            }
        }
    }
    // 小数の引数・小数リテラルを入れているクラスのフィールド名(`self.x` を小数として扱う)
    FFIELDS.with(|f| f.borrow_mut().clear());
    {
        let (clsr, initr, asg) = (
            rxc(r"^class\s+(\w+)").unwrap(),
            rxc(r"^(\s+)def\s+__init__\s*\(([^()]*)\)").unwrap(),
            rxc(r"^\s+self\.(\w+)\s*=\s*(.+?)\s*$").unwrap(),
        );
        let mut names: Vec<String> = vec![];
        let mut key = String::new();
        let mut in_init = false;
        for l in src.lines() {
            if clsr.is_match(l) {
                in_init = false;
            }
            if let Some(c) = initr.captures(l) {
                names = c[2]
                    .split(',')
                    .map(|p| p.split([':', '=']).next().unwrap_or("").trim().to_string())
                    .filter(|p| !p.is_empty() && p != "self")
                    .collect();
                key = format!("__init__:{}", names.join(","));
                in_init = true;
                continue;
            }
            if in_init {
                if let Some(a) = asg.captures(l) {
                    let e = a[2].trim();
                    let lit = rxc(r"^-?\d+\.\d*$|^-?\.\d+$").unwrap().is_match(e);
                    let par = names.iter().position(|n| n == e).is_some_and(|k| {
                        FPARAMS.with(|m| {
                            m.borrow()
                                .get(&key)
                                .and_then(|v| v.get(k).copied())
                                .unwrap_or(false)
                        })
                    });
                    if lit || par {
                        FFIELDS.with(|f| f.borrow_mut().push(a[1].to_string()));
                    }
                }
            }
        }
    }
    let def =
        rxc(r"(?m)^([ \t]*def[ \t]+\w+[ \t]*\()([^()\n]*)\)[ \t]*(?:->[^:\n]+)?:[ \t]*$").unwrap();
    let hint = rxc(r"^(\s*\w+)\s*:[^=]+?(\s*=.*)?$").unwrap();
    let mut out = def
        .replace_all(src, |c: &regex::Captures| {
            let ps: Vec<String> = c[2]
                .split(',')
                .map(|p| hint.replace(p.trim(), "$1$2").into_owned())
                .filter(|p| !p.is_empty())
                .collect();
            format!("{}{}):", &c[1], ps.join(", "))
        })
        .into_owned();
    if rxc(r"(?m)^def[ \t]+main[ \t]*\(").unwrap().is_match(&out) {
        out = rxc(r"(?m)^([ \t]*(?:def[ \t]+)?)main\(")
            .unwrap()
            .replace_all(&out, "${1}py_main(")
            .into_owned();
    }
    out
}

/// 単引用符の文字列リテラル `'abc'` を二重引用符 `"abc"` にそろえる(コメント・三連引用符・二重引用符の中は触らない)。
fn single_to_double(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let cs: Vec<char> = line.chars().collect();
        let mut i = 0;
        let mut in_d = false;
        while i < cs.len() {
            let c = cs[i];
            if in_d {
                out.push(c);
                if c == '\\' && i + 1 < cs.len() {
                    out.push(cs[i + 1]);
                    i += 2;
                    continue;
                }
                if c == '"' {
                    in_d = false;
                }
                i += 1;
                continue;
            }
            if c == '#' {
                out.extend(&cs[i..]);
                break;
            }
            if c == '"' {
                in_d = true;
                out.push(c);
                i += 1;
                continue;
            }
            if c == '\'' {
                if i + 2 < cs.len() && cs[i + 1] == '\'' && cs[i + 2] == '\'' {
                    out.extend(&cs[i..]);
                    break;
                }
                // 対応する閉じ引用符を探す
                let mut j = i + 1;
                let mut body = String::new();
                let mut closed = false;
                while j < cs.len() {
                    if cs[j] == '\\' && j + 1 < cs.len() {
                        body.push(cs[j]);
                        body.push(cs[j + 1]);
                        j += 2;
                        continue;
                    }
                    if cs[j] == '\'' {
                        closed = true;
                        break;
                    }
                    if cs[j] == '"' {
                        body.push_str("\\\"");
                    } else {
                        body.push(cs[j]);
                    }
                    j += 1;
                }
                if closed {
                    out.push('"');
                    out.push_str(&body);
                    out.push('"');
                    i = j + 1;
                    continue;
                }
            }
            out.push(c);
            i += 1;
        }
        out.push('\n');
    }
    out
}

/// `super().__init__(a, b)` を、親の `__init__` の本体(引数を実引数で置き換えたもの)に展開する。
fn inline_super_init(indent: &str, args: &str, parent_init: &[String]) -> Vec<String> {
    let Some(defl) = parent_init.first() else {
        return vec![];
    };
    let Some(pc) = rxc(r"def\s+__init__\s*\(([^)]*)\)").unwrap().captures(defl) else {
        return vec![];
    };
    let params: Vec<String> = pc[1]
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty() && x != "self")
        .collect();
    let actual: Vec<String> = args
        .split(',')
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let mut out = vec![];
    for l in &parent_init[1..] {
        if l.trim().is_empty() || l.trim() == "pass" {
            continue;
        }
        let mut s = l.trim_start().to_string();
        for (k, p) in params.iter().enumerate() {
            let Some(a) = actual.get(k) else { continue };
            s = rxc(&format!(r"(^|[^\w.]){}\b", regex::escape(p)))
                .unwrap()
                .replace_all(&s, |m: &regex::Captures| format!("{}{}", &m[1], a))
                .into_owned();
        }
        out.push(format!("{indent}{s}"));
    }
    out
}

/// 単一継承 `class C(P):` は、C に無い P のメソッドを C に書き写して平らにする(`super()` は未対応のまま)。
fn flatten_inheritance(src: &str) -> String {
    let cls = rxc(r"^class\s+(\w+)\s*(?:\(\s*(\w+)\s*\))?\s*:\s*$").unwrap();
    let def = rxc(r"^\s+def\s+(\w+)\s*\(").unwrap();
    // クラスごとのメソッド(名前, 行)
    let mut methods: HashMap<String, Vec<(String, Vec<String>)>> = HashMap::new();
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<String> = vec![];
    let mut i = 0;
    while i < lines.len() {
        let Some(c) = cls.captures(lines[i]) else {
            out.push(lines[i].to_string());
            i += 1;
            continue;
        };
        let mut j = i + 1;
        while j < lines.len() && (lines[j].trim().is_empty() || indent_of(lines[j]) > 0) {
            j += 1;
        }
        let body = &lines[i + 1..j];
        let step = body
            .iter()
            .find(|l| !l.trim().is_empty())
            .map(|l| indent_of(l))
            .unwrap_or(4);
        let mut own: Vec<(String, Vec<String>)> = vec![];
        for l in body {
            match def.captures(l).filter(|_| indent_of(l) == step) {
                Some(d) => own.push((d[1].to_string(), vec![l.to_string()])),
                None => {
                    if let Some(last) = own.last_mut() {
                        last.1.push(l.to_string())
                    }
                }
            }
        }
        let parent = c.get(2).and_then(|p| methods.get(p.as_str())).cloned();
        match parent {
            Some(inherited) => {
                out.push(format!("class {}:", &c[1]));
                for (n, m) in inherited {
                    if !own.iter().any(|o| o.0 == n) {
                        out.extend(m.iter().cloned());
                        own.push((n, m));
                    }
                }
                let parent_init = c
                    .get(2)
                    .and_then(|p| methods.get(p.as_str()))
                    .and_then(|ms| ms.iter().find(|m| m.0 == "__init__"))
                    .map(|m| m.1.clone());
                let superre = rxc(r"^(\s*)super\(\)\.__init__\((.*)\)\s*$").unwrap();
                let supm = rxc(r"super\(\)\.(\w+)\(").unwrap();
                let mut used: Vec<String> = vec![];
                for l in body.iter() {
                    for m in supm.captures_iter(l) {
                        if &m[1] != "__init__" && !used.contains(&m[1].to_string()) {
                            used.push(m[1].to_string());
                        }
                    }
                }
                for l in body.iter().filter(|l| l.trim() != "pass") {
                    match (superre.captures(l), &parent_init) {
                        (Some(s), Some(pi)) => out.extend(inline_super_init(&s[1], &s[2], pi)),
                        _ => out.push(
                            supm.replace_all(l, |m: &regex::Captures| {
                                if &m[1] == "__init__" {
                                    m[0].to_string()
                                } else {
                                    format!("self.__sup_{}(", &m[1])
                                }
                            })
                            .into_owned(),
                        ),
                    }
                }
                // `super().m()` が呼ぶ親のメソッドは、別名 `__sup_m` で子に書き写す
                if let Some(pm) = c.get(2).and_then(|p| methods.get(p.as_str())) {
                    for u in &used {
                        if let Some((_, lines_m)) = pm.iter().find(|m| &m.0 == u) {
                            for (k, l) in lines_m.iter().enumerate() {
                                out.push(if k == 0 {
                                    l.replacen(&format!("def {u}("), &format!("def __sup_{u}("), 1)
                                } else {
                                    l.clone()
                                });
                            }
                        }
                    }
                }
            }
            None => out.extend(lines[i..j].iter().map(|l| l.to_string())),
        }
        methods.insert(c[1].to_string(), own);
        i = j;
    }
    out.join("\n")
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let src_owned = escape_kw(&flatten_inheritance(&single_to_double(&strip_hints(src))));
    let lines: Vec<&str> = src_owned.lines().collect();
    for c in [
        &LISTS, &FLISTS, &SLISTS, &DICTS, &OBJS, &NORET, &RETLIST, &LPARAMS, &SETS, &TUPLES,
    ] {
        c.with(|v| v.borrow_mut().clear());
    }
    TRIES.with(|v| v.borrow_mut().clear());
    LISTPARAMS.with(|m| m.borrow_mut().clear());
    let mut fns: HashMap<String, T> = HashMap::new();
    // 先に関数の戻り値型を決める(本体の最初の return から推定、引数は i64 とみなす)
    let def = rxc(r"^\s*def\s+(\w+)\s*\(([^)]*)\)\s*:\s*$").unwrap();
    for (i, l) in lines.iter().enumerate() {
        if let Some(c) = def.captures(l) {
            let mut vars = HashMap::new();
            let mut dl: Vec<Option<String>> = vec![];
            let mut pn: Vec<String> = vec![];
            for p in c[2]
                .split(',')
                .map(|x| x.trim())
                .filter(|x| !x.is_empty() && *x != "self")
            {
                let (nm, d) = match p.split_once('=') {
                    Some((a, b)) => (a.trim(), Some(b.trim().to_string())),
                    None => (p, None),
                };
                pn.push(nm.to_string());
                vars.insert(
                    nm.to_string(),
                    if is_fparam(&c[1], dl.len()) {
                        T::F
                    } else if is_sparam(&c[1], dl.len()) {
                        T::S
                    } else {
                        T::I
                    },
                );
                dl.push(d);
            }
            DEFAULTS.with(|m| m.borrow_mut().insert(c[1].to_string(), dl));
            PNAMES.with(|m| m.borrow_mut().insert(c[1].to_string(), pn));
            let base = indent_of(l);
            let mut t = T::I;
            let mut has_ret = false;
            let mut lvars = vars.clone(); // タプル戻り値の型推論用（ローカル変数を含む）
            for l2 in &lines[i + 1..] {
                if !l2.trim().is_empty() && indent_of(l2) <= base {
                    break;
                }
                if let Some(a) = Regex::new(r"^(\w+)\s*=\s*([^=].*)$")
                    .unwrap()
                    .captures(l2.trim())
                {
                    let ty = if is_strexpr(&a[2], &lvars) {
                        T::S
                    } else if is_float(&a[2], &lvars, &fns) {
                        T::F
                    } else {
                        T::I
                    };
                    lvars.insert(a[1].to_string(), ty);
                }
                if let Some(r) = l2.trim().strip_prefix("return ") {
                    has_ret = true;
                    if let Some(parts) = tuple_parts(r) {
                        let tys = parts
                            .iter()
                            .map(|p| {
                                if is_strexpr(p, &lvars) {
                                    T::S
                                } else if is_float(p, &lvars, &fns) {
                                    T::F
                                } else {
                                    T::I
                                }
                            })
                            .collect();
                        RTUPLE.with(|m| m.borrow_mut().insert(c[1].to_string(), tys));
                        break;
                    }
                    if is_float(r, &vars, &fns) {
                        t = T::F;
                    }
                    // 三項式は条件ではなく値の側で型を決める
                    let rt = r.trim();
                    let rt = match rt.split_once(" if ") {
                        Some((v, rest)) if rest.contains(" else ") => v,
                        _ => rt,
                    };
                    if rt == "True"
                        || rt == "False"
                        || rxc(r"(==|!=|<=|>=|<|>)").unwrap().is_match(rt)
                    {
                        t = T::B;
                    }
                    if is_strexpr(r, &vars) {
                        t = T::S;
                    }
                    if let Some((v, _)) = rt.split_once('*') {
                        if vars.get(v.trim()) == Some(&T::S) {
                            t = T::S;
                        }
                    }
                    break;
                }
            }
            if !c[2].trim_start().starts_with("self") {
                let mut body = String::new();
                for l2 in &lines[i + 1..] {
                    if !l2.trim().is_empty() && indent_of(l2) <= base {
                        break;
                    }
                    body.push_str(l2);
                    body.push('\n');
                }
                let mut idx = vec![];
                for (k, p) in c[2]
                    .split(',')
                    .map(|x| x.trim().split('=').next().unwrap().trim())
                    .filter(|x| !x.is_empty())
                    .enumerate()
                {
                    let e = regex::escape(p);
                    if is_sparam(&c[1], k) {
                        continue;
                    }
                    if rxc(&format!(
                        r"len\({e}\)|\b{e}\[|for\s+\w+\s+in\s+{e}\s*:|\b{e}\.append\(|sum\({e}\)"
                    ))
                    .unwrap()
                    .is_match(&body)
                    {
                        idx.push(k);
                    }
                }
                if !idx.is_empty() {
                    LISTPARAMS.with(|m| m.borrow_mut().insert(c[1].to_string(), idx));
                }
                if let Some(r) = rxc(r"(?m)^\s*return\s+(\w+)\s*$").unwrap().captures(&body) {
                    if rxc(&format!(r"(?m)^\s*{}\s*=\s*\[", regex::escape(&r[1])))
                        .unwrap()
                        .is_match(&body)
                    {
                        RETLIST.with(|v| v.borrow_mut().push(c[1].to_string()));
                    }
                }
            }
            if !has_ret {
                NORET.with(|n| n.borrow_mut().push(c[1].to_string()));
            }
            fns.insert(c[1].to_string(), t);
        }
    }
    // クラスの先読み: 名前 -> (__init__ の引数, [(フィールド, 式)])
    let mut classes: HashMap<String, (Vec<String>, Vec<(String, String)>)> = HashMap::new();
    let clsre = rxc(r"^class\s+(\w+)\s*(\([^)]*\))?\s*:\s*$").unwrap();
    let selfasg = rxc(r"^self\.(\w+)\s*=\s*(.+)$").unwrap();
    for (i, l) in lines.iter().enumerate() {
        if let Some(c) = clsre.captures(l.trim_end()) {
            let base = indent_of(l);
            let mut params = vec![];
            let mut fields = vec![];
            let mut j = i + 1;
            while j < lines.len() {
                let l2 = lines[j];
                if !l2.trim().is_empty() && indent_of(l2) <= base {
                    break;
                }
                if let Some(d) = def.captures(l2) {
                    if &d[1] == "__init__" {
                        params = d[2]
                            .split(',')
                            .map(|x| x.trim().split('=').next().unwrap().trim().to_string())
                            .filter(|x| !x.is_empty() && x != "self")
                            .collect();
                        let (mut names, mut dflt) = (vec![], vec![]);
                        for p in d[2]
                            .split(',')
                            .map(str::trim)
                            .filter(|p| !p.is_empty() && *p != "self")
                        {
                            let (nm, dv) = match p.split_once('=') {
                                Some((a, b)) => (a.trim(), Some(b.trim().to_string())),
                                None => (p, None),
                            };
                            names.push(nm.to_string());
                            dflt.push(dv);
                        }
                        let key = format!("{}::new", &c[1]);
                        DEFAULTS.with(|m| m.borrow_mut().insert(key.clone(), dflt));
                        let ik = format!("__init__:{}", params.join(","));
                        let sl: Vec<bool> = (0..params.len()).map(|k| is_sparam(&ik, k)).collect();
                        SPARAMS.with(|m| m.borrow_mut().insert(key.clone(), sl));
                        let fl: Vec<bool> = (0..params.len()).map(|k| is_fparam(&ik, k)).collect();
                        FPARAMS.with(|m| m.borrow_mut().insert(key.clone(), fl));
                        let bl: Vec<bool> = (0..params.len()).map(|k| is_bparam(&ik, k)).collect();
                        BPARAMS.with(|m| m.borrow_mut().insert(key.clone(), bl));
                        PNAMES.with(|m| m.borrow_mut().insert(key, names));
                        let ib = indent_of(l2);
                        let mut k = j + 1;
                        while k < lines.len()
                            && (lines[k].trim().is_empty() || indent_of(lines[k]) > ib)
                        {
                            if let Some(m) = selfasg.captures(lines[k].trim()) {
                                fields.push((m[1].to_string(), m[2].trim().to_string()));
                            }
                            k += 1;
                        }
                    }
                }
                j += 1;
            }
            classes.insert(c[1].to_string(), (params, fields));
        }
    }
    // `self.items = []` のフィールドは、リストとして `self.items` の名前で扱う
    for (_, fields) in classes.values() {
        for (f, e) in fields {
            if let Some(inner) = e.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
                LISTS.with(|l| l.borrow_mut().push(format!("self.{f}")));
                if split_args(inner)
                    .iter()
                    .any(|x| rxc(r"\d\.\d").unwrap().is_match(x))
                {
                    FLISTS.with(|l| l.borrow_mut().push(format!("self.{f}")));
                }
            }
        }
    }
    let mut skip_ind: Option<usize> = None;
    let mut fn_out = String::new();
    let mut main_out = String::new();
    let mut vars: HashMap<String, T> = HashMap::new();
    let mut main_vars: HashMap<String, T> = HashMap::new();
    // スタック: (インデント, 関数か)
    let mut stack: Vec<(usize, bool)> = vec![];
    let mut ret_t = T::I;
    let ifl = rxc(r"^(if|while)\s+(.*):$").unwrap();
    let elif = rxc(r"^elif\s+(.*):$").unwrap();
    let forr = rxc(r"^for\s+(\w+)\s+in\s+range\((.*)\):$").unwrap();
    let asg = rxc(r"^([A-Za-z_]\w*)\s*(\+|-|\*|//|/|%)?=\s*(.+)$").unwrap();
    let prt = rxc(r"^print\((.*)\)$").unwrap();
    let ftype = |e: &str, v: &HashMap<String, T>| if is_float(e, v, &fns) { T::F } else { T::I };
    for l in lines.iter() {
        let t = l.trim();
        if t.is_empty() {
            continue;
        }
        let ind = indent_of(l);
        if let Some(si) = skip_ind {
            if ind > si {
                continue;
            } else {
                skip_ind = None;
            }
        }
        let is_else = t == "else:" || elif.is_match(t);
        // 現在より深い/同じインデントのブロックを閉じる
        let mut joined = false;
        while let Some(&(top, isfn)) = stack.last() {
            if ind > top {
                break;
            }
            stack.pop();
            let infn = isfn || stack.iter().any(|s| s.1);
            let pad = "    ".repeat(
                stack.iter().filter(|s| !s.1).count()
                    + if infn { 0 } else { 1 }
                    + if isfn { 0 } else { 0 },
            );
            let sink = if infn { &mut fn_out } else { &mut main_out };
            if is_else && ind == top && !isfn {
                sink.push_str(&format!("{pad}}} "));
                joined = true;
                stack.push((top, false));
                break;
            }
            if !isfn && TRIES.with(|v| v.borrow().last() == Some(&top)) {
                TRIES.with(|v| v.borrow_mut().pop());
                sink.push_str(&format!("{pad}}}));\n"));
            } else {
                sink.push_str(&format!("{pad}}}\n"));
            }
            if isfn {
                vars = main_vars.clone();
                LPARAMS.with(|l| l.borrow_mut().clear());
            }
        }
        let infn = stack.iter().any(|s| s.1);
        let depth = stack.iter().filter(|s| !s.1).count();
        if joined {
            stack.pop();
        }
        let pad = if joined {
            String::new()
        } else {
            "    ".repeat(depth + if infn { 0 } else { 1 })
        };
        let pad = if joined { pad } else { pad };
        if let Some(c) = clsre.captures(t) {
            let empty_class = (Vec::new(), Vec::new());
            // A class the pre-scan did not register (no __init__, unusual form) becomes an empty struct plus a TODO instead of a panic.
            let (ps, fields) = classes.get(&c[1]).unwrap_or(&empty_class);
            if !classes.contains_key(&c[1]) {
                fn_out.push_str(&format!(
                    "{pad}// TODO(py2rust): class {} not understood; empty struct emitted\n",
                    &c[1]
                ));
            }
            let key = format!("{}::new", &c[1]);
            let fl: Vec<String> = fields
                .iter()
                .map(|(f, e)| {
                    format!(
                        "{}: {}",
                        f,
                        if e.starts_with('"')
                            || e.starts_with('\'')
                            || ps
                                .iter()
                                .position(|p| p == e)
                                .is_some_and(|k| is_sparam(&key, k))
                        {
                            "String"
                        } else if FFIELDS.with(|ff| ff.borrow().iter().any(|x| x == f)) {
                            "f64"
                        } else if e == "True"
                            || e == "False"
                            || ps
                                .iter()
                                .position(|p| p == e)
                                .is_some_and(|k| is_bparam(&key, k))
                        {
                            "bool"
                        } else if e.starts_with('[') {
                            if FLISTS.with(|l| l.borrow().contains(&format!("self.{f}"))) {
                                "Vec<f64>"
                            } else {
                                "Vec<i64>"
                            }
                        } else {
                            "i64"
                        }
                    )
                })
                .collect();
            fn_out.push_str(&format!(
                "#[derive(Clone)]
struct {} {{ {} }}
impl {} {{
",
                &c[1],
                fl.join(", "),
                &c[1]
            ));
            stack.push((ind, true));
            continue;
        }
        if let Some(c) = def
            .captures(t)
            .filter(|c| c[2].trim_start().starts_with("self"))
        {
            let cname = stack
                .iter()
                .next_back()
                .map(|_| ())
                .and_then(|_| classes.keys().next().cloned());
            let _ = cname;
            let ps: Vec<String> = c[2]
                .split(',')
                .map(|x| x.trim())
                .filter(|x| !x.is_empty() && *x != "self")
                .map(|x| x.split('=').next().unwrap().trim().to_string())
                .collect();
            if &c[1] == "__init__" {
                // 直前の class の new を作る
                let (cn, (_, fields)) = classes
                    .iter()
                    .find(|(_, (p, _))| *p == ps)
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .unwrap();
                let _ = cn;
                let key = format!("{cn}::new");
                let plist: Vec<String> = ps
                    .iter()
                    .enumerate()
                    .map(|(k, p)| {
                        format!(
                            "{p}: {}",
                            if is_sparam(&key, k) {
                                "String"
                            } else if is_fparam(&key, k) {
                                "f64"
                            } else if is_bparam(&key, k) {
                                "bool"
                            } else {
                                "i64"
                            }
                        )
                    })
                    .collect();
                let init: Vec<String> = fields
                    .iter()
                    .map(|(f, e)| {
                        if e.starts_with('"') || e.starts_with('\'') {
                            format!("{f}: \"{}\".to_string()", &e[1..e.len() - 1])
                        } else if ps
                            .iter()
                            .position(|p| p == e)
                            .is_some_and(|k| is_sparam(&key, k))
                        {
                            format!("{f}: {e}.clone()")
                        } else if e == "True" || e == "False" {
                            format!("{f}: {}", e.to_lowercase())
                        } else if e.starts_with('[') && e.ends_with(']') {
                            let isf = FLISTS.with(|l| l.borrow().contains(&format!("self.{f}")));
                            let its: Vec<String> = split_args(&e[1..e.len() - 1])
                                .iter()
                                .map(|x| {
                                    conv_expr(x, if isf { T::F } else { T::I }, &HashMap::new())
                                })
                                .collect();
                            format!("{f}: vec![{}]", its.join(", "))
                        } else {
                            format!("{f}: {e}")
                        }
                    })
                    .collect();
                fn_out.push_str(&format!(
                    "fn new({}) -> Self {{ Self {{ {} }} }}
",
                    plist.join(", "),
                    init.join(", ")
                ));
                skip_ind = Some(ind);
                continue;
            }
            main_vars = vars.clone();
            vars.clear();
            for (k, p) in ps.iter().enumerate() {
                vars.insert(
                    p.clone(),
                    if is_fparam(&c[1], k) {
                        T::F
                    } else if is_sparam(&c[1], k) {
                        T::S
                    } else {
                        T::I
                    },
                );
            }
            ret_t = fns[&c[1]];
            let mut plist = vec!["&mut self".to_string()];
            plist.extend(ps.iter().enumerate().map(|(k, p)| {
                format!(
                    "mut {p}: {}",
                    if is_fparam(&c[1], k) {
                        "f64"
                    } else if is_sparam(&c[1], k) {
                        "String"
                    } else {
                        "i64"
                    }
                )
            }));
            let rt = if NORET.with(|n| n.borrow().iter().any(|x| x == &c[1])) {
                String::new()
            } else if let Some(tys) = RTUPLE.with(|m| m.borrow().get(&c[1]).cloned()) {
                format!(
                    " -> ({})",
                    tys.iter().map(|t| tname(*t)).collect::<Vec<_>>().join(", ")
                )
            } else {
                format!(" -> {}", tname(ret_t))
            };
            fn_out.push_str(&format!(
                "fn {}({}){} {{
",
                &c[1],
                plist.join(", "),
                rt
            ));
            stack.push((ind, true));
            continue;
        }
        if let Some(c) = def.captures(t) {
            main_vars = vars.clone();
            vars.clear();
            let lp = LISTPARAMS.with(|m| m.borrow().get(&c[1]).cloned().unwrap_or_default());
            let params: Vec<String> = c[2]
                .split(',')
                .map(|x| x.trim())
                .filter(|x| !x.is_empty())
                .enumerate()
                .map(|(k, p)| {
                    let nm = p.split('=').next().unwrap().trim();
                    let fp = is_fparam(&c[1], k);
                    let sp = is_sparam(&c[1], k);
                    vars.insert(
                        nm.to_string(),
                        if fp {
                            T::F
                        } else if sp {
                            T::S
                        } else {
                            T::I
                        },
                    );
                    if lp.contains(&k) {
                        LISTS.with(|l| l.borrow_mut().push(nm.to_string()));
                        LPARAMS.with(|l| l.borrow_mut().push(nm.to_string()));
                        format!("{nm}: &mut Vec<i64>")
                    } else {
                        format!(
                            "mut {nm}: {}",
                            if fp {
                                "f64"
                            } else if sp {
                                "String"
                            } else {
                                "i64"
                            }
                        )
                    }
                })
                .collect();
            ret_t = fns[&c[1]];
            let rts = if RETLIST.with(|v| v.borrow().iter().any(|x| x == &c[1])) {
                "Vec<i64>".to_string()
            } else if let Some(tys) = RTUPLE.with(|m| m.borrow().get(&c[1]).cloned()) {
                format!(
                    "({})",
                    tys.iter().map(|t| tname(*t)).collect::<Vec<_>>().join(", ")
                )
            } else {
                tname(ret_t).to_string()
            };
            let rts = if NORET.with(|n| n.borrow().iter().any(|x| x == &c[1])) {
                String::new()
            } else {
                format!(" -> {rts}")
            };
            fn_out.push_str(&format!("fn {}({}){} {{\n", &c[1], params.join(", "), rts));
            stack.push((ind, true));
            continue;
        }
        let sink: &mut String = if infn { &mut fn_out } else { &mut main_out };
        if t.starts_with('#') {
            sink.push_str(&format!("{pad}//{}\n", &t[1..]));
        } else if let Some(c) = ifl.captures(t) {
            sink.push_str(&format!("{pad}{} {} {{\n", &c[1], conv_expr(&c[2], ftype(&c[2], &vars), &vars)));
            stack.push((ind, false));
        } else if let Some(c) = elif.captures(t) {
            sink.push_str(&format!("{pad}else if {} {{\n", conv_expr(&c[1], ftype(&c[1], &vars), &vars)));
            stack.push((ind, false));
        } else if t == "else:" {
            sink.push_str(&format!("{pad}else {{\n"));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(\w+)\((.*)\)$").unwrap().captures(t).filter(|c| classes.contains_key(&c[2])) {
            let args: Vec<String> = split_args(&c[3]).iter().map(|x| conv_expr(x, T::I, &vars)).collect();
            OBJS.with(|o| o.borrow_mut().push(c[1].to_string()));
            let call = str_args(&fill_defaults(&format!("{}::new({})", &c[2], args.join(", "))));
            sink.push_str(&format!("{pad}let mut {} = {call};
", &c[1]));
        } else if let Some(c) = rxc(r"^(\w+\.\w+)\s*(\+|-|\*|//|/|%)?=\s*(.+)$").unwrap().captures(t).filter(|c| c[1].starts_with("self.") || OBJS.with(|o| o.borrow().contains(&c[1].split('.').next().unwrap().to_string()))) {
            let op = c.get(2).map(|m| m.as_str()).unwrap_or("");
            let o = if op == "//" { "/" } else { op };
            let rhs = c[3].trim();
            let e = if rhs.starts_with('"') { format!("\"{}\".to_string()", &rhs[1..rhs.len() - 1]) } else { fix_calls(&conv_expr(rhs, T::I, &vars), &fns) };
            sink.push_str(&format!("{pad}{} {o}= {e};
", &c[1]));
        } else if rxc(r"^(\w+)\.\w+\(.*\)$").unwrap().captures(t).filter(|c| &c[1] == "self" || OBJS.with(|o| o.borrow().iter().any(|x| x == &c[1]))).is_some() {
            sink.push_str(&format!("{pad}{};
", conv_expr(t, T::I, &vars)));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(\w+)\((.*)\)$").unwrap().captures(t).filter(|c| RETLIST.with(|v| v.borrow().iter().any(|x| x == &c[2]))) {
            LISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            let args: Vec<String> = split_args(&c[3]).iter().map(|x| conv_expr(x, T::I, &vars)).collect();
            let call = fix_calls(&format!("{}({})", &c[2], args.join(", ")), &fns);
            sink.push_str(&format!("{pad}let mut {}: Vec<i64> = {};\n", &c[1], call));
        } else if rxc(r"^(\w+)\(.*\)$").unwrap().captures(t).filter(|c| fns.contains_key(&c[1]) && &c[1] != "print").is_some() {
            sink.push_str(&format!("{pad}{};\n", fix_calls(&conv_expr(t, T::I, &vars), &fns)));
        } else if t == "try:" {
            sink.push_str(&format!("{pad}std::panic::set_hook(Box::new(|_| {{}}));\n{pad}let __r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {{\n"));
            TRIES.with(|v| v.borrow_mut().push(ind));
            stack.push((ind, false));
        } else if rxc(r"^except(\s+[\w.]+(\s+as\s+\w+)?)?:$").unwrap().is_match(t) {
            sink.push_str(&format!("{pad}if __r.is_err() {{\n"));
            stack.push((ind, false));
        } else if t == "finally:" {
            sink.push_str(&format!("{pad}{{\n"));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r#"^for\s+(\w+)\s+in\s+("[^"]*"|\w+):$"#).unwrap().captures(t).filter(|c| c[2].starts_with('"') || vars.get(&c[2]) == Some(&T::S)) {
            vars.insert(c[1].to_string(), T::S);
            sink.push_str(&format!("{pad}for {} in {}.chars().map(|c| c.to_string()) {{\n", &c[1], &c[2]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r#"^raise\s+\w+\((.*)\)$"#).unwrap().captures(t) {
            let m = c[1].trim();
            if m.is_empty() { sink.push_str(&format!("{pad}panic!(\"error\");\n")); } else { sink.push_str(&format!("{pad}panic!(\"{{}}\", {});\n", conv_str(m, &vars))); }
        } else if let Some(c) = rxc(r"^(\w+)\.append\((.*)\)$").unwrap().captures(t).filter(|c| SLISTS.with(|l| l.borrow().iter().any(|x| x == &c[1])) && (c[2].parse::<f64>().is_ok() || matches!(vars.get(&c[2]), Some(&T::I) | Some(&T::F)))) {
            // 文字列リストへの数値の追加は Rust で書けないので報告する。
            sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n"));
            rep.push(format!("{name}: 型が違う追加 / mismatched append: {}", &c[0]));
        } else if let Some(c) = rxc(r"^(\w+)\.append\((.*)\)$").unwrap().captures(t).filter(|c| SLISTS.with(|l| l.borrow().iter().any(|x| x == &c[1]))) {
            sink.push_str(&format!("{pad}{}.push({});\n", &c[1], conv_str(&c[2], &vars)));
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+(\w+):$").unwrap().captures(t).filter(|c| SLISTS.with(|l| l.borrow().iter().any(|x| x == &c[2]))) {
            vars.insert(c[1].to_string(), T::S);
            sink.push_str(&format!("{pad}for {} in {}.iter().cloned() {{\n", &c[1], &c[2]));
            stack.push((ind, false));
        } else if let Some((dst, v)) = rxc(r"^(\w+)\s*=\s*(\[.+\])$").unwrap().captures(t).and_then(|c| str_comp(&c[2]).map(|v| (c[1].to_string(), v))) {
            let kw = if SLISTS.with(|l| l.borrow().contains(&dst)) { "" } else { "let mut " };
            LISTS.with(|l| l.borrow_mut().push(dst.clone()));
            SLISTS.with(|l| l.borrow_mut().push(dst.clone()));
            sink.push_str(&format!("{pad}{kw}{dst} = {v};\n"));
        } else if let Some((v, it)) = rxc(r"^for\s+(\w+)\s+in\s+(\[.+\]):$").unwrap().captures(t).and_then(|c| str_comp(&c[2]).map(|it| (c[1].to_string(), it))) {
            vars.insert(v.clone(), T::S);
            sink.push_str(&format!("{pad}for {v} in {it} {{\n"));
            stack.push((ind, false));
        } else if let Some((v, it)) = rxc(r"^for\s+(\w+)\s+in\s+(.+):$").unwrap().captures(t).and_then(|c| int_comp(&c[2]).map(|it| (c[1].to_string(), it))) {
            vars.insert(v.clone(), T::I);
            sink.push_str(&format!("{pad}for {v} in {it} {{\n"));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r#"^(\w+)\s*=\s*\{(.*)\}$"#).unwrap().captures(t).filter(|c| c[2].trim().is_empty() || split_args(&c[2]).iter().any(|k| k.contains(':'))) {
            DICTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            let mut items = vec![];
            for kv in split_args(&c[2]) {
                if let Some((k, v)) = kv.split_once(':') {
                    let k = k.trim();
                    items.push(format!("({}.to_string(), {})", k, conv_expr(v.trim(), T::I, &vars)));
                }
            }
            sink.push_str(&format!("{pad}let mut {}: Vec<(String, i64)> = vec![{}];\n", &c[1], items.join(", ")));
        } else if let Some(c) = rxc(r#"^(\w+)\[(.+)\]\s*=\s*(.+)$"#).unwrap().captures(t).filter(|c| DICTS.with(|l| l.borrow().iter().any(|x| x == &c[1]))) {
            if c[3].starts_with('"') || c[3].starts_with('\'') || is_strexpr(&c[3], &vars) {
                // 値が整数の辞書へ文字列は入れられないので報告する。
                sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n"));
                rep.push(format!("{name}: 型が違う辞書の値 / mismatched dict value: {t}"));
            } else {
            sink.push_str(&format!("{pad}{{ let __v = {}; __dset(&mut {}, ({}).to_string(), __v); }}\n", conv_expr(&c[3], T::I, &vars), &c[1], &c[2]));
            }
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+(\w+):$").unwrap().captures(t).filter(|c| DICTS.with(|l| l.borrow().iter().any(|x| x == &c[2]))) {
            vars.insert(c[1].to_string(), T::S);
            sink.push_str(&format!("{pad}for {} in {}.iter().map(|p| p.0.clone()) {{\n", &c[1], &c[2]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r#"^(\w+)\s*=\s*(\w+(?:\.(?:strip|upper|lower)\(\))*|"[^"]*")\.split\(("[^"]*"|'[^']*'|\w+)?\)$"#).unwrap().captures(t).filter(|c| c[2].starts_with('"') || vars.get(c[2].split('.').next().unwrap()) == Some(&T::S)) {
            LISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            SLISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            let call = match c.get(3) { Some(m) if m.as_str().starts_with(['"', '\'']) => format!("split(\"{}\")", &m.as_str()[1..m.as_str().len() - 1]), Some(m) => format!("split(&{}[..])", m.as_str()), None => "split_whitespace()".to_string() };
            let src = if c[2].starts_with('"') { c[2].to_string() } else { conv_expr(&c[2], T::S, &vars) };
            let sink: &mut String = if infn { &mut fn_out } else { &mut main_out };
            sink.push_str(&format!("{pad}let mut {}: Vec<String> = {src}.{call}.map(String::from).collect();\n", &c[1]));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(\w+)\.pop\(([^()]*)\)$").unwrap().captures(t).filter(|c| SLISTS.with(|l| l.borrow().iter().any(|x| x == &c[2]))) {
            let idx = if c[3].trim().is_empty() { format!("{}.len() - 1", &c[2]) } else { format!("({}) as usize", conv_expr(&c[3], T::I, &vars)) };
            let decl = if vars.contains_key(&c[1]) { "" } else { "let mut " };
            let ty = if decl.is_empty() { "" } else { ": String" };
            vars.insert(c[1].to_string(), T::S);
            let sink: &mut String = if infn { &mut fn_out } else { &mut main_out };
            sink.push_str(&format!("{pad}{decl}{}{ty} = {}.remove({idx});\n", &c[1], &c[2]));
        } else if let Some(c) = rxc(r#"^(\w+)\s*=\s*\[\s*["'](.*)\]$"#).unwrap().captures(t) {
            LISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            SLISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            let full = format!("{}\"{}", "", t.split_once('[').unwrap().1.trim_end_matches(']'));
            let _ = full;
            let inner = t.split_once('[').unwrap().1.trim_end_matches(']');
            let items: Vec<String> = split_args(inner).iter().map(|x| format!("\"{}\".to_string()", &x[1..x.len() - 1])).collect();
            sink.push_str(&format!("{pad}let mut {}: Vec<String> = vec![{}];\n", &c[1], items.join(", ")));
        } else if let Some(c) = rxc(r"^([\w\.]+)\.(insert|remove|reverse|sort|extend|clear)\((.*)\)$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[1].to_string()))) {
            let ft = FLISTS.with(|l| l.borrow().contains(&c[1].to_string()));
            let wt = if ft { T::F } else { T::I };
            let a = split_args(&c[3]);
            match (&c[2], a.len()) {
                ("insert", 2) if SLISTS.with(|l| l.borrow().contains(&c[1].to_string())) && (a[1].trim().parse::<f64>().is_ok() || matches!(vars.get(a[1].trim()), Some(&T::I) | Some(&T::F))) => { sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n")); rep.push(format!("{name}: 型が違う挿入 / mismatched insert: {t}")); }
                ("insert", 2) if SLISTS.with(|l| l.borrow().contains(&c[1].to_string())) => sink.push_str(&format!("{pad}{}.insert(({}) as usize, {});\n", &c[1], conv_expr(&a[0], T::I, &vars), conv_str(&a[1], &vars))),
                ("remove", 1) if SLISTS.with(|l| l.borrow().contains(&c[1].to_string())) => sink.push_str(&format!("{pad}{{ let __v = {}; if let Some(__p) = {}.iter().position(|e| *e == __v) {{ {}.remove(__p); }} }}\n", conv_str(&a[0], &vars), &c[1], &c[1])),
                ("insert", 2) if a[1].trim().starts_with('"') || a[1].trim().starts_with('\'') || is_strexpr(a[1].trim(), &vars) => { sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n")); rep.push(format!("{name}: 型が違う挿入 / mismatched insert: {t}")); }
                ("insert", 2) => sink.push_str(&format!("{pad}{}.insert(({}) as usize, {});\n", &c[1], conv_expr(&a[0], T::I, &vars), conv_expr(&a[1], wt, &vars))),
                ("remove", 1) => sink.push_str(&format!("{pad}if let Some(__p) = {}.iter().position(|&e| e == {}) {{ {}.remove(__p); }}\n", &c[1], conv_expr(&a[0], wt, &vars), &c[1])),
                ("extend", 1) if !SLISTS.with(|l| l.borrow().contains(&c[1].to_string())) && a[0].trim().starts_with('[') && a[0].trim().ends_with(']') && a[0].trim()[1..a[0].trim().len() - 1].split(',').all(|x| x.trim().parse::<f64>().is_ok()) => sink.push_str(&format!("{pad}{}.extend_from_slice(&{});\n", &c[1], a[0].trim())),
                ("extend", 1) if !SLISTS.with(|l| l.borrow().contains(&c[1].to_string()) || l.borrow().contains(&a[0].trim().to_string())) && LISTS.with(|l| l.borrow().contains(&a[0].trim().to_string())) && ft == FLISTS.with(|l| l.borrow().contains(&a[0].trim().to_string())) && a[0].trim() != &c[1] => sink.push_str(&format!("{pad}{}.extend_from_slice(&{});\n", &c[1], a[0].trim())),
                ("extend", 1) if SLISTS.with(|l| l.borrow().contains(&c[1].to_string())) && rxc(r#"^\[\s*"[^"\\]*"(\s*,\s*"[^"\\]*")*\s*\]$"#).unwrap().is_match(a[0].trim()) => { let items = rxc(r#""[^"]*""#).unwrap().find_iter(a[0].trim()).map(|m| format!("{}.to_string()", m.as_str())).collect::<Vec<_>>().join(", "); sink.push_str(&format!("{pad}{}.extend([{items}]);\n", &c[1])); }
                ("extend", 1) if a[0].trim() != &c[1] && SLISTS.with(|l| l.borrow().contains(&c[1].to_string()) && l.borrow().contains(&a[0].trim().to_string())) => sink.push_str(&format!("{pad}{}.extend({}.iter().cloned());\n", &c[1], a[0].trim())),
                ("extend", 1) if a[0].trim() == &c[1] => sink.push_str(&format!("{pad}{}.extend_from_within(..);\n", &c[1])),
                ("clear", 0) => sink.push_str(&format!("{pad}{}.clear();\n", &c[1])),
                ("reverse", 0) => sink.push_str(&format!("{pad}{}.reverse();\n", &c[1])),
                ("sort", 0) if ft => sink.push_str(&format!("{pad}{}.sort_by(|a, b| a.partial_cmp(b).unwrap());\n", &c[1])),
                ("sort", 0) => sink.push_str(&format!("{pad}{}.sort();\n", &c[1])),
                _ => sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n")),
            }
        } else if let Some(_c) = rxc(r"^([\w\.]+)\.append\((.*)\)$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[1].to_string())) && (c[2].starts_with('"') || c[2].starts_with('\'') || is_strexpr(&c[2], &vars))) {
            // 数値リストへの文字列の追加は Rust で書けないので報告する。
            sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n"));
            rep.push(format!("{name}: 型が違う追加 / mismatched append: {t}"));
        } else if let Some(c) = rxc(r"^([\w\.]+)\.append\((.*)\)$").unwrap().captures(t) {
            let ft = FLISTS.with(|l| l.borrow().contains(&c[1].to_string()));
            sink.push_str(&format!("{pad}{}.push({});\n", &c[1], conv_expr(&c[2], if ft { T::F } else { T::I }, &vars)));
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+(sorted|reversed)\((\w+)\):$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[3].to_string())) || SLISTS.with(|l| l.borrow().contains(&c[3].to_string()))) {
            let sl = SLISTS.with(|l| l.borrow().contains(&c[3].to_string()));
            let ft = FLISTS.with(|l| l.borrow().contains(&c[3].to_string()));
            vars.insert(c[1].to_string(), if sl { T::S } else if ft { T::F } else { T::I });
            let op = if &c[2] == "reversed" { "__v.reverse();" } else if ft { "__v.sort_by(|a, b| a.partial_cmp(b).unwrap());" } else { "__v.sort();" };
            let amp = if sl { "" } else { "&" };
            let it = if sl { "into_iter" } else { "iter" };
            sink.push_str(&format!("{pad}for {amp}{} in {{ let mut __v = {}.clone(); {op} __v }}.{it}() {{\n", &c[1], &c[3]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:([1-9]\d*)(?:\.0)?\]:$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string())) || SLISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
            let src = c[2].to_string();
            let sl = SLISTS.with(|l| l.borrow().contains(&src));
            let ft = FLISTS.with(|l| l.borrow().contains(&src));
            vars.insert(c[1].to_string(), if sl { T::S } else if ft { T::F } else { T::I });
            sink.push_str(&format!("{pad}for {} in {src}.clone().into_iter(){}.step_by({}) {{\n", &c[1], slice_ops(&src, &c[3], &c[4]), &c[5]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?):(-?\w*(?:\s*[-+]\s*\d+)?)\]:$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string())) || SLISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
            let src = c[2].to_string();
            let sl = SLISTS.with(|l| l.borrow().contains(&src));
            let ft = FLISTS.with(|l| l.borrow().contains(&src));
            vars.insert(c[1].to_string(), if sl { T::S } else if ft { T::F } else { T::I });
            let ops = slice_ops(&src, &c[3], &c[4]);
            sink.push_str(&format!("{pad}for {} in {src}.clone().into_iter(){ops} {{\n", &c[1]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r"^for\s+(\w+)\s+in\s+([\w\.]+):$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
            let ft = FLISTS.with(|l| l.borrow().contains(&c[2].to_string()));
            vars.insert(c[1].to_string(), if ft { T::F } else { T::I });
            sink.push_str(&format!("{pad}for &{} in {}.iter() {{\n", &c[1], &c[2]));
            stack.push((ind, false));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:([1-9]\d*)(?:\.0)?\]$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string())) || SLISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
            let (dst, src) = (c[1].to_string(), c[2].to_string());
            let kw = if LISTS.with(|l| l.borrow().contains(&dst)) || SLISTS.with(|l| l.borrow().contains(&dst)) { "" } else { "let mut " };
            if SLISTS.with(|l| l.borrow().contains(&src)) { SLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if LISTS.with(|l| l.borrow().contains(&src)) { LISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if FLISTS.with(|l| l.borrow().contains(&src)) { FLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            sink.push_str(&format!("{pad}{kw}{dst} = {src}.iter(){}.step_by({}).cloned().collect::<Vec<_>>();\n", slice_ops(&src, &c[3], &c[4]), &c[5]));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?):(-?\w*(?:\s*[-+]\s*\d+)?)\]$").unwrap().captures(t).filter(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string())) || SLISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
            let (dst, src) = (c[1].to_string(), c[2].to_string());
            let kw = if LISTS.with(|l| l.borrow().contains(&dst)) || SLISTS.with(|l| l.borrow().contains(&dst)) { "" } else { "let mut " };
            if SLISTS.with(|l| l.borrow().contains(&src)) { SLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if LISTS.with(|l| l.borrow().contains(&src)) { LISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if FLISTS.with(|l| l.borrow().contains(&src)) { FLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            let ops = slice_ops(&src, &c[3], &c[4]);
            sink.push_str(&format!("{pad}{kw}{dst} = {src}.iter(){ops}.cloned().collect::<Vec<_>>();\n"));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*(?:sorted\((\w+)(\s*,\s*reverse\s*=\s*True)?\)|(\w+)\.copy\(\)|list\(reversed\((\w+)\)\)|(\w+)\[::-1\])$").unwrap().captures(t).filter(|c| { let src = c.get(2).or(c.get(4)).or(c.get(5)).or(c.get(6)).unwrap().as_str().to_string(); LISTS.with(|l| l.borrow().contains(&src)) || SLISTS.with(|l| l.borrow().contains(&src)) }) {
            let dst = c[1].to_string();
            let src = c.get(2).or(c.get(4)).or(c.get(5)).or(c.get(6)).unwrap().as_str().to_string();
            let (sl, fl) = (SLISTS.with(|l| l.borrow().contains(&src)), FLISTS.with(|l| l.borrow().contains(&src)));
            let kw = if LISTS.with(|l| l.borrow().contains(&dst)) || SLISTS.with(|l| l.borrow().contains(&dst)) { "" } else { "let mut " };
            if sl { SLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if LISTS.with(|l| l.borrow().contains(&src)) { LISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            if fl { FLISTS.with(|l| l.borrow_mut().push(dst.clone())); }
            let sort = if c.get(2).is_none() { "" } else if fl { " __v.sort_by(|a, b| a.partial_cmp(b).unwrap());" } else { " __v.sort();" };
            let m = if sort.is_empty() && c.get(5).is_none() && c.get(6).is_none() { "" } else { "mut " };
            let rev = if c.get(3).is_some() || c.get(5).is_some() || c.get(6).is_some() { " __v.reverse();" } else { "" };
            sink.push_str(&format!("{pad}{kw}{dst} = {{ let {m}__v = {src}.clone();{sort}{rev} __v }};\n"));
        } else if let Some((dst, v)) = rxc(r"^(\w+)\s*=\s*(.+)$").unwrap().captures(t).and_then(|c| int_comp(&c[2]).map(|v| (c[1].to_string(), v))) {
            let kw = if LISTS.with(|l| l.borrow().contains(&dst)) { "" } else { "let mut " };
            LISTS.with(|l| l.borrow_mut().push(dst.clone()));
            sink.push_str(&format!("{pad}{kw}{dst} = {v};\n"));
        } else if let Some(c) = rxc(r"^(\w+)\s*=\s*\[(.*)\]$").unwrap().captures(t) {
            LISTS.with(|l| l.borrow_mut().push(c[1].to_string()));
            let isf = split_args(&c[2]).iter().any(|x| is_float(x, &vars, &fns));
            if isf { FLISTS.with(|l| l.borrow_mut().push(c[1].to_string())); }
            let items: Vec<String> = split_args(&c[2]).iter().map(|x| conv_expr(x, if isf { T::F } else { T::I }, &vars)).collect();
            sink.push_str(&format!("{pad}let mut {}: Vec<{}> = vec![{}];\n", &c[1], if isf { "f64" } else { "i64" }, items.join(", ")));
        } else if let Some((v1, t1, v2, t2, it)) = tuple_for(t, &vars) {
            sink.push_str(&format!("{pad}for ({v1}, {v2}) in {it} {{\n"));
            vars.insert(v1, t1);
            vars.insert(v2, t2);
            stack.push((ind, false));
        } else if let Some(c) = forr.captures(t) {
            let a = split_args(&c[2]);
            let v = c[1].to_string();
            let e = |x: &str| conv_expr(x, T::I, &vars);
            let rng = match a.len() {
                1 => format!("0..{}", e(&a[0])),
                2 => format!("{}..{}", e(&a[0]), e(&a[1])),
                _ => {
                    let st = a[2].trim();
                    if let Some(s2) = st.strip_prefix('-') {
                        format!("(({}+1)..({}+1)).rev().step_by({} as usize)", e(&a[1]), e(&a[0]), s2)
                    } else {
                        format!("({}..{}).step_by({} as usize)", e(&a[0]), e(&a[1]), st)
                    }
                }
            };
            vars.insert(v.clone(), T::I);
            let sink: &mut String = if infn { &mut fn_out } else { &mut main_out };
            sink.push_str(&format!("{pad}for {v} in {rng} {{\n"));
            stack.push((ind, false));
        } else if let Some(c) = prt.captures(t) {
            let mut f = vec![];
            let mut a = vec![];
            let mut sep = " ".to_string();
            let mut endc = "\n".to_string();
            let mut pargs: Vec<String> = vec![];
            for x in split_args(&c[1]) {
                if let Some(v) = x.strip_prefix("sep=") { sep = v.trim().trim_matches(|ch| ch == '"' || ch == '\'').to_string(); }
                else if let Some(v) = x.strip_prefix("end=") { endc = v.trim().trim_matches(|ch| ch == '"' || ch == '\'').to_string(); }
                else { pargs.push(x); }
            }
            for x in pargs {
                if let Some(r) = coll_print(&x) {
                    f.push("{}".into());
                    a.push(r);
                } else if let Some(t) = str_ternary(&x, &vars) {
                    f.push("{}".into());
                    a.push(t);
                } else if let Some(r) = list_repr(&x) {
                    f.push("{}".into());
                    a.push(r);
                } else if rxc(r#"^(?:"[^"]*"|\w+)\s+(not\s+)?in\s+([\w\.]+)$"#).unwrap().captures(&x).is_some_and(|c| LISTS.with(|l| l.borrow().contains(&c[2].to_string()))) {
                    f.push("{}".into());
                    a.push(format!("(if {} {{ \"True\" }} else {{ \"False\" }})", conv_expr(&x, T::I, &vars)));
                } else if let Some(c) = Regex::new(r#"^(\w+|"[^"\\]*")\.split\(("[^"\\]*")?\)$"#).unwrap().captures(&x) {
                    f.push("[{}]".into());
                    let sp = c.get(2).map_or("split_whitespace()".to_string(), |d| format!("split({})", d.as_str()));
                    a.push(format!("{}.{sp}.map(|p| format!(\"'{{p}}'\")).collect::<Vec<_>>().join(\", \")", &c[1]));
                } else if let Some(b) = dict_in(&x) {
                    f.push("{}".into());
                    a.push(format!("(if {b} {{ \"True\" }} else {{ \"False\" }})"));
                } else if !is_fstr(&x) && is_str_bool(&x, &vars) {
                    f.push("{}".into());
                    a.push(format!("(if {} {{ \"True\" }} else {{ \"False\" }})", conv_expr(&x, T::I, &vars)));
                } else if !is_fstr(&x) && (rxc(r"(==|!=|<=|>=|<|>)").unwrap().is_match(&x) || x.ends_with(')') && x.split_once('(').is_some_and(|(n, _)| fns.get(n) == Some(&T::B) || n.ends_with(".startswith") || n.ends_with(".endswith")) || rxc(r"\.(starts|ends)with\([^()]*\)$").unwrap().is_match(&x)) && !x.starts_with('"') && !rxc(r"\sif\s").unwrap().is_match(&x) {
                    f.push("{}".into());
                    a.push(format!("(if {} {{ \"True\" }} else {{ \"False\" }})", conv_expr(&x, ftype(&x, &vars), &vars)));
                } else if (x.starts_with("f\"") || x.starts_with("f'")) && x.len() >= 3 {
                    let body = &x[2..x.len() - 1];
                    let mut fs = String::new();
                    let mut k = 0;
                    let b: Vec<char> = body.chars().collect();
                    while k < b.len() {
                        if b[k] == '{' {
                            let mut e = String::new();
                            k += 1;
                            while k < b.len() && b[k] != '}' { e.push(b[k]); k += 1; }
                            let (e, spec) = split_spec(&e);
                            fs.push_str(&format!("{{{spec}}}"));
                            if spec.contains('.') { a.push(format!("(({}) as f64)", fix_calls(&conv_expr(&e, T::F, &vars), &fns))); } else if is_float(&e, &vars, &fns) { a.push(format!("__pf({})", fix_calls(&conv_expr(&e, T::F, &vars), &fns))); } else { a.push(conv_expr(&e, T::I, &vars)); }
                        } else { fs.push(b[k]); }
                        k += 1;
                    }
                    f.push(fs);
                } else if (x.starts_with('"') || x.starts_with('\'')) && split_plus(&x).len() > 1 && !is_str_op(&x, &vars) {
                    // "x=" + x は文字列の連結。
                    f.push("{}".into());
                    a.push(conv_str(&x, &vars));
                } else if is_single_literal(&x) && !is_str_op(&x, &vars) {
                    f.push(x[1..x.len() - 1].replace('{', "{{").replace('}', "}}"));
                } else if is_float(&x, &vars, &fns) {
                    f.push("{}".into());
                    a.push(format!("__pf({})", fix_calls(&conv_expr(&x, T::F, &vars), &fns)));
                } else {
                    f.push("{}".into());
                    a.push(conv_expr(&x, T::I, &vars));
                }
            }
            let fmt = format!("{}{}", f.join(&sep.replace('{', "{{").replace('}', "}}")), endc.replace('{', "{{").replace('}', "}}"));
            sink.push_str(&format!("{pad}print!(\"{}\"{}{});\n", fmt, if a.is_empty() { "" } else { ", " }, a.join(", ")));
        } else if let Some(parts) = t.strip_prefix("return ").and_then(tuple_parts) {
            let vals: Vec<String> = parts.iter().map(|p| if is_strexpr(p, &vars) { str_args(&conv_str(p, &vars)) } else { let ty = if is_float(p, &vars, &fns) { T::F } else { T::I }; fix_calls(&conv_expr(p, ty, &vars), &fns) }).collect();
            sink.push_str(&format!("{pad}return ({});\n", vals.join(", ")));
        } else if let Some(r) = t.strip_prefix("return ") {
            let rep = r.split_once('*').map(|(a, b)| (a.trim(), b.trim())).filter(|(a, b)| vars.get(*a) == Some(&T::S) && vars.get(*b) == Some(&T::I));
            let v = if let Some((a, b)) = rep { format!("{a}.repeat({b} as usize)") } else if ret_t == T::S { str_args(&conv_str(r, &vars)) } else { fix_calls(&conv_expr(r, ret_t, &vars), &fns) };
            sink.push_str(&format!("{pad}return {v};
"));
        } else if let Some(line) = coll_stmt(t) {
            sink.push_str(&format!("{pad}{line}\n"));
        } else if let Some((c, tys)) = rxc(r"^(\w+(?:\s*,\s*\w+)+)\s*=\s*((?:\w+\.)?(\w+)\(.*\))$").unwrap().captures(t).and_then(|c| RTUPLE.with(|m| m.borrow().get(&c[3]).cloned()).map(|tys| (c, tys))) {
            let names: Vec<&str> = c[1].split(',').map(str::trim).collect();
            let tmps: Vec<String> = (0..names.len()).map(|k| format!("__t{k}")).collect();
            sink.push_str(&format!("{pad}let ({}) = {};\n", tmps.join(", "), fix_calls(&conv_expr(&c[2], T::I, &vars), &fns)));
            for (k, n) in names.iter().enumerate() {
                let ty = tys.get(k).copied().unwrap_or(T::I);
                if vars.contains_key(*n) { sink.push_str(&format!("{pad}{n} = __t{k};\n")); } else { vars.insert(n.to_string(), ty); sink.push_str(&format!("{pad}let mut {n}: {} = __t{k};\n", tname(ty))); }
            }
        } else if let Some(c) = rxc(r"^(\w+)\s*,\s*(\w+)\s*=\s*(.+?)\s*,\s*(.+)$").unwrap().captures(t) {
            let (n1, n2) = (c[1].to_string(), c[2].to_string());
            let f = is_float(&c[3], &vars, &fns) || is_float(&c[4], &vars, &fns);
            let ty = if f { T::F } else { T::I };
            let e1 = fix_calls(&conv_expr(&c[3], ty, &vars), &fns);
            let e2 = fix_calls(&conv_expr(&c[4], ty, &vars), &fns);
            sink.push_str(&format!("{pad}let (__a, __b): ({}, {}) = ({e1}, {e2});\n", tname(ty), tname(ty)));
            for (n, v) in [(n1, "__a"), (n2, "__b")] {
                if vars.contains_key(&n) { sink.push_str(&format!("{pad}{n} = {v};\n")); } else { vars.insert(n.clone(), ty); sink.push_str(&format!("{pad}let mut {n}: {} = {v};\n", tname(ty))); }
            }
        } else if let Some(c) = rxc(r"^([\w\.]+)\[(.+?)\]\s*(\+|-|\*)?=\s*(.+)$").unwrap().captures(t).filter(|c| !c[4].starts_with('=') && LISTS.with(|l| l.borrow().contains(&c[1].to_string()))) {
            let ft = FLISTS.with(|l| l.borrow().contains(&c[1].to_string()));
            let idx = conv_expr(&c[2], T::I, &vars);
            let e = conv_expr(&c[4], if ft { T::F } else { T::I }, &vars);
            sink.push_str(&format!("{pad}{}[({}) as usize] {}= {};\n", &c[1], idx, c.get(3).map(|m| m.as_str()).unwrap_or(""), e));
        } else if t.starts_with("import ") {
            sink.push_str(&format!("{pad}// {t}
"));
        } else if t == "pass" {
            sink.push_str(&format!("{pad}// pass\n"));
        } else if t == "break" || t == "continue" {
            sink.push_str(&format!("{pad}{t};\n"));
        } else if let Some(c) = asg.captures(t).filter(|c| !c[3].starts_with('=')) {
            let n = c[1].to_string();
            let op = c.get(2).map(|m| m.as_str()).unwrap_or("");
            let rhs = c[3].trim();
            if vars.get(&n) == Some(&T::S) && op == "+" {
                sink.push_str(&format!("{pad}{n}.push_str(&({}));\n", conv_str(rhs, &vars)));
            } else if !vars.contains_key(&n) && is_strexpr(rhs, &vars) {
                vars.insert(n.clone(), T::S);
                sink.push_str(&format!("{pad}let mut {n}: String = {};\n", conv_str(rhs, &vars)));
            } else if (vars.get(&n) == Some(&T::S) && (rhs.parse::<f64>().is_ok() || rhs.split_once('(').is_some_and(|(f, _)| matches!(fns.get(f.trim()), Some(&T::I) | Some(&T::F))) || rhs.split_once(".pop(").is_some_and(|(l, _)| LISTS.with(|m| m.borrow().contains(&l.to_string())) && !SLISTS.with(|m| m.borrow().contains(&l.to_string())))))
                || (matches!(vars.get(&n), Some(&T::I) | Some(&T::F)) && op.is_empty() && (rhs.starts_with('"') || rhs.starts_with('\'') || is_strexpr(rhs, &vars) || rhs.split_once('(').is_some_and(|(f, _)| fns.get(f.trim()) == Some(&T::S)))) {
                // 型が変わる代入は Rust で書けないので、黙って壊れたコードを出さず報告する。
                sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n"));
                rep.push(format!("{name}: 型が変わる代入 / type-changing assignment: {t}"));
            } else if vars.get(&n) == Some(&T::S) {
                sink.push_str(&format!("{pad}{n} = {};\n", conv_str(rhs, &vars)));
            } else if let Some(&ty) = vars.get(&n) {
                let e = fix_calls(&conv_expr(rhs, ty, &vars), &fns);
                let f = if ty == T::F { "__modf" } else { "__mod" };
                if op == "%" { sink.push_str(&format!("{pad}{n} = {f}({n}, {e});\n")); }
                else if op == "//" && ty == T::F { sink.push_str(&format!("{pad}{n} = f64::floor({n} / ({e}));\n")); }
                else if op == "//" { sink.push_str(&format!("{pad}{n} = __fdiv({n}, {e});\n")); }
                else { sink.push_str(&format!("{pad}{n} {op}= {e};\n")); }
            } else {
                let lit = rhs.starts_with('"') || rhs.starts_with('\'');
                let call_s = rhs.split_once('(').is_some_and(|(f, _)| fns.get(f.trim()) == Some(&T::S));
                let ty = if lit || call_s { T::S } else { ftype(rhs, &vars) };
                let e = if lit { format!("\"{}\".to_string()", &rhs[1..rhs.len() - 1]) } else { fix_calls(&conv_expr(rhs, ty, &vars), &fns) };
                vars.insert(n.clone(), ty);
                let sink: &mut String = if infn { &mut fn_out } else { &mut main_out };
                sink.push_str(&format!("{pad}let mut {n}: {} = {e};\n", tname(ty)));
            }
        } else {
            sink.push_str(&format!("{pad}// TODO(py2rust): {t}\n"));
            rep.push(format!("{name}: 変換できない行 / unconverted: {t}"));
        }
    }
    while let Some((_, isfn)) = stack.pop() {
        let infn = isfn || stack.iter().any(|s| s.1);
        let pad = "    ".repeat(stack.iter().filter(|s| !s.1).count() + if infn { 0 } else { 1 });
        let sink = if infn { &mut fn_out } else { &mut main_out };
        sink.push_str(&format!("{pad}}}\n"));
    }
    let mut s = String::from("// pl2pl py2rust で変換(最初の一歩)。TODO(py2rust) の行は手で直してください。 / Converted by pl2pl py2rust (first step).\n#![allow(unused_mut, unused_variables, unused_parens, unused_assignments)]\n\n");
    s.push_str("fn __dset(d: &mut Vec<(String, i64)>, k: String, v: i64) { for p in d.iter_mut() { if p.0 == k { p.1 = v; return; } } d.push((k, v)); }
fn __dget(d: &Vec<(String, i64)>, k: &str) -> i64 { d.iter().find(|p| p.0 == k).map(|p| p.1).unwrap_or(0) }
fn __dhas(d: &Vec<(String, i64)>, k: &str) -> bool { d.iter().any(|p| p.0 == k) }
fn __fdiv(a: i64, b: i64) -> i64 { let q = a / b; if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q } }
fn __mod(a: i64, b: i64) -> i64 { let r = a % b; if r != 0 && ((r < 0) != (b < 0)) { r + b } else { r } }
fn __modf(a: f64, b: f64) -> f64 { if b == 0.0 { panic!(\"float modulo\"); } let r = a % b; if r != 0.0 && ((r < 0.0) != (b < 0.0)) { r + b } else { r } }
fn __sat(s: &str, i: i64) -> String { let n = s.chars().count() as i64; let k = if i < 0 { i + n } else { i }; if k < 0 || k >= n { panic!(\"string index out of range\"); } s.chars().skip(k as usize).take(1).collect() }
fn __sslice(s: &str, a: Option<i64>, b: Option<i64>) -> String { let n = s.chars().count() as i64; let fix = |x: i64| (if x < 0 { x + n } else { x }).clamp(0, n); let (i, j) = (a.map_or(0, fix), b.map_or(n, fix)); s.chars().skip(i as usize).take((j - i).max(0) as usize).collect() }
fn __srfind(s: &str, t: &str) -> i64 { s.rfind(t).map_or(-1, |p| s[..p].chars().count() as i64) }
fn __isupper(s: &str) -> bool { s.chars().any(|c| c.is_uppercase()) && s.chars().all(|c| !c.is_lowercase() && !(c.to_lowercase().next() != Some(c) && c.to_uppercase().next() != Some(c))) }
fn __islower(s: &str) -> bool { s.chars().any(|c| c.is_lowercase()) && s.chars().all(|c| !c.is_uppercase() && !(c.to_lowercase().next() != Some(c) && c.to_uppercase().next() != Some(c))) }
fn __zfill(s: &str, w: i64) -> String { let n = s.chars().count(); let w = w.max(0) as usize; if n >= w { return s.to_string(); } let (sign, rest) = s.split_at(if s.starts_with(['+', '-']) { 1 } else { 0 }); let z: String = std::iter::repeat('0').take(w - n).collect(); [sign, &z, rest].concat() }
fn __swapcase(s: &str) -> String { let low: Vec<char> = s.to_lowercase().chars().collect(); let mut at = 0; let mut o = String::new(); for c in s.chars() { if c == 'Σ' { o.push(low[at]); } else if c.is_uppercase() { o.extend(c.to_lowercase()); } else if c.is_lowercase() { o.extend(c.to_uppercase()); } else { o.push(c); } at += c.to_lowercase().count(); } o }
fn __sfind(s: &str, t: &str) -> i64 { s.find(t).map_or(-1, |p| s[..p].chars().count() as i64) }
");
    s.push_str("fn __pf(x: f64) -> String {\n    if x.fract() == 0.0 && x.abs() < 1e16 { format!(\"{:.1}\", x) } else { format!(\"{}\", x) }\n}\n\n");
    if fn_out.contains("__isdigit(") || main_out.contains("__isdigit(") {
        s.push_str(include_str!("py_isdigit.in"));
    }
    if fn_out.contains("__isalpha(") || main_out.contains("__isalpha(") {
        s.push_str(include_str!("py_isalpha.in"));
    }
    if fn_out.contains("__title(") || main_out.contains("__title(") {
        s.push_str(include_str!("py_title.in"));
    }
    // Python の `strip` は U+001C..U+001F も空白とみなす(Rust の `trim` はみなさない)
    let ws = |t: &str| {
        t.replace(".trim().to_string()", ".trim_matches(__ws).to_string()")
            .replace(
                ".trim_start().to_string()",
                ".trim_start_matches(__ws).to_string()",
            )
            .replace(
                ".trim_end().to_string()",
                ".trim_end_matches(__ws).to_string()",
            )
    };
    let (fn_out, main_out) = (ws(&fn_out), ws(&main_out));
    if fn_out.contains("(__ws)") || main_out.contains("(__ws)") {
        s.push_str(
            "fn __ws(c: char) -> bool { c.is_whitespace() || ('\\x1c'..='\\x1f').contains(&c) }\n",
        );
    }
    s.push_str(&fn_out);
    s.push_str("\nfn main() {\n");
    s.push_str(&main_out);
    s.push_str("}\n");
    vec![(
        format!(
            "{}.rs",
            name.trim_end_matches(".py")
                .rsplit('/')
                .next()
                .unwrap_or(name)
        ),
        s,
    )]
}

/// 自作関数の呼び出し引数は i64 のままにする(float 変換で入った `.0` / `as f64` を戻す)。
fn fix_calls(s: &str, fns: &HashMap<String, T>) -> String {
    let mut out = s.to_string();
    for n in fns.keys() {
        let re = rxc(&format!(r"\b{}\(([^()]*)\)", regex::escape(n))).unwrap();
        out = re
            .replace_all(&out, |c: &regex::Captures| {
                let a = rxc(r"\((\w+) as f64\)")
                    .unwrap()
                    .replace_all(&c[1], "$1")
                    .into_owned();
                let a = rxc(r"\b(\d+)\.0\b")
                    .unwrap()
                    .replace_all(&a, "$1")
                    .into_owned();
                let lp = LISTPARAMS.with(|m| m.borrow().get(n).cloned().unwrap_or_default());
                let a = if lp.is_empty() {
                    a
                } else {
                    split_args(&a)
                        .iter()
                        .enumerate()
                        .map(|(k, x)| {
                            if lp.contains(&k) && x.starts_with('[') && x.ends_with(']') {
                                format!("&mut vec!{x}")
                            } else if lp.contains(&k)
                                && !x.starts_with('&')
                                && LISTS.with(|l| l.borrow().contains(x))
                            {
                                if LPARAMS.with(|l| l.borrow().contains(x)) {
                                    format!("&mut *{x}")
                                } else {
                                    format!("&mut {x}")
                                }
                            } else {
                                x.clone()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                // float の引数は整数へ戻さず、整数リテラルは小数にする
                let a = if FPARAMS.with(|m| m.borrow().get(n).is_some_and(|v| v.contains(&true))) {
                    let orig = split_args(&c[1]);
                    split_args(&a)
                        .into_iter()
                        .enumerate()
                        .map(|(k, x)| {
                            if !is_fparam(n, k) {
                                return x;
                            }
                            let o = orig[k].trim();
                            if !o.is_empty() && o.chars().all(|ch| ch.is_ascii_digit()) {
                                format!("{o}.0")
                            } else if !o.is_empty()
                                && o.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
                            {
                                format!("({o} as f64)")
                            } else {
                                o.to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                } else {
                    a
                };
                format!("{n}({a})")
            })
            .into_owned();
    }
    out
}

thread_local! { static LISTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

/// リスト(整数)に関する式の書き換え: len(a)・sum(a)・a[i]。
fn list_fix(s: &str) -> String {
    let s = &dict_fix(s);
    let names = LISTS.with(|l| l.borrow().clone());
    let mut o = s.to_string();
    for n in names {
        o = o.replace(&format!("len({n})"), &format!("({n}.len() as i64)"));
        let ty = if FLISTS.with(|l| l.borrow().contains(&n)) {
            "f64"
        } else {
            "i64"
        };
        o = o.replace(&format!("sum({n})"), &format!("{n}.iter().sum::<{ty}>()"));
        // len(xs[::N])・sum/min/max(xs[::N])
        o = rxc(&format!(r"\b(len|sum|min|max)\({}\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:([1-9]\d*)(?:\.0)?\]\)", regex::escape(&n))).unwrap().replace_all(&o, |c: &regex::Captures| {
            let ops = format!("{}.step_by({})", slice_ops(&n, &c[2], &c[3]), &c[4]);
            let ty = if FLISTS.with(|l| l.borrow().contains(&n)) { "f64" } else { "i64" };
            match &c[1] {
                "len" => format!("({n}.iter(){ops}.count() as i64)"),
                "sum" => format!("{n}.iter(){ops}.sum::<{ty}>()"),
                f if ty == "f64" => format!("({n}.iter(){ops}.copied().reduce(f64::{f}).unwrap())"),
                f => format!("(*{n}.iter(){ops}.{f}().unwrap())"),
            }
        }).into_owned();
        // len(xs[a:b])・sum(xs[a:b])(整数のみ、負も可)
        o = rxc(&format!(r"\b(len|sum|min|max)\({}\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?\]\)", regex::escape(&n))).unwrap().replace_all(&o, |c: &regex::Captures| {
            let ops = slice_ops(&n, &c[2], &c[3]);
            if &c[1] == "len" { format!("({n}.iter(){ops}.count() as i64)") } else if &c[1] == "min" || &c[1] == "max" {
                let f = &c[1];
                if ty == "f64" { format!("({n}.iter(){ops}.copied().reduce(f64::{f}).unwrap())") } else { format!("(*{n}.iter(){ops}.{f}().unwrap())") }
            } else { format!("{n}.iter(){ops}.sum::<{ty}>()") }
        }).into_owned();
        let re = rxc(&format!(r"\b{}\[([^\]]+)\]", regex::escape(&n))).unwrap();
        o = re
            .replace_all(&o, |c: &regex::Captures| {
                match c[1]
                    .trim()
                    .strip_prefix('-')
                    .filter(|k| !k.is_empty() && k.chars().all(|d| d.is_ascii_digit()))
                {
                    Some(k) => format!("{n}[{n}.len() - {k}]"),
                    None => format!("{n}[({}) as usize]", &c[1]),
                }
            })
            .into_owned();
    }
    // リストを受け取るユーザー関数の呼び出しでは、実引数を &mut にする
    let lps: Vec<(String, Vec<usize>)> = LISTPARAMS.with(|m| {
        m.borrow()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    });
    for (f, idx) in lps {
        let re = rxc(&format!(r"\b{}\(([^()]*)\)", regex::escape(&f))).unwrap();
        o = re
            .replace_all(&o, |c: &regex::Captures| {
                let a = split_args(&c[1])
                    .iter()
                    .enumerate()
                    .map(|(k, x)| {
                        let is_list = LISTS.with(|l| l.borrow().contains(x));
                        if idx.contains(&k) && is_list {
                            if LPARAMS.with(|l| l.borrow().contains(x)) {
                                format!("&mut *{x}")
                            } else {
                                format!("&mut {x}")
                            }
                        } else {
                            x.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{f}({a})")
            })
            .into_owned();
    }
    o
}

thread_local! { static FLISTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

/// `"a" if 条件 else b`(分岐は文字列リテラルか str 変数)を `&str` の if 式にする。
fn str_ternary(e: &str, vars: &HashMap<String, T>) -> Option<String> {
    let c = rxc(
        r#"^("[^"{}\\]*"|'[^'"{}\\]*'|\w+)\s+if\s+(.+?)\s+else\s+("[^"{}\\]*"|'[^'"{}\\]*'|\w+)$"#,
    )
    .unwrap()
    .captures(e.trim())?;
    let lit = |b: &str| b.starts_with(['"', '\'']);
    if ![&c[1], &c[3]]
        .iter()
        .all(|b| lit(b) || vars.get(*b) == Some(&T::S))
    {
        return None;
    }
    let br = |b: &str| {
        if lit(b) {
            format!("\"{}\"", &b[1..b.len() - 1])
        } else {
            format!("&{b}[..]")
        }
    };
    let cond = rxc(r#"'([^'"\\]{2,})'"#)
        .unwrap()
        .replace_all(&c[2], "\"$1\"")
        .into_owned();
    Some(format!(
        "(if {} {{ {} }} else {{ {} }})",
        conv_expr(&cond, T::I, vars),
        br(&c[1]),
        br(&c[3])
    ))
}

/// 文字列式か(引用符つきリテラル・文字列変数・str() を含む)。
fn is_strexpr(e: &str, vars: &HashMap<String, T>) -> bool {
    let t = e.trim();
    if str_extreme(t) {
        return true;
    }
    if str_ternary(t, vars).is_some()
        || t.starts_with('"')
        || t.starts_with('\'')
        || t.starts_with("str(")
        || is_str_op(t, vars)
    {
        return true;
    }
    split_plus(t).iter().any(|p| {
        let p = p.trim();
        p.starts_with('"')
            || p.starts_with('\'')
            || p.starts_with("str(")
            || vars.get(p) == Some(&T::S)
    })
}

/// 全体が1個の文字列リテラルか（`"a" in d` のような式は含まない）。
fn is_fstr(x: &str) -> bool {
    (x.starts_with("f\"") && x.ends_with('"')) || (x.starts_with("f'") && x.ends_with('\''))
}

/// f-string の `{式:書式}` を式と Rust の書式（`:>4` / `:.2` など）に分ける。
fn split_spec(e: &str) -> (String, String) {
    let re = Regex::new(r"^(.+?):([<>^]?\+?0?\d*)(?:(\.\d+)f|(f)|d)?$").unwrap();
    match re.captures(e) {
        Some(c) => {
            let prec = c
                .get(3)
                .map_or(if c.get(4).is_some() { ".6" } else { "" }, |m| m.as_str());
            let spec = format!("{}{prec}", &c[2]);
            (
                c[1].to_string(),
                if spec.is_empty() {
                    spec
                } else {
                    format!(":{spec}")
                },
            )
        }
        None => (e.to_string(), String::new()),
    }
}

thread_local! { static SETS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }
thread_local! { static TUPLES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }

/// set / tuple / lambda assignments and `set.add`, limited to integer elements.
fn coll_stmt(t: &str) -> Option<String> {
    let re = |p: &str| Regex::new(p).unwrap().captures(t);
    if let Some(c) = re(r"^(\w+)\s*=\s*set\(\s*(?:\[([\d\s,\-]*)\])?\s*\)$") {
        SETS.with(|v| v.borrow_mut().push(c[1].to_string()));
        let items = c.get(2).map_or("", |m| m.as_str());
        return Some(format!("let mut {}: std::collections::BTreeSet<i64> = std::collections::BTreeSet::from([{items}]);", &c[1]));
    }
    if let Some(c) = re(r"^(\w+)\.add\((\w+)\)$") {
        if SETS.with(|v| v.borrow().contains(&c[1].to_string())) {
            return Some(format!("{}.insert({});", &c[1], &c[2]));
        }
    }
    if let Some(c) =
        re(r#"^(\w+)\s*=\s*\(\s*((?:-?\d+|"[^"\\]*")(?:\s*,\s*(?:-?\d+|"[^"\\]*"))+)\s*\)$"#)
    {
        TUPLES.with(|v| v.borrow_mut().push(c[1].to_string()));
        return Some(format!("let {} = ({});", &c[1], &c[2]));
    }
    if let Some(c) = re(r"^(\w+)\s*=\s*lambda\s+(\w+)\s*:\s*([\w\s+\-*]+)$") {
        return Some(format!("let {} = |{}: i64| {};", &c[1], &c[2], &c[3]));
    }
    if let Some(c) = re(r"^(\w+)\s*=\s*\{([^{}:\[\]'\x22]+)\}$") {
        let n = c[1].to_string();
        SETS.with(|v| v.borrow_mut().push(n.clone()));
        let items: Vec<String> = c[2]
            .split(',')
            .map(|x| mods(x.trim()))
            .filter(|x| !x.is_empty())
            .collect();
        return Some(format!("let mut {n}: std::collections::BTreeSet<i64> = std::collections::BTreeSet::from([{}]);", items.join(", ")));
    }
    if let Some(c) = re(r"^(\w+)\s*=\s*set\(\s*(\w+)\s*\)$") {
        if is_list(&c[2]) {
            SETS.with(|v| v.borrow_mut().push(c[1].to_string()));
            return Some(format!(
                "let mut {}: std::collections::BTreeSet<_> = {}.iter().cloned().collect();",
                &c[1], &c[2]
            ));
        }
    }
    if let Some(c) = re(r"^(\w+)\s*=\s*(.+)$") {
        if let Some((expr, list)) = lambda_iter(&c[2]) {
            if list {
                LISTS.with(|v| v.borrow_mut().push(c[1].to_string()));
                return Some(format!("let mut {}: Vec<i64> = {expr};", &c[1]));
            }
            return Some(format!("let mut {}: i64 = {expr};", &c[1]));
        }
    }
    None
}

fn is_list(n: &str) -> bool {
    LISTS.with(|l| l.borrow().contains(&n.to_string()))
        || SLISTS.with(|l| l.borrow().contains(&n.to_string()))
}

/// Python integer expression in a lambda body or set literal -> Rust (None if unsupported).
fn lambda_body(e: &str) -> Option<String> {
    if !Regex::new(r"^[\w\s+\-*%<>=!()]+$").unwrap().is_match(e) || e.contains("**") {
        return None;
    }
    let e = Regex::new(r"\band\b")
        .unwrap()
        .replace_all(e, "&&")
        .into_owned();
    let e = Regex::new(r"\bor\b")
        .unwrap()
        .replace_all(&e, "||")
        .into_owned();
    let e = Regex::new(r"\bnot\s+")
        .unwrap()
        .replace_all(&e, "!")
        .into_owned();
    Some(mods(e.trim()))
}

fn mods(e: &str) -> String {
    Regex::new(r"(\w+|\([^()]*\))\s*%\s*(\w+|\([^()]*\))")
        .unwrap()
        .replace_all(e, "__mod($1, $2)")
        .into_owned()
}

/// filter/map/sorted/sum with a lambda over an int list. Returns (expr, is_list).
fn lambda_iter(x: &str) -> Option<(String, bool)> {
    let ints = |n: &str| {
        LISTS.with(|l| l.borrow().contains(&n.to_string()))
            && !FLISTS.with(|l| l.borrow().contains(&n.to_string()))
            && !SLISTS.with(|l| l.borrow().contains(&n.to_string()))
    };
    let re = |p: &str| Regex::new(p).unwrap().captures(x);
    if let Some(c) =
        re(r"^list\(\s*(map|filter)\(\s*lambda\s+(\w+)\s*:\s*(.+?)\s*,\s*(\w+)\s*\)\s*\)$")
    {
        if !ints(&c[4]) {
            return None;
        }
        let (v, b, l) = (&c[2], lambda_body(&c[3])?, &c[4]);
        let tail = if &c[1] == "map" {
            format!("map(|{v}| {b})")
        } else {
            format!("filter(|&{v}| {b})")
        };
        return Some((
            format!("{l}.iter().copied().{tail}.collect::<Vec<i64>>()"),
            true,
        ));
    }
    if let Some(c) = re(r"^sum\(\s*map\(\s*lambda\s+(\w+)\s*:\s*(.+?)\s*,\s*(\w+)\s*\)\s*\)$") {
        if !ints(&c[3]) {
            return None;
        }
        return Some((
            format!(
                "{}.iter().copied().map(|{}| {}).sum::<i64>()",
                &c[3],
                &c[1],
                lambda_body(&c[2])?
            ),
            false,
        ));
    }
    if let Some(c) = re(
        r"^sorted\(\s*(\w+)\s*,\s*key\s*=\s*lambda\s+(\w+)\s*:\s*(.+?)\s*(,\s*reverse\s*=\s*True\s*)?\)$",
    ) {
        if !ints(&c[1]) {
            return None;
        }
        let (l, v, b) = (&c[1], &c[2], lambda_body(&c[3])?);
        // Python keeps the original order of equal keys, also with reverse=True.
        let key = if c.get(4).is_some() {
            format!("std::cmp::Reverse({b})")
        } else {
            b
        };
        return Some((
            format!("{{ let mut s = {l}.clone(); s.sort_by_key(|&{v}| {key}); s }}"),
            true,
        ));
    }
    None
}

/// Printable Rust expression for set/tuple reads, any/all, and list(map/filter).
fn coll_print(x: &str) -> Option<String> {
    let re = |p: &str| Regex::new(p).unwrap().captures(x);
    let is_set = |n: &str| SETS.with(|v| v.borrow().contains(&n.to_string()));
    if let Some((expr, list)) = lambda_iter(x) {
        return Some(if list {
            format!("format!(\"{{:?}}\", {expr})")
        } else {
            expr
        });
    }
    if let Some(c) = re(r"^len\(\s*set\(\s*(\w+)\s*\)\s*\)$") {
        if is_list(&c[1]) {
            return Some(format!(
                "{}.iter().collect::<std::collections::BTreeSet<_>>().len()",
                &c[1]
            ));
        }
    }
    let py_bool = |e: String| format!("(if {e} {{ \"True\" }} else {{ \"False\" }})");
    if let Some(c) = re(r"^len\((\w+)\)$") {
        if is_set(&c[1]) {
            return Some(format!("{}.len()", &c[1]));
        }
    }
    if let Some(c) = re(r"^(-?\d+|\w+)\s+(not\s+)?in\s+(\w+)$") {
        if is_set(&c[3]) {
            let not = if c.get(2).is_some() { "!" } else { "" };
            return Some(py_bool(format!("{not}{}.contains(&({}))", &c[3], &c[1])));
        }
    }
    if let Some(c) = re(r"^(\w+)\[(\d+)\]$") {
        if TUPLES.with(|v| v.borrow().contains(&c[1].to_string())) {
            return Some(format!("{}.{}", &c[1], &c[2]));
        }
    }
    if let Some(c) = re(r"^(any|all)\(([\w\s<>=!%+\-*]+?)\s+for\s+(\w+)\s+in\s+(\w+)\)$") {
        return Some(py_bool(
            format!("{}.iter().any_or_all(|&{}| {})", &c[4], &c[3], &c[2])
                .replace("any_or_all", &c[1]),
        ));
    }
    if let Some(c) = re(r"^list\(map\(str,\s*\[([\d\s,\-]*)\]\)\)$") {
        let items: Vec<String> = c[1].split(',').map(|i| format!("'{}'", i.trim())).collect();
        return Some(format!("\"[{}]\"", items.join(", ")));
    }
    if let Some(c) =
        re(r"^list\(filter\(lambda\s+(\w+)\s*:\s*([\w\s<>=!%+\-*]+),\s*\[([\d\s,\-]*)\]\)\)$")
    {
        return Some(format!(
            "format!(\"{{:?}}\", [{}].into_iter().filter(|&{}: &i64| {}).collect::<Vec<i64>>())",
            &c[3], &c[1], &c[2]
        ));
    }
    None
}

fn is_single_literal(x: &str) -> bool {
    Regex::new(r#"^(?:"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')$"#)
        .unwrap()
        .is_match(x)
}

/// `k in d` / `k not in d`（d は辞書）。
fn dict_in(x: &str) -> Option<String> {
    let c = Regex::new(r#"^("[^"\\]*"|\w+)\s+(not\s+)?in\s+(\w+)$"#)
        .unwrap()
        .captures(x)?;
    if !DICTS.with(|l| l.borrow().contains(&c[3].to_string())) {
        return None;
    }
    let not = if c.get(2).is_some() { "!" } else { "" };
    Some(format!("{not}{}.iter().any(|p| p.0 == {})", &c[3], &c[1]))
}

/// `for a, b in enumerate(xs) / d.items() / zip(x, y):`。対象外は None。
fn tuple_for(
    t: &str,
    vars: &std::collections::HashMap<String, T>,
) -> Option<(String, T, String, T, String)> {
    let c = Regex::new(r"^for\s+\(?\s*(\w+)\s*,\s*(\w+)\s*\)?\s+in\s+(.+):$")
        .unwrap()
        .captures(t)?;
    let (a, b, src) = (c[1].to_string(), c[2].to_string(), c[3].trim().to_string());
    let elem = |n: &str| -> Option<T> {
        let n = n.to_string();
        if SLISTS.with(|l| l.borrow().contains(&n)) {
            Some(T::S)
        } else if FLISTS.with(|l| l.borrow().contains(&n)) {
            Some(T::F)
        } else if LISTS.with(|l| l.borrow().contains(&n)) {
            Some(T::I)
        } else {
            None
        }
    };
    if let Some(m) = Regex::new(r"^enumerate\(\s*(\w+)\s*(?:,\s*(?:start\s*=\s*)?(-?\w+)\s*)?\)$")
        .unwrap()
        .captures(&src)
    {
        let ty = elem(&m[1])?;
        let start = m
            .get(2)
            .map(|s| conv_expr(s.as_str(), T::I, vars))
            .unwrap_or_else(|| "0".into());
        let it = format!(
            "{}.iter().cloned().enumerate().map(|(i, v)| (i as i64 + {start}, v))",
            &m[1]
        );
        return Some((a, T::I, b, ty, it));
    }
    if let Some(m) = Regex::new(r"^(\w+)\.items\(\)$").unwrap().captures(&src) {
        if DICTS.with(|l| l.borrow().contains(&m[1].to_string())) {
            return Some((a, T::S, b, T::I, format!("{}.iter().cloned()", &m[1])));
        }
        return None;
    }
    let m = Regex::new(r"^zip\(\s*(\w+)\s*,\s*(\w+)\s*\)$")
        .unwrap()
        .captures(&src)?;
    let (ta, tb) = (elem(&m[1])?, elem(&m[2])?);
    Some((
        a,
        ta,
        b,
        tb,
        format!("{}.iter().cloned().zip({}.iter().cloned())", &m[1], &m[2]),
    ))
}

fn split_plus(s: &str) -> Vec<String> {
    let (mut v, mut cur, mut q, mut d) = (vec![], String::new(), ' ', 0i32);
    for ch in s.chars() {
        if q != ' ' {
            cur.push(ch);
            if ch == q {
                q = ' ';
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                q = ch;
                cur.push(ch);
            }
            '(' => {
                d += 1;
                cur.push(ch);
            }
            ')' => {
                d -= 1;
                cur.push(ch);
            }
            '+' if d == 0 => {
                v.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    v.push(cur.trim().to_string());
    v
}

/// max/min([文字列内包表記]) か。
fn str_extreme(t: &str) -> bool {
    t.strip_prefix("max(")
        .or_else(|| t.strip_prefix("min("))
        .and_then(|r| r.strip_suffix(')'))
        .and_then(str_comp)
        .is_some()
}

fn conv_str(e: &str, vars: &HashMap<String, T>) -> String {
    if let Some(t) = str_ternary(e, vars) {
        return format!("{t}.to_string()");
    }
    if is_str_op(e, vars) || str_extreme(e.trim()) {
        return conv_expr(e, T::S, vars);
    }
    let parts = split_plus(e);
    let one = |p: &str, first: bool| -> String {
        let lit = |s: &str| format!("\"{}\"", &s[1..s.len() - 1]);
        if p.starts_with('"') || p.starts_with('\'') {
            if first {
                format!("{}.to_string()", lit(p))
            } else {
                lit(p)
            }
        } else if let Some(i) = p.strip_prefix("str(").and_then(|x| x.strip_suffix(')')) {
            let inner = conv_expr(i, T::I, vars);
            if first {
                format!("({inner}).to_string()")
            } else {
                format!("&({inner}).to_string()")
            }
        } else if first {
            format!("{p}.clone()")
        } else {
            format!("&{p}")
        }
    };
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| one(p, i == 0))
        .collect::<Vec<_>>()
        .join(" + ")
}

thread_local! { static DEFAULTS: std::cell::RefCell<HashMap<String, Vec<Option<String>>>> = std::cell::RefCell::new(HashMap::new()); }

/// 既定引数を呼び出し側で補う(Rust に既定引数が無いため)。
fn fill_defaults(s: &str) -> String {
    let defs = DEFAULTS.with(|m| m.borrow().clone());
    let mut o = s.to_string();
    for (n, d) in defs {
        let names = PNAMES.with(|m| m.borrow().get(&n).cloned().unwrap_or_default());
        let kwre = rxc(r"^(\w+)\s*=\s*([^=].*)$").unwrap();
        let re = rxc(&format!(r"\b{}\(([^()]*)\)", regex::escape(&n))).unwrap();
        o = re
            .replace_all(&o, |c: &regex::Captures| {
                let mut a: Vec<String> = vec![];
                let mut kws: Vec<(String, String)> = vec![];
                for x in split_args(&c[1]) {
                    match kwre
                        .captures(&x)
                        .filter(|k| names.contains(&k[1].to_string()))
                    {
                        Some(k) => kws.push((k[1].to_string(), k[2].trim().to_string())),
                        None => a.push(x),
                    }
                }
                if !kws.is_empty() {
                    for (i, nm) in names.iter().enumerate().skip(a.len()) {
                        if let Some((_, v)) = kws.iter().find(|(k, _)| k == nm) {
                            a.push(v.clone());
                        } else if let Some(Some(dv)) = d.get(i) {
                            a.push(dv.clone());
                        } else {
                            break;
                        }
                    }
                }
                while a.len() < d.len() {
                    match &d[a.len()] {
                        Some(v) => a.push(v.clone()),
                        None => break,
                    }
                }
                format!("{n}({})", a.join(", "))
            })
            .into_owned();
    }
    o
}

thread_local! { static SLISTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

/// xs[lo:hi] の切り出し(.skip().take())。負の値は末尾から、範囲外は Python と同じく切り詰め。
fn slice_ops(src: &str, lo: &str, hi: &str) -> String {
    let at = |v: &str| {
        match v.parse::<i64>() {
        Ok(k) if k < 0 => Some(format!("{src}.len().saturating_sub({})", -k)),
        Ok(k) => Some(k.to_string()),
        // 変数の添字は実行時に符号を見る。
        Err(_) if !v.is_empty() => Some(format!("{{ let k = {v} as i64; if k < 0 {{ {src}.len().saturating_sub((-k) as usize) }} else {{ k as usize }} }}")),
        Err(_) => None,
    }
    };
    let lo = at(lo).unwrap_or_else(|| "0".to_string());
    match at(hi) {
        Some(h) => format!(".skip({lo}).take(({h} as usize).saturating_sub({lo}))"),
        None => format!(".skip({lo})"),
    }
}

/// 整数リストの単純な内包表記(sorted も可)を `Vec<i64>` を作る式にする。
fn int_comp(n: &str) -> Option<String> {
    let n = &*rxc(r" if (\w+) % (-?[1-9]\d*) ")
        .unwrap()
        .replace(n, " if __mod($1, $2) ");
    let c = rxc(r"^(?:(sorted)\(\[?|\[)(\w+(?: [*+-] \w+)?) for (\w+) in (\w+|range\((?:-?\d+|[a-z_]\w*)(?:, (?:-?\d+|[a-z_]\w*)(?:, [1-9]\d*)?)?\))(?: if (\w+|__mod\(\w+, -?[1-9]\d*\)) (==|!=|<=|>=|<|>) (-?\d+))?(?:\]?\)|\])$").unwrap().captures(n)?;
    let (x, v, mut src) = (&c[2], &c[3], c[4].to_string());
    let range = src
        .strip_prefix("range(")
        .and_then(|r| r.strip_suffix(')'))
        .map(|r| {
            let p: Vec<&str> = r.split(", ").collect();
            let (a, b) = if p.len() == 1 {
                ("0", p[0])
            } else {
                (p[0], p[1])
            };
            let step = p
                .get(2)
                .map(|k| format!(".step_by({k})"))
                .unwrap_or_default();
            format!("({a}..{b}){step}.collect::<Vec<i64>>()")
        });
    let ints = range.is_some()
        || LISTS.with(|l| l.borrow().contains(&src))
            && !FLISTS.with(|l| l.borrow().contains(&src))
            && !SLISTS.with(|l| l.borrow().contains(&src));
    if let Some(r) = range {
        src = r;
    }
    let known = |w: &str| w == v || w.parse::<i64>().is_ok();
    let parts: Vec<&str> = x.split(' ').collect();
    if !ints
        || !known(parts[0])
        || parts.get(2).is_some_and(|w| !known(w))
        || c.get(5)
            .is_some_and(|m| m.as_str() != v && !m.as_str().starts_with(&format!("__mod({v}, ")))
    {
        return None;
    }
    let filter = c
        .get(6)
        .map(|op| {
            let l = if &c[5] == v {
                format!("**{v}")
            } else {
                c[5].replacen(&format!("({v},"), &format!("(**{v},"), 1)
            };
            format!(".filter(|{v}| {l} {} {})", op.as_str(), &c[7])
        })
        .unwrap_or_default();
    let sort = if c.get(1).is_some() {
        "__v.sort(); "
    } else {
        ""
    };
    let m = if sort.is_empty() { "" } else { "mut " };
    Some(format!(
        "{{ let {m}__v: Vec<i64> = {src}.iter(){filter}.map(|&{v}| {x}).collect(); {sort}__v }}"
    ))
}

/// 文字列リストの `[w.upper()/lower()/strip() for w in ws]` を `Vec<String>` を作る式にする。
fn str_comp(n: &str) -> Option<String> {
    let c = rxc(r#"^\[(\w+)(?:\.(upper|lower|strip)\(\))? for (\w+) in (\w+)(?: if len\((\w+)\) (==|!=|<=|>=|<|>) (\d+)| if (\w+) (==|!=) "([\w ]*)")?\]$"#).unwrap().captures(n)?;
    if c[1] != c[3]
        || c.get(5).is_some_and(|m| m.as_str() != &c[1])
        || !SLISTS.with(|l| l.borrow().contains(&c[4].to_string()))
    {
        return None;
    }
    let m = match c.get(2).map(|m| m.as_str()) {
        Some("upper") => "to_uppercase()",
        Some("lower") => "to_lowercase()",
        Some(_) => "trim().to_string()",
        None => "clone()",
    };
    let filter = c
        .get(6)
        .map(|op| {
            format!(
                ".filter(|w| (w.chars().count() as i64) {} {})",
                op.as_str(),
                &c[7]
            )
        })
        .unwrap_or_default();
    if c.get(8).is_some_and(|m| m.as_str() != &c[1]) {
        return None;
    }
    let filter = c
        .get(9)
        .map(|op| format!(".filter(|w| w.as_str() {} \"{}\")", op.as_str(), &c[10]))
        .unwrap_or(filter);
    Some(format!(
        "{}.iter(){filter}.map(|w| w.{m}).collect::<Vec<String>>()",
        &c[4]
    ))
}

/// print(a) でリストそのものを Python の形式 `[1, 2]`・`['a', 'b']` で出す式(リストでなければ None)。
fn list_repr(x: &str) -> Option<String> {
    let n = x.trim();
    if DICTS.with(|l| l.borrow().contains(&n.to_string())) {
        return Some(format!("format!(\"{{{{{{}}}}}}\", {n}.iter().map(|(k, v)| format!(\"'{{}}': {{}}\", k, v)).collect::<Vec<_>>().join(\", \"))"));
    }
    // print([n * 2 for n in ns if n > 1])・print(sorted(n * n for n in ns))
    // print([w.upper() for w in ws])(文字列リスト。引用符を含む文字列は未対応)
    if let Some(v) = str_comp(n) {
        return Some(format!("format!(\"[{{}}]\", ({v}).iter().map(|w| format!(\"'{{}}'\", w)).collect::<Vec<_>>().join(\", \"))"));
    }
    // print([len(w) for w in ws])(長さは文字数)
    if let Some(c) = rxc(r"^\[len\((\w+)\) for (\w+) in (\w+)\]$")
        .unwrap()
        .captures(n)
        .filter(|c| c[1] == c[2] && SLISTS.with(|l| l.borrow().contains(&c[3].to_string())))
    {
        return Some(format!(
            "format!(\"{{:?}}\", {}.iter().map(|w| w.chars().count()).collect::<Vec<_>>())",
            &c[3]
        ));
    }
    if let Some(v) = int_comp(n) {
        return Some(format!("{{ let __c = {v}; format!(\"{{:?}}\", __c) }}"));
    }
    // print(xs[::2])(正の整数の刻みのみ)
    if let Some(c) = rxc(r"^(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:(-?\w*(?:\s*[-+]\s*\d+)?)(?:\.0)?:([1-9]\d*)\]$").unwrap().captures(n) {
        let src = &c[1];
        let inner = list_repr(src)?;
        return Some(inner.replace(&format!("{src}.iter()"), &format!("{src}.iter(){}.step_by({})", slice_ops(src, &c[2], &c[3]), &c[4])));
    }
    // print(xs[1:])・print(xs[:2])・print(xs[1:3])(整数のみ。負は末尾から、範囲外は切り詰め)
    if let Some(c) = rxc(r"^(\w+)\[(-?\w*(?:\s*[-+]\s*\d+)?):(-?\w*(?:\s*[-+]\s*\d+)?)\]$")
        .unwrap()
        .captures(n)
    {
        let src = &c[1];
        let inner = list_repr(src)?;
        let it = format!("{src}.iter(){}", slice_ops(src, &c[2], &c[3]));
        return Some(inner.replace(&format!("{src}.iter()"), &it));
    }
    // print(xs[::-1])・print(list(reversed(xs)))
    if let Some(c) = rxc(r"^(?:(\w+)\[::-1\]|list\(reversed\((\w+)\)\))$")
        .unwrap()
        .captures(n)
    {
        let src = c.get(1).or(c.get(2)).unwrap().as_str();
        let inner = list_repr(src)?;
        return Some(inner.replace(&format!("{src}.iter()"), &format!("{src}.iter().rev()")));
    }
    // print(sorted(xs))・print(sorted(xs, reverse=True))
    if let Some(c) = rxc(r"^sorted\((\w+)(\s*,\s*reverse\s*=\s*[Tt]rue)?\)$")
        .unwrap()
        .captures(n)
    {
        let src = &c[1];
        let inner = list_repr(src)?;
        let sort = if FLISTS.with(|l| l.borrow().contains(&src.to_string())) {
            "__v.sort_by(|a, b| a.partial_cmp(b).unwrap());"
        } else {
            "__v.sort();"
        };
        let rev = if c.get(2).is_some() {
            " __v.reverse();"
        } else {
            ""
        };
        return Some(inner.replace(
            &format!("{src}.iter()"),
            &format!("{{ let mut __v = {src}.clone(); {sort}{rev} __v }}.iter()"),
        ));
    }
    if !LISTS.with(|l| l.borrow().contains(&n.to_string())) {
        return None;
    }
    if SLISTS.with(|l| l.borrow().contains(&n.to_string())) {
        Some(format!("format!(\"[{{}}]\", {n}.iter().map(|v| format!(\"'{{}}'\", v)).collect::<Vec<_>>().join(\", \"))"))
    } else if FLISTS.with(|l| l.borrow().contains(&n.to_string())) {
        Some(format!(
            "format!(\"[{{}}]\", {n}.iter().map(|v| __pf(*v)).collect::<Vec<_>>().join(\", \"))"
        ))
    } else {
        Some(format!("format!(\"[{{}}]\", {n}.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(\", \"))"))
    }
}

thread_local! { static DICTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

/// dict の読み出し `d["k"]`・`"k" in d`・`len(d)` を補助関数の呼び出しへ置き換える。
fn dict_fix(s: &str) -> String {
    let mut o = s.to_string();
    for n in DICTS.with(|l| l.borrow().clone()) {
        let get = Regex::new(&format!(
            r#"\b{}\.get\(\s*("[^"]*"|\w+)\s*,\s*([^()]+?)\s*\)"#,
            regex::escape(&n)
        ))
        .unwrap();
        o = get
            .replace_all(&o, |c: &regex::Captures| {
                format!(
                    "{n}.iter().find(|p| p.0 == ({}).to_string()).map(|p| p.1).unwrap_or({})",
                    &c[1], &c[2]
                )
            })
            .into_owned();
        o = o.replace(&format!("len({n})"), &format!("({n}.len() as i64)"));
        let re = rxc(&format!(r"\b{}\[([^\]]+)\]", regex::escape(&n))).unwrap();
        o = re
            .replace_all(&o, |c: &regex::Captures| {
                format!("__dget(&{n}, &({}).to_string())", &c[1])
            })
            .into_owned();
        let re2 = rxc(&format!(r#"("[^"]*"|\w+)\s+in\s+{}\b"#, regex::escape(&n))).unwrap();
        o = re2
            .replace_all(&o, |c: &regex::Captures| {
                format!("__dhas(&{n}, &({}).to_string())", &c[1])
            })
            .into_owned();
    }
    o
}

thread_local! { static TRIES: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(vec![]) }; }

thread_local! { static OBJS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

thread_local! { static NORET: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) }; }

thread_local! {
    static LISTPARAMS: std::cell::RefCell<HashMap<String, Vec<usize>>> = std::cell::RefCell::new(HashMap::new());
    static RETLIST: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) };
    static LPARAMS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(vec![]) };
}

thread_local! { static PNAMES: std::cell::RefCell<HashMap<String, Vec<String>>> = std::cell::RefCell::new(HashMap::new()); }

/// Python では普通の名前だが Rust の予約語である識別子(`box`・`fn`・`match` など)を `名前_` にずらす。文字列リテラルの中は触らない。
fn escape_kw(src: &str) -> String {
    const KW: &[&str] = &[
        "box", "fn", "let", "mut", "match", "loop", "impl", "struct", "enum", "trait", "type",
        "use", "mod", "pub", "ref", "move", "static", "const", "unsafe", "where", "dyn", "async",
        "crate", "extern", "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
        "yield", "become", "do", "abstract", "as_", "in_",
    ];
    let ident = rxc(r"[A-Za-z_]\w*").unwrap();
    let strre = rxc(r#""[^"]*"|'[^']*'"#).unwrap();
    src.lines()
        .map(|l| {
            let (code, comment) = match l.find('#') {
                Some(i) if !strre.find_iter(l).any(|m| m.start() < i && i < m.end()) => {
                    (&l[..i], &l[i..])
                }
                _ => (l, ""),
            };
            let mut out = String::new();
            let mut last = 0;
            for m in strre.find_iter(code) {
                out.push_str(
                    &ident.replace_all(&code[last..m.start()], |c: &regex::Captures| {
                        if KW.contains(&&c[0]) {
                            format!("{}_", &c[0])
                        } else {
                            c[0].to_string()
                        }
                    }),
                );
                out.push_str(m.as_str());
                last = m.end();
            }
            out.push_str(&ident.replace_all(&code[last..], |c: &regex::Captures| {
                if KW.contains(&&c[0]) {
                    format!("{}_", &c[0])
                } else {
                    c[0].to_string()
                }
            }));
            out.push_str(comment);
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod super_tests {
    use super::*;

    #[test]
    fn tuple_return_locals_len_and_list_literal() {
        let src = "def stats(xs):\n    total = 0\n    for x in xs:\n        total += x\n    avg = total / len(xs)\n    name = \"n\"\n    return total, avg, name\n\nt, a, n = stats([1, 2, 3, 4])\nprint(t, a, n)\n\nclass P:\n    def __init__(self):\n        self.x = 5\n        self.y = 7\n    def pair(self):\n        return self.x, self.y\n\np = P()\nu, v = p.pair()\nprint(u + v)\n";
        let mut rep = Vec::new();
        let o = convert(src, "a.py", &mut rep);
        assert!(
            o[0].1.contains("stats(&mut vec![1, 2, 3, 4])"),
            "{}",
            o[0].1
        );
        assert!(o[0].1.contains("(xs.len() as f64)"));
        assert!(o[0].1.contains("= p.pair();"));
    }

    #[test]
    fn tuple_return_and_split_print() {
        let mut rep = Vec::new();
        let o = convert("def two():\n    return 1, 2\n\na, b = two()\nprint(a + b)\nprint(\"a b\".split(\" \"))\n", "t.py", &mut rep);
        assert!(o[0].1.contains("-> (i64, i64)"), "{}", o[0].1);
        assert!(o[0].1.contains("return (1, 2);"));
        assert!(o[0].1.contains("let (__t0, __t1) = two();"));
        assert!(o[0].1.contains("\"a b\".split(\" \").map"));
    }

    #[test]
    fn str_param_times_int_param_repeats() {
        let mut rep = Vec::new();
        let o = convert(
            "def tag(s, k):\n    return s * k\n\nprint(tag(\"ab\", 3))\n",
            "t.py",
            &mut rep,
        );
        assert!(o[0].1.contains("s.repeat(k as usize)"), "{}", o[0].1);
    }

    #[test]
    fn set_literal_becomes_btreeset() {
        let mut rep = Vec::new();
        let o = convert("s = {1, 2, 2}\nprint(len(s))\n", "t.py", &mut rep);
        assert!(o[0].1.contains("BTreeSet"), "{}", o[0].1);
    }

    #[test]
    fn super_init_inlined_and_single_quotes() {
        let src = "class Animal:\n    def __init__(self, name, legs):\n        self.name = name\n        self.legs = legs\n\n    def speak(self):\n        return self.name + ' makes a sound'\n\n\nclass Dog(Animal):\n    def __init__(self, name):\n        super().__init__(name, 4)\n\n    def speak(self):\n        return self.name + ' barks'\n\n\na = Dog('Rex')\nprint(a.speak())\nprint(a.legs)\n";
        let mut rep = Vec::new();
        let o = convert(src, "a.py", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("struct Dog { name: String, legs: i64 }") && s.contains("legs: 4 }"),
            "{s}"
        );
        assert!(
            s.contains("struct Animal { name: String, legs: i64 }"),
            "{s}"
        );
    }

    #[test]
    fn super_method_call_uses_renamed_parent_copy() {
        let src = "class Shape:\n    def __init__(self, name, tag):\n        self.name = name\n        self.tag = tag\n\n    def describe(self):\n        return self.name + ' scaled'\n\n\nclass Square(Shape):\n    def __init__(self, tag):\n        super().__init__('square', tag)\n\n    def describe(self):\n        return super().describe() + '!'\n\n\ns = Square('t1')\nprint(s.describe())\n";
        let mut rep = Vec::new();
        let o = convert(src, "c.py", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("fn __sup_describe")
                && s.contains("self.__sup_describe()")
                && !s.contains("super()"),
            "{s}"
        );
    }

    #[test]
    fn float_fields_from_call_sites_and_super() {
        let src = "class Shape:\n    def __init__(self, name, scale):\n        self.name = name\n        self.scale = scale\n\n    def area(self):\n        return self.scale * 2.0\n\n\nclass Square(Shape):\n    def __init__(self, side):\n        super().__init__('square', 1.5)\n        self.side = side\n\n    def area(self):\n        return self.side * self.side * self.scale\n\n\ns = Square(3.0)\nprint(s.area())\n";
        let mut rep = Vec::new();
        let o = convert(src, "b.py", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("struct Shape { name: String, scale: f64 }")
                && s.contains("struct Square { name: String, scale: f64, side: f64 }"),
            "{s}"
        );
        assert!(
            s.contains("fn new(side: f64)") && s.contains("fn area(&mut self) -> f64"),
            "{s}"
        );
    }

    #[test]
    fn bool_fields_use_rust_bool() {
        let src = "class Lamp:\n    def __init__(self, name):\n        self.name = name\n        self.on = False\n\n    def toggle(self):\n        self.on = not self.on\n\n    def state(self):\n        if self.on:\n            return self.name + ' on'\n        return self.name + ' off'\n\n\nl = Lamp('desk')\nl.toggle()\nprint(l.state())\n";
        let mut rep = Vec::new();
        let o = convert(src, "d.py", &mut rep);
        let s = &o[0].1;
        assert!(s.contains("on: bool") && s.contains("on: false"), "{s}");
    }

    #[test]
    fn list_fields_append_iterate_len() {
        let src = "class Bag:\n    def __init__(self, name):\n        self.name = name\n        self.items = []\n\n    def add(self, x):\n        self.items.append(x)\n\n    def total(self):\n        t = 0\n        for v in self.items:\n            t += v\n        return t\n\n    def size(self):\n        return len(self.items)\n\n\nb = Bag('b1')\nb.add(3)\nprint(b.total())\nprint(b.size())\n";
        let mut rep = Vec::new();
        let o = convert(src, "e.py", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("items: Vec<i64>")
                && s.contains("items: vec![]")
                && s.contains("self.items.push(x)")
                && s.contains("self.items.len()"),
            "{s}"
        );
    }

    #[test]
    fn list_field_index_assignment_and_pop() {
        let src = "class Grid:\n    def __init__(self, n):\n        self.n = n\n        self.cells = [0, 0, 0]\n\n    def put(self, i, v):\n        self.cells[i] = v\n\n    def last(self):\n        return self.cells.pop()\n\n\ng = Grid(3)\ng.put(1, 5)\nprint(g.last())\n";
        let mut rep = Vec::new();
        let o = convert(src, "f.py", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("self.cells[(i) as usize] = v;") && s.contains("self.cells.pop().unwrap()"),
            "{s}"
        );
    }

    #[test]
    fn bool_params_from_call_sites_become_bool_fields() {
        let src = "class Lamp:\n    def __init__(self, name, on):\n        self.name = name\n        self.on = on\n\n    def state(self):\n        if self.on:\n            return self.name + ' on'\n        return self.name + ' off'\n\n\nl = Lamp('desk', True)\nprint(l.state())\n";
        let mut rep = Vec::new();
        let o = convert(src, "g.py", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("on: bool") && s.contains("fn new(name: String, on: bool)"),
            "{s}"
        );
    }

    #[test]
    fn string_list_insert_remove_and_print_in() {
        let mut rep = vec![];
        let s = convert(
            "names = ['a', 'b']\nnames.insert(0, 'z')\nnames.remove('a')\nprint('b' in names)\n",
            "n.py",
            &mut rep,
        )[0]
        .1
        .clone();
        assert!(
            s.contains("names.insert((0) as usize, \"z\".to_string());")
                && s.contains("names.contains(&\"b\".to_string())")
                && s.contains("*e == __v"),
            "{s}"
        );
    }
    #[test]
    fn string_list_pop_assignment_is_string() {
        let src =
            "names = [\"a\", \"b\", \"c\"]\nx = names.pop(0)\ny = names.pop()\nprint(x + y)\n";
        let mut rep = Vec::new();
        let o = convert(src, "h.py", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("let mut x: String = names.remove((0) as usize);")
                && s.contains("let mut y: String = names.remove(names.len() - 1);"),
            "{s}"
        );
    }

    #[test]
    fn list_methods_insert_remove_sort_pop_index_in() {
        let src = "xs = [5, 6, 7]\nxs.insert(1, 9)\nv = xs.pop(0)\nxs.remove(7)\nxs.reverse()\nxs.sort()\nprint(v)\nprint(9 in xs)\n";
        let mut rep = Vec::new();
        let o = convert(src, "h.py", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("xs.insert((1) as usize, 9);")
                && s.contains("xs.remove((0) as usize)")
                && s.contains("xs.reverse();")
                && s.contains("xs.sort();")
                && s.contains("xs.contains(&9)"),
            "{s}"
        );
    }

    #[test]
    fn print_literal_plus_variable() {
        let mut report = Vec::new();
        let files = convert("x = 'ok'\nprint('x=' + x)\n", "concat.py", &mut report);
        let rust = &files[0].1;
        assert!(report.is_empty(), "{report:?}");
        assert!(rust.contains("\"x=\".to_string() + &x"), "{rust}");
    }

    #[test]
    fn tuple_loops_and_dict_membership() {
        let src = "d = {\"a\": 1}\nxs = [3, 4]\nfor i, v in enumerate(xs):\n    print(i, v)\nfor k, n in d.items():\n    print(k, n)\nfor a, b in zip(xs, xs):\n    print(a + b)\nprint(\"a\" in d)\n";
        let mut report = Vec::new();
        let files = convert(src, "t.py", &mut report);
        let rust = &files[0].1;
        assert!(report.is_empty(), "{report:?}");
        assert!(rust.contains(".enumerate()"), "{rust}");
        assert!(rust.contains(".zip("), "{rust}");
        assert!(rust.contains("d.iter().any(|p| p.0 == \"a\")"), "{rust}");
    }

    #[test]
    fn sets_tuples_lambdas_and_format_specs() {
        let src = "s = set([1, 2])\ns.add(3)\nt = (1, 2)\ng = lambda x: x + 1\nx = 3.5\nprint(len(s), 1 in s, t[0], g(1))\nprint(any([0, 1]), list(filter(lambda v: v > 1, [1, 2])))\nprint(f\"{x:.2f}\")\n";
        let mut report = Vec::new();
        let files = convert(src, "t.py", &mut report);
        let rust = &files[0].1;
        assert!(report.is_empty(), "{report:?}");
        assert!(rust.contains("BTreeSet<i64>"), "{rust}");
        assert!(rust.contains(".insert("), "{rust}");
        assert!(
            rust.contains("|a: i64|") || rust.contains("|x: i64|"),
            "{rust}"
        );
        assert!(rust.contains(":.2"), "{rust}");
    }

    #[test]
    fn unannotated_params_become_str_from_calls_and_defaults() {
        let src = "def greet(name, punct=\"!\"):\n    print(\"hi \" + name + punct)\n\ngreet(\"a\")\ngreet(\"b\", punct=\"?\")\n";
        let mut report = Vec::new();
        let files = convert(src, "t.py", &mut report);
        let rust = &files[0].1;
        assert!(report.is_empty(), "{report:?}");
        assert!(
            rust.contains("name: String") && rust.contains("punct: String"),
            "{rust}"
        );
    }
}
