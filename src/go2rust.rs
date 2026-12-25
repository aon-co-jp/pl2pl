//! `pl2pl go2rust`: 単純な Go(package main、関数、`:=`・`var`、for・if・else、`fmt.Println`・`fmt.Printf`、
//! int/float64/string/bool)を Rust へ変換する最初の一歩。ゴルーチン・チャネル・構造体・スライス・マップ・
//! インターフェース・エラー戻り値は TODO として残しレポートに載せる。
//! 注意: Go は整数の桁あふれで折り返すが、変換後の Rust は(debug では)パニックになる。

/// 引数・戻り値の型。`[]T` は借用スライス `&[T]` にする(関数の中で append はできない)。
fn pty(t: &str) -> Option<String> {
    if t.trim() == "error" {
        return Some("Option<String>".to_string());
    }
    if let Some(c) = crate::util::rxc(r"^func\(([^()]*)\)\s*(\w*)$")
        .unwrap()
        .captures(t.trim())
    {
        let ps: Option<Vec<String>> = split_args(&c[1])
            .iter()
            .map(|x| {
                ty(x).map(|y| {
                    if y == "&str" {
                        "&str".to_string()
                    } else {
                        y.to_string()
                    }
                })
            })
            .collect();
        let r = if c[2].is_empty() {
            Some(String::new())
        } else {
            ty(&c[2]).map(|y| format!(" -> {}", if y == "&str" { "String" } else { y }))
        };
        return match (ps, r) {
            (Some(ps), Some(r)) => Some(format!("impl Fn({}){r}", ps.join(", "))),
            _ => None,
        };
    }
    if let Some(inner) = t.trim().strip_prefix('*') {
        let n = inner.trim();
        return STRUCTS
            .with(|s| s.borrow().iter().any(|x| x == n))
            .then(|| format!("&mut {n}"));
    }
    match t.trim().strip_prefix("[]") {
        Some(inner) => ty(inner).map(|x| format!("&[{x}]")),
        None => ty(t).map(String::from).or_else(|| {
            let n = t.trim();
            if IFACES.with(|s| s.borrow().iter().any(|x| x == n)) {
                return Some(format!("&dyn {n}"));
            }
            STRUCTS
                .with(|s| s.borrow().iter().any(|x| x == n))
                .then(|| n.to_string())
        }),
    }
}

thread_local! {
    /// 文字列で初期化された変数の名前(`for range` を文字単位にする)。
    static GSTRS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// `sc := bufio.NewScanner(os.Stdin)` の変数名(`for sc.Scan()` を標準入力の行ループにする)。
    static SCANNERS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// `r := bufio.NewReader(os.Stdin)` の変数名(`r.ReadString('\n')` を標準入力の1行読みにする)。
    static READERS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// float64 の局所変数の名前。`f * 2` の整数リテラルを小数にする(Go の型なし定数の挙動)。
    static FVARS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// `var sb strings.Builder` の変数名(`String` にして `WriteString` を `push_str` にする)。
    static BUILDERS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// スライス(`[]T`)を返す関数の名前。`x := f(..)` の `x` をスライスとして扱う。
    static RET_SLICES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// スライスの引数を持つ関数: (関数名, 引数の位置)。呼び出し結果を直接渡すとき `&` を付ける。
    static SLICE_PARAMS: std::cell::RefCell<Vec<(String, Vec<usize>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// float64 の引数を持つ関数: (関数名, 引数の位置)。整数リテラルの引数を小数にする。
    static FLOAT_PARAMS: std::cell::RefCell<Vec<(String, Vec<usize>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 整数リテラル(`2`)を小数(`2.0`)にする(小数点・識別子の一部・添字の中は除く)。
fn floatify(e: &str) -> String {
    crate::util::rxc(r"(^|[^\w\.])(\d+)\b([^\.\w]|$)")
        .unwrap()
        .replace_all(e, "${1}${2}.0${3}")
        .into_owned()
}

thread_local! {
    /// インターフェース名(trait にし、引数の型は `&dyn` にする)。
    static IFACES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// インターフェース型の引数を持つ関数: (関数名, 引数の位置)。呼び出しで `&` を付ける。
    static IFACE_PARAMS: std::cell::RefCell<Vec<(String, Vec<usize>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 構造体の欄の型: (構造体名, 欄名, Go の型)。
    static SFIELDS: std::cell::RefCell<Vec<(String, String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// ソースで宣言された構造体名(引数・戻り値の型に使えるようにする)。
    static STRUCTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn ty(t: &str) -> Option<&'static str> {
    match t.trim() {
        "int" | "int64" => Some("i64"),
        "int32" => Some("i32"),
        "uint" | "uint64" => Some("u64"),
        "float64" => Some("f64"),
        "string" => Some("&str"),
        "bool" => Some("bool"),
        _ => None,
    }
}

// 式の中の型変換 `float64(x)` / `int(x)` を `as` に直す(単純な場合のみ)。
thread_local! {
    /// 宣言済みのスライス変数名(関数へ渡すとき `&` を付けるため)。
    static SLICES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// マップ変数名 → 値の型のゼロ値(キーがないときの Go の挙動を合わせるため)。
    static MAPS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn zero_of(t: &str) -> &'static str {
    match t {
        "f64" => "0.0",
        "bool" => "false",
        "&str" => "\"\"",
        _ => "0",
    }
}

fn map_zero(n: &str) -> Option<String> {
    MAPS.with(|m| {
        m.borrow()
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, z)| z.clone())
    })
}

fn note_map(n: &str, vt: &str) {
    MAPS.with(|m| {
        m.borrow_mut()
            .push((n.to_string(), zero_of(vt).to_string()))
    });
}

fn note_slice(n: &str) {
    SLICES.with(|s| s.borrow_mut().push(n.to_string()));
}

/// 構造体リテラルの整数を float64 の欄では小数にし、インターフェース型の引数へは `&` を付ける。
fn go_literals(e: &str) -> String {
    let mut s = e.to_string();
    for st in STRUCTS.with(|x| x.borrow().clone()) {
        let r = crate::util::rxc(&format!(
            r"\b{}\{{((?:[^{{}}]|\{{[^{{}}]*\}})*)\}}",
            regex::escape(&st)
        ))
        .unwrap();
        s = r
            .replace_all(&s, |m: &regex::Captures| {
                let decl: Vec<(String, String)> = SFIELDS.with(|x| {
                    x.borrow()
                        .iter()
                        .filter(|(sn, _, _)| sn == &st)
                        .map(|(_, fk, ft)| (fk.clone(), ft.clone()))
                        .collect()
                });
                let fields: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(idx, f)| {
                        let (k, v) = match f.split_once(':') {
                            Some((k, v))
                                if !k.contains('"')
                                    && k.trim()
                                        .chars()
                                        .all(|c| c.is_alphanumeric() || c == '_') =>
                            {
                                (k.trim().to_string(), v.trim().to_string())
                            }
                            _ => match decl.get(idx) {
                                Some((fk, _)) => (fk.clone(), f.trim().to_string()),
                                None => return f,
                            },
                        };
                        let ft = decl
                            .iter()
                            .find(|(fk, _)| fk == &k)
                            .map(|(_, ft)| ft.as_str())
                            .unwrap_or("");
                        let v = if ft == "float64"
                            && !v.is_empty()
                            && v.chars().all(|c| c.is_ascii_digit())
                        {
                            format!("{v}.0")
                        } else if ft == "string" && v.starts_with('"') {
                            format!("{v}.to_string()")
                        } else {
                            v
                        };
                        format!("{k}: {v}")
                    })
                    .collect();
                format!("{st}{{{}}}", fields.join(", "))
            })
            .into_owned();
    }
    for (f, idxs) in IFACE_PARAMS.with(|x| x.borrow().clone()) {
        let r = crate::util::rxc(&format!(r"\b{}\(([^()]*)\)", regex::escape(&f))).unwrap();
        s = r
            .replace_all(&s, |m: &regex::Captures| {
                let args: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        if idxs.contains(&i) && a.chars().all(|c| c.is_alphanumeric() || c == '_') {
                            format!("&{a}")
                        } else {
                            a
                        }
                    })
                    .collect();
                format!("{f}({})", args.join(", "))
            })
            .into_owned();
    }
    s
}

/// `errors.New(m)` → `Some(m.to_string())`、`nil` → `None`、`e != nil` → `e.is_some()`。(error は `Option<String>` で表す)
fn go_errors(e: &str) -> String {
    let errorf = crate::util::rxc(r"\bfmt\.Errorf\(((?:[^()]|\([^()]*\))*)\)").unwrap();
    let e = errorf
        .replace_all(e, |m: &regex::Captures| {
            let args = split_args(&m[1]);
            if args.is_empty() {
                return m[0].to_string();
            }
            let (f, ok) = fmt_verbs(&args[0]);
            if !ok {
                return m[0].to_string();
            }
            let rest: Vec<String> = args[1..].iter().map(|a| expr(a)).collect();
            let tail = if rest.is_empty() {
                String::new()
            } else {
                format!(", {}", rest.join(", "))
            };
            format!("Some(format!({f}{tail}))")
        })
        .into_owned();
    let e = crate::util::rxc(r"\b(\w+)\.Error\(\)")
        .unwrap()
        .replace_all(&e, "$1.clone().unwrap_or_default()")
        .into_owned();
    let e = e.as_str();
    let new = crate::util::rxc(r"\berrors\.New\(((?:[^()]|\([^()]*\))*)\)").unwrap();
    let s = new.replace_all(e, "Some(($1).to_string())").into_owned();
    let ne = crate::util::rxc(r"\b(\w+)\s*!=\s*nil\b").unwrap();
    let eq = crate::util::rxc(r"\b(\w+)\s*==\s*nil\b").unwrap();
    let s = ne.replace_all(&s, "$1.is_some()").into_owned();
    let s = eq.replace_all(&s, "$1.is_none()").into_owned();
    crate::util::rxc(r"\bnil\b")
        .unwrap()
        .replace_all(&s, "None")
        .into_owned()
}

/// 出力に渡す error 変数(`err` で始まる名前)は、メッセージの文字列にする。
fn show_arg(a: &str) -> String {
    let a = a.trim();
    if SLICES.with(|s| s.borrow().iter().any(|x| x == a)) {
        format!("format!(\"[{{}}]\", {a}.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(\" \"))")
    } else if crate::util::rxc(r"^err\w*$").unwrap().is_match(a) {
        format!("{a}.as_deref().unwrap_or(\"<nil>\")")
    } else {
        expr(a)
    }
}

/// Go のポインター: `&Name{..}` は値にし、`&x` は `&mut x` にする(構造体の呼び出し引数)。
fn go_ptrs(e: &str) -> String {
    let mut s = e.to_string();
    for st in STRUCTS.with(|x| x.borrow().clone()) {
        let r = crate::util::rxc(&format!(r"&{}\{{", regex::escape(&st))).unwrap();
        s = r.replace_all(&s, format!("{st}{{").as_str()).into_owned();
    }
    crate::util::rxc(r"([(,]\s*)&([A-Za-z_]\w*)\b")
        .unwrap()
        .replace_all(&s, "${1}&mut $2")
        .into_owned()
}

/// `strings.ToUpper(s)` などの標準ライブラリの呼び出しを、Rust の文字列メソッドにする(引数に入れ子の括弧が1段まで)。
fn go_strings(e: &str) -> String {
    let itoa = crate::util::rxc(r"\bstrconv\.Itoa\(((?:[^()]|\([^()]*\))*)\)").unwrap();
    let e = &itoa.replace_all(e, "(($1).to_string())").into_owned();
    let re = crate::util::rxc(r"\bstrings\.(ToUpper|ToLower|Contains|HasPrefix|HasSuffix|Repeat|TrimSpace|ReplaceAll|Fields|Split|Join|Index|Count|TrimPrefix|TrimSuffix)\(((?:[^()]|\([^()]*\))*)\)").unwrap();
    let mut s = e.to_string();
    for _ in 0..3 {
        let n = re
            .replace_all(&s, |m: &regex::Captures| {
                let a = split_args(&m[2]);
                let at = |k: usize| a.get(k).cloned().unwrap_or_default();
                match (&m[1], a.len()) {
                    ("ToUpper", 1) => format!("{}.to_uppercase()", at(0)),
                    ("ToLower", 1) => format!("{}.to_lowercase()", at(0)),
                    ("TrimSpace", 1) => format!("{}.trim()", at(0)),
                    ("Contains", 2) => format!("{}.contains({})", at(0), at(1)),
                    ("HasPrefix", 2) => format!("{}.starts_with({})", at(0), at(1)),
                    ("HasSuffix", 2) => format!("{}.ends_with({})", at(0), at(1)),
                    ("Repeat", 2) => format!("{}.repeat(({}) as usize)", at(0), at(1)),
                    ("Fields", 1) => format!("{}.split_whitespace().collect::<Vec<&str>>()", at(0)),
                    ("Split", 2) => format!("{}.split({}).collect::<Vec<&str>>()", at(0), at(1)),
                    ("Join", 2) => format!("{}.join({})", at(0), at(1)),
                    ("Index", 2) => format!(
                        "({}.find({}).map(|i| i as i32).unwrap_or(-1))",
                        at(0),
                        at(1)
                    ),
                    ("Count", 2) => format!("({}.matches({}).count() as i32)", at(0), at(1)),
                    ("TrimPrefix", 2) => {
                        format!("{}.strip_prefix({}).unwrap_or({})", at(0), at(1), at(0))
                    }
                    ("TrimSuffix", 2) => {
                        format!("{}.strip_suffix({}).unwrap_or({})", at(0), at(1), at(0))
                    }
                    ("ReplaceAll", 3) => format!("{}.replace({}, {})", at(0), at(1), at(2)),
                    _ => m[0].to_string(),
                }
            })
            .into_owned();
        if n == s {
            break;
        }
        s = n;
    }
    s
}

/// `fmt.Sprintf("..", a)` を `format!` に、`[]T{{..}, {..}}`(要素の型を省いた構造体スライス)を `vec![T{..}, T{..}]` にする。
fn go_sprintf_and_struct_slices(e: &str) -> String {
    let e = e.trim();
    if let Some(c) = crate::util::rxc(r"^fmt\.Sprintf\((.*)\)$")
        .unwrap()
        .captures(e)
    {
        let args = split_args(&c[1]);
        if !args.is_empty() && args[0].starts_with('"') {
            let (f, ok) = fmt_verbs(&args[0]);
            if ok {
                let rest: Vec<String> = args[1..].iter().map(|a| show_arg(a)).collect();
                let tail = if rest.is_empty() {
                    String::new()
                } else {
                    format!(", {}", rest.join(", "))
                };
                return format!("format!({f}{tail})");
            }
        }
    }
    if let Some(c) = crate::util::rxc(r"^\[\]([A-Z]\w*)\{(.*)\}$")
        .unwrap()
        .captures(e)
    {
        let elems = split_args(&c[2]);
        if !elems.is_empty() && elems.iter().all(|x| x.starts_with('{') && x.ends_with('}')) {
            let items: Vec<String> = elems.iter().map(|x| format!("{}{}", &c[1], x)).collect();
            return format!("vec![{}]", items.join(", "));
        }
    }
    e.to_string()
}

fn expr(e: &str) -> String {
    let e = &go_sprintf_and_struct_slices(e);
    let mut fixed_e = e.to_string();
    for (fnm, idxs) in FLOAT_PARAMS.with(|f| f.borrow().clone()) {
        if !fixed_e.contains(fnm.as_str()) {
            continue;
        } // the pattern needs the name itself; skipping keeps per-expression cost low on big repos
        let r = crate::util::rxc(&format!(
            r"\b{}\(((?:[^()]|\([^()]*\))*)\)",
            regex::escape(&fnm)
        ))
        .unwrap();
        fixed_e = r
            .replace_all(&fixed_e, |m: &regex::Captures| {
                let args: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        if idxs.contains(&i)
                            && !a.is_empty()
                            && a.chars().all(|c| c.is_ascii_digit())
                        {
                            format!("{a}.0")
                        } else {
                            a
                        }
                    })
                    .collect();
                format!("{fnm}({})", args.join(", "))
            })
            .into_owned();
    }
    for (fnm, idxs) in SLICE_PARAMS.with(|f| f.borrow().clone()) {
        if !fixed_e.contains(fnm.as_str()) {
            continue;
        }
        let r = crate::util::rxc(&format!(
            r"\b{}\(((?:[^()]|\([^()]*\))*)\)",
            regex::escape(&fnm)
        ))
        .unwrap();
        fixed_e = r
            .replace_all(&fixed_e, |m: &regex::Captures| {
                let args: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let is_ret_call = RET_SLICES
                            .with(|r| r.borrow().iter().any(|f| a.starts_with(&format!("{f}("))));
                        if idxs.contains(&i) && is_ret_call {
                            format!("&{a}")
                        } else {
                            a
                        }
                    })
                    .collect();
                format!("{fnm}({})", args.join(", "))
            })
            .into_owned();
    }
    for v in FVARS.with(|v| v.borrow().clone()) {
        if !fixed_e.contains(v.as_str()) {
            continue;
        }
        let a = crate::util::rxc(&format!(
            r"\b{}(\s*[*/+\-]\s*)(\d+)\b([^\.\w]|$)",
            regex::escape(&v)
        ))
        .unwrap();
        fixed_e = a
            .replace_all(&fixed_e, format!("{v}${{1}}${{2}}.0${{3}}").as_str())
            .into_owned();
        let b = crate::util::rxc(&format!(
            r"(^|[^\w\.])(\d+)(\s*[*/+\-]\s*){}\b",
            regex::escape(&v)
        ))
        .unwrap();
        fixed_e = b
            .replace_all(&fixed_e, format!("${{1}}${{2}}.0${{3}}{v}").as_str())
            .into_owned();
    }
    let ffields: Vec<String> = SFIELDS.with(|s| {
        s.borrow()
            .iter()
            .filter(|(_, _, t)| t == "float64")
            .map(|(_, f, _)| f.clone())
            .collect()
    });
    for f in ffields {
        if !fixed_e.contains(f.as_str()) {
            continue;
        }
        let r1 = crate::util::rxc(&format!(
            r"(\b\w+\.{}\s*[*/+\-]\s*)(\d+)\b([^\.\w]|$)",
            regex::escape(&f)
        ))
        .unwrap();
        fixed_e = r1.replace_all(&fixed_e, "${1}${2}.0${3}").into_owned();
        let r2 = crate::util::rxc(&format!(
            r"(^|[^\w\.])(\d+)(\s*[*/+\-]\s*\w+\.{}\b)",
            regex::escape(&f)
        ))
        .unwrap();
        fixed_e = r2.replace_all(&fixed_e, "${1}${2}.0${3}").into_owned();
    }
    fixed_e = crate::util::rxc(r"\blen\(os\.Args\)")
        .unwrap()
        .replace_all(&fixed_e, "(std::env::args().count() as i64)")
        .into_owned();
    fixed_e = crate::util::rxc(r"\bos\.Args\[1:\]")
        .unwrap()
        .replace_all(
            &fixed_e,
            "std::env::args().skip(1).collect::<Vec<String>>()",
        )
        .into_owned();
    fixed_e = crate::util::rxc(r"\bos\.Args\[(\d+)\]")
        .unwrap()
        .replace_all(&fixed_e, "std::env::args().nth($1).unwrap_or_default()")
        .into_owned();
    for s in SCANNERS.with(|s| s.borrow().clone()) {
        fixed_e = fixed_e.replace(&format!("{s}.Text()"), "__line.as_str()");
    }
    for b in BUILDERS.with(|b| b.borrow().clone()) {
        fixed_e = fixed_e
            .replace(&format!("{b}.WriteString("), &format!("{b}.push_str("))
            .replace(&format!("{b}.String()"), &format!("{b}.clone()"))
            .replace(&format!("{b}.Len()"), &format!("({b}.len() as i64)"));
    }
    fixed_e = crate::util::rxc(r"(^|[^\w\.:])(min|max)\(")
        .unwrap()
        .replace_all(&fixed_e, "${1}std::cmp::${2}(")
        .into_owned();
    let e = &fixed_e;
    let e = &go_strings(&go_errors(&go_literals(&go_ptrs(e))));
    let lit = crate::util::rxc(r"\[\](int|int64|float64|string|bool)\{([^{}]*)\}").unwrap();
    let e = lit.replace_all(e, |m: &regex::Captures| {
        if &m[1] == "float64" {
            let fixed: Vec<String> = split_args(&m[2])
                .iter()
                .map(|x| {
                    if !x.is_empty() && x.chars().all(|c| c.is_ascii_digit()) {
                        format!("{x}.0")
                    } else {
                        x.clone()
                    }
                })
                .collect();
            return format!("vec![{}]", fixed.join(", "));
        }
        if &m[1] == "string" {
            let fixed: Vec<String> = split_args(&m[2])
                .iter()
                .map(|x| {
                    if x.starts_with('"') {
                        format!("{x}.to_string()")
                    } else {
                        x.clone()
                    }
                })
                .collect();
            return format!("vec![{}]", fixed.join(", "));
        }
        format!("vec![{}]", &m[2])
    });
    let ln = crate::util::rxc(r"\blen\(([\w\.]+)\)").unwrap();
    let e = ln.replace_all(&e, "($1.len() as i64)");
    let mut e = e.to_string();
    let maps: Vec<(String, String)> = MAPS.with(|m| m.borrow().clone());
    for (n, z) in maps {
        if !e.contains(n.as_str()) {
            continue;
        }
        let r = crate::util::rxc(&format!(r"\b{}\[([^\[\]]+)\]", regex::escape(&n))).unwrap();
        e = r
            .replace_all(
                &e,
                format!("{n}.get(&($1)).copied().unwrap_or({z})").as_str(),
            )
            .into_owned();
    }
    let ix = crate::util::rxc(r"(\w+)\[([^\[\]]+)\]").unwrap();
    let e = ix.replace_all(&e, "$1[($2) as usize]");
    let c = crate::util::rxc(r"\b(float64|int64|int)\(([^()]*)\)").unwrap();
    let mut s = e.to_string();
    let names = SLICES.with(|n| n.borrow().clone());
    for n in names {
        if !s.contains(n.as_str()) {
            continue;
        }
        let r = crate::util::rxc(&format!(r"([(,]\s*){}\s*([,)])", regex::escape(&n))).unwrap();
        for _ in 0..2 {
            s = r
                .replace_all(&s, format!("${{1}}&{n}${{2}}").as_str())
                .into_owned();
        }
    }
    for _ in 0..4 {
        let n = c.replace_all(&s, |m: &regex::Captures| {
            let to = if &m[1] == "float64" { "f64" } else { "i64" };
            format!("({} as {})", &m[2], to)
        });
        if n == s {
            break;
        }
        s = n.into_owned();
    }
    s
}

fn split_args(a: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut q) = (Vec::new(), String::new(), 0i32, false);
    for ch in a.chars() {
        match ch {
            '"' => {
                q = !q;
                cur.push(ch)
            }
            '(' | '[' | '{' if !q => {
                depth += 1;
                cur.push(ch)
            }
            ')' | ']' | '}' if !q => {
                depth -= 1;
                cur.push(ch)
            }
            ',' if !q && depth == 0 => out.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn fmt_verbs(f: &str) -> (String, bool) {
    let v = crate::util::rxc(r"%\+v|%(\.\d+)?[dvsfq]|%%").unwrap();
    let mut ok = true;
    let out = v.replace_all(f, |m: &regex::Captures| {
        let t = &m[0];
        if t == "%%" {
            return "%".to_string();
        }
        if t == "%+v" {
            return "{:#}".to_string();
        }
        if t.ends_with('q') {
            ok = false;
        }
        match m.get(1) {
            Some(p) => format!("{{:{}}}", p.as_str()),
            None => "{}".to_string(),
        }
    });
    (out.into_owned(), ok)
}

/// 関数の中の `defer 文` を取り除き、関数の最後(最後が `return` ならその直前)へ逆順に並べ直す。
/// 途中の `return`・パニックでは実行されない(近似)。関数の本体の直下(入れ子の外)にある1行の `defer` だけが対象。
fn expand_defers(src: &str) -> String {
    let head = crate::util::rxc(r"^func\b.*\{$").unwrap();
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !head.is_match(lines[i].trim_end()) || !lines[i].starts_with("func") {
            out.push(lines[i].to_string());
            i += 1;
            continue;
        }
        let (mut depth, mut end) = (0i32, lines.len() - 1);
        for (k, l) in lines.iter().enumerate().skip(i) {
            depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            if depth == 0 {
                end = k;
                break;
            }
        }
        let mut defers: Vec<String> = Vec::new();
        let mut body: Vec<String> = Vec::new();
        let mut d = 1i32;
        let mut k = i + 1;
        while k < end {
            let l = lines[k];
            let tl = l.trim();
            if d == 1 && tl.starts_with("defer ") && !tl.contains('{') {
                defers.push(format!("\t{}", tl.trim_start_matches("defer ").trim()));
                k += 1;
                continue;
            }
            // `defer func() { .. }()`(複数行)は、本体を `if true { .. }` のブロックにして最後へ
            if d == 1 && tl == "defer func() {" {
                let mut depth = 1i32;
                let mut j = k + 1;
                let mut blk = vec!["\tif true {".to_string()];
                while j < end {
                    depth +=
                        lines[j].matches('{').count() as i32 - lines[j].matches('}').count() as i32;
                    if depth == 0 {
                        break;
                    }
                    blk.push(lines[j].to_string());
                    j += 1;
                }
                blk.push("\t}".to_string());
                defers.push(blk.join("\n"));
                k = j + 1;
                continue;
            }
            d += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            body.push(l.to_string());
            k += 1;
        }
        out.push(lines[i].to_string());
        if defers.is_empty() {
            out.extend(body);
        } else {
            defers.reverse();
            let last_ret = body.last().is_some_and(|l| l.trim().starts_with("return"));
            let cut = if last_ret { body.len() - 1 } else { body.len() };
            out.extend(body[..cut].iter().cloned());
            out.extend(defers);
            out.extend(body[cut..].iter().cloned());
        }
        out.push(lines[end].to_string());
        i = end + 1;
    }
    out.join("\n") + "\n"
}

/// Go の `switch`(式あり・式なし)を `if / else if / else` に直す。Go は落ち込まないので、そのまま連鎖にできる。
/// `fallthrough` を含むもの、`case` の外で `{` を開く複雑なものは元のまま残す。
fn expand_go_switch(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let head = crate::util::rxc(r"^(\s*)switch\s*(.*?)\s*\{$").unwrap();
    let case = crate::util::rxc(r"^\s*case\s+(.+?)\s*:$").unwrap();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(h) = head.captures(lines[i]) else {
            out.push_str(lines[i]);
            out.push('\n');
            i += 1;
            continue;
        };
        let (mut depth, mut end) = (0i32, None);
        for (k, l) in lines.iter().enumerate().skip(i) {
            depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            if depth == 0 {
                end = Some(k);
                break;
            }
        }
        let Some(end) = end else {
            out.push_str(lines[i]);
            out.push('\n');
            i += 1;
            continue;
        };
        let inner = &lines[i + 1..end];
        if inner.iter().any(|l| l.trim() == "fallthrough")
            || h[2].contains(":=")
            || h[2].contains(';')
        {
            for l in &lines[i..=end] {
                out.push_str(l);
                out.push('\n');
            }
            i = end + 1;
            continue;
        }
        let subject = h[2].trim().to_string();
        let ind = h[1].to_string();
        let mut arms: Vec<(Option<String>, Vec<String>)> = Vec::new();
        let mut d = 0i32;
        for l in inner {
            let t = l.trim();
            if d == 0 && (case.is_match(l) || t == "default:") {
                let cond = case.captures(l).map(|c| {
                    let parts: Vec<String> =
                        c[1].split(',').map(|x| x.trim().to_string()).collect();
                    if subject.is_empty() {
                        parts.join(" || ")
                    } else {
                        parts
                            .iter()
                            .map(|v| format!("{subject} == {v}"))
                            .collect::<Vec<_>>()
                            .join(" || ")
                    }
                });
                arms.push((cond, Vec::new()));
                continue;
            }
            d += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            if let Some(a) = arms.last_mut() {
                a.1.push(t.to_string());
            }
        }
        // default は最後に回す
        arms.sort_by_key(|a| a.0.is_none());
        for (k, (cond, body)) in arms.iter().enumerate() {
            match (k, cond) {
                (0, Some(c)) => out.push_str(&format!("{ind}if {c} {{\n")),
                (_, Some(c)) => out.push_str(&format!("{ind}}} else if {c} {{\n")),
                (0, None) => out.push_str(&format!("{ind}{{\n")),
                (_, None) => out.push_str(&format!("{ind}}} else {{\n")),
            }
            for b in body {
                out.push_str(&format!("{b}\n"));
            }
        }
        out.push_str(&format!("{ind}}}\n"));
        i = end + 1;
    }
    out
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    GSTRS.with(|g| g.borrow_mut().clear());
    let expanded = expand_defers(&expand_go_switch(src));
    let src = expanded.as_str();
    let func = crate::util::rxc(r"^func\s+(\w+)\((.*?)\)\s*(\([^)]*\)|[\w\.\[\]]*)\s*\{$").unwrap();
    let method =
        crate::util::rxc(r"^func\s+\((\w+)\s+(\*?)(\w+)\)\s+(\w+)\((.*?)\)\s*([\w\.]*)\s*\{$")
            .unwrap();
    let define = crate::util::rxc(r"^(\w+)\s*:=\s*(.+)$").unwrap();
    let var = crate::util::rxc(r"^var\s+(\w+)\s+(\w+)(?:\s*=\s*(.+))?$").unwrap();
    let for3 =
        crate::util::rxc(r"^for\s+(\w+)\s*:=\s*(.+?);\s*(.+?);\s*(\w+)(\+\+|--)\s*\{$").unwrap();
    let print = crate::util::rxc(r"^fmt\.(Println|Printf|Print)\((.*)\)$").unwrap();
    let incr = crate::util::rxc(r"^([\w\.]+)(\+\+|--)$").unwrap();
    let mut out = String::from("#![allow(unused_mut, unused_variables, unused_parens)]\n");
    let mut stack: Vec<String> = Vec::new(); // 閉じる `}` のときに足す後処理
    let mut in_import = false;
    STRUCTS.with(|s| s.borrow_mut().clear());
    BUILDERS.with(|b| b.borrow_mut().clear());
    SCANNERS.with(|b| b.borrow_mut().clear());
    READERS.with(|b| b.borrow_mut().clear());
    FVARS.with(|b| b.borrow_mut().clear());
    FLOAT_PARAMS.with(|f| f.borrow_mut().clear());
    RET_SLICES.with(|f| f.borrow_mut().clear());
    SLICE_PARAMS.with(|f| f.borrow_mut().clear());
    for c in crate::util::rxc(r"(?m)^func\s+(\w+)\((.*?)\)\s*(\([^)]*\)|[\w\.\[\]\*]*)\s*\{$")
        .unwrap()
        .captures_iter(src)
    {
        if c[3]
            .strip_prefix("[]")
            .is_some_and(|e| ty(e).is_some_and(|x| x != "&str"))
        {
            RET_SLICES.with(|f| f.borrow_mut().push(c[1].to_string()));
        }
        let sidx: Vec<usize> = split_args(&c[2])
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.split_whitespace()
                    .nth(1)
                    .is_some_and(|t| t.starts_with("[]"))
            })
            .map(|(i, _)| i)
            .collect();
        if !sidx.is_empty() {
            SLICE_PARAMS.with(|f| f.borrow_mut().push((c[1].to_string(), sidx)));
        }
        let fidx: Vec<usize> = split_args(&c[2])
            .iter()
            .enumerate()
            .filter(|(_, p)| p.split_whitespace().nth(1) == Some("float64"))
            .map(|(i, _)| i)
            .collect();
        if !fidx.is_empty() {
            FLOAT_PARAMS.with(|f| f.borrow_mut().push((c[1].to_string(), fidx)));
        }
    }
    MAPS.with(|m| m.borrow_mut().clear());
    let blocks = crate::util::rxc(r"(?s)type\s+(\w+)\s+struct\s*\{(.*?)\n\}").unwrap();
    let mut copy_ok: Vec<(String, bool)> = Vec::new();
    for b in blocks.captures_iter(src) {
        STRUCTS.with(|s| s.borrow_mut().push(b[1].to_string()));
        copy_ok.push((
            b[1].to_string(),
            !b[2].contains("string") && !b[2].contains("[]"),
        ));
    }
    // 入れ子の構造体が Copy でなければ、外側も Copy にしない(何度か回して伝える)
    for _ in 0..3 {
        for b in blocks.captures_iter(src) {
            let nested_non_copy = copy_ok.iter().any(|(n, ok)| {
                !*ok && b[2]
                    .lines()
                    .any(|l| l.split_whitespace().nth(1) == Some(n.as_str()))
            });
            if nested_non_copy {
                if let Some(e) = copy_ok.iter_mut().find(|(n, _)| n == &b[1]) {
                    e.1 = false;
                }
            }
        }
    }
    IFACES.with(|s| s.borrow_mut().clear());
    IFACE_PARAMS.with(|s| s.borrow_mut().clear());
    SFIELDS.with(|s| s.borrow_mut().clear());
    let iblocks = crate::util::rxc(r"(?s)type\s+(\w+)\s+interface\s*\{(.*?)\n\}").unwrap();
    let imeth = crate::util::rxc(r"^(\w+)\((.*?)\)\s*([\w\.]*)$").unwrap();
    let mut ifaces: Vec<(String, Vec<(String, String, String)>)> = Vec::new();
    for b in iblocks.captures_iter(src) {
        IFACES.with(|s| s.borrow_mut().push(b[1].to_string()));
        let ms = b[2]
            .lines()
            .filter_map(|l| {
                imeth
                    .captures(l.trim())
                    .map(|c| (c[1].to_string(), c[2].to_string(), c[3].to_string()))
            })
            .collect();
        ifaces.push((b[1].to_string(), ms));
    }
    for b in blocks.captures_iter(src) {
        for l in b[2].lines() {
            let parts: Vec<&str> = l.split_whitespace().collect();
            if parts.len() == 2 {
                SFIELDS.with(|s| {
                    s.borrow_mut().push((
                        b[1].to_string(),
                        parts[0].to_string(),
                        parts[1].to_string(),
                    ))
                });
            }
        }
    }
    let fsig = crate::util::rxc(r"(?m)^func\s+(\w+)\((.*?)\)").unwrap();
    for c in fsig.captures_iter(src) {
        let idxs: Vec<usize> = split_args(&c[2])
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.split_whitespace()
                    .nth(1)
                    .is_some_and(|t| IFACES.with(|s| s.borrow().iter().any(|x| x == t)))
            })
            .map(|(i, _)| i)
            .collect();
        if !idxs.is_empty() {
            IFACE_PARAMS.with(|s| s.borrow_mut().push((c[1].to_string(), idxs)));
        }
    }
    let mut in_iface = false;
    let tiface = crate::util::rxc(r"^type\s+(\w+)\s+interface\s*\{$").unwrap();
    let mut in_struct = false;
    let mut cur_struct: (String, Vec<String>) = (String::new(), Vec::new());
    let tstruct = crate::util::rxc(r"^type\s+(\w+)\s+struct\s*\{$").unwrap();
    let sfield = crate::util::rxc(r"^(\w+)\s+(\w+|\[\]\w+)$").unwrap();
    for (i, raw) in src.lines().enumerate() {
        let l = raw.trim();
        let todo = |rep: &mut Vec<String>, out: &mut String, why: &str| {
            rep.push(format!("{name}:{}: TODO(go2rust) {why}: {l}", i + 1));
            out.push_str(&format!("// TODO(go2rust) {why}: {l}\n"));
        };
        if l.is_empty() {
            out.push('\n');
            continue;
        }
        if in_iface {
            if l == "}" {
                in_iface = false;
                out.push_str("}\n");
            } else if let Some(c) = imeth.captures(l) {
                let mut ps = Vec::new();
                let mut ok = true;
                for p in split_args(&c[2]) {
                    let parts: Vec<&str> = p.split_whitespace().collect();
                    match (parts.len() == 2, parts.get(1).and_then(|t| pty(t))) {
                        (true, Some(t)) => ps.push(format!("{}: {t}", parts[0])),
                        _ => ok = false,
                    }
                }
                let rt = if c[3].trim().is_empty() {
                    Some(String::new())
                } else {
                    pty(c[3].trim())
                };
                match (ok, rt) {
                    (true, Some(rt)) => {
                        let r = if rt.is_empty() {
                            String::new()
                        } else {
                            format!(" -> {rt}")
                        };
                        let sep = if ps.is_empty() {
                            String::new()
                        } else {
                            format!(", {}", ps.join(", "))
                        };
                        out.push_str(&format!("fn {}(&self{sep}){r};\n", &c[1]));
                    }
                    _ => todo(rep, &mut out, "対応外のインターフェースのメソッド"),
                }
            } else {
                todo(rep, &mut out, "対応外のインターフェースの行");
            }
            continue;
        }
        if let Some(c) = tiface.captures(l) {
            out.push_str(&format!("trait {} {{\n", &c[1]));
            in_iface = true;
            continue;
        }
        if in_struct {
            if l == "}" {
                in_struct = false;
                out.push_str("}\n");
                // `fmt.Println(p)` / `%v` と同じ `{a b c}` の形で表示できるようにする
                let (sn, sf) = std::mem::take(&mut cur_struct);
                if !sn.is_empty() {
                    let fmt_str = format!("{{{{{}}}}}", vec!["{}"; sf.len()].join(" "));
                    let args: Vec<String> = sf.iter().map(|f| match f.strip_prefix("[]") {
                        Some(n) => format!("format!(\"[{{}}]\", self.{n}.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(\" \"))"),
                        None => format!("self.{f}"),
                    }).collect();
                    let named_fmt = format!(
                        "{{{{{}}}}}",
                        sf.iter()
                            .map(|n| format!("{}:{{:#}}", n.trim_start_matches("[]")))
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                    let body = if sf.is_empty() {
                        "write!(f, \"{{}}\")".to_string()
                    } else {
                        format!("if f.alternate() {{ write!(f, \"{named_fmt}\", {a}) }} else {{ write!(f, \"{fmt_str}\", {a}) }}", a = args.join(", "))
                    };
                    out.push_str(&format!("impl std::fmt::Display for {sn} {{\nfn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {{\n{body}\n}}\n}}\n"));
                }
            } else if let Some(c) = sfield.captures(l) {
                cur_struct.1.push(c[1].to_string());
                if let Some(e) = crate::util::rxc(r"^\[\](int|int64|float64|bool)$")
                    .unwrap()
                    .captures(&c[2])
                {
                    let et = match &e[1] {
                        "float64" => "f64",
                        "bool" => "bool",
                        _ => "i64",
                    };
                    if let Some(last) = cur_struct.1.last_mut() {
                        *last = format!("[]{}", &c[1]);
                    }
                    out.push_str(&format!("    {}: Vec<{et}>,\n", &c[1]));
                    continue;
                }
                if STRUCTS.with(|s| s.borrow().iter().any(|x| x == &c[2])) {
                    out.push_str(&format!("    {}: {},\n", &c[1], &c[2]));
                    continue;
                }
                match ty(&c[2]) {
                    Some("&str") => out.push_str(&format!("    {}: String,\n", &c[1])),
                    Some(t) => out.push_str(&format!("    {}: {t},\n", &c[1])),
                    None => todo(rep, &mut out, "対応外のフィールド型"),
                }
            } else {
                todo(rep, &mut out, "対応外のフィールド");
            }
            continue;
        }
        if let Some(c) = tstruct.captures(l) {
            let copy = copy_ok.iter().any(|(n, ok)| n == &c[1] && *ok);
            let d = if copy {
                "Clone, Copy, Debug"
            } else {
                "Clone, Debug"
            };
            out.push_str(&format!("#[derive({d})]\nstruct {} {{\n", &c[1]));
            cur_struct = (c[1].to_string(), Vec::new());
            in_struct = true;
            continue;
        }
        if in_import {
            if l == ")" {
                in_import = false;
            }
            continue;
        }
        if l.starts_with("package ") || l.starts_with("import \"") {
            continue;
        }
        if l == "import (" {
            in_import = true;
            continue;
        }
        if l.starts_with("//") {
            out.push_str(&format!("{l}\n"));
            continue;
        }
        if let Some(c) = method.captures(l) {
            FVARS.with(|v| v.borrow_mut().clear());
            let (recv, star, tname, mname) = (&c[1], &c[2], &c[3], &c[4]);
            let mut params = Vec::new();
            let mut ok = true;
            for p in split_args(&c[5]) {
                let parts: Vec<&str> = p.split_whitespace().collect();
                match (parts.len() == 2, parts.get(1).and_then(|t| pty(t))) {
                    (true, Some(t)) => params.push(format!("{}: {t}", parts[0])),
                    _ => ok = false,
                }
            }
            let ret = c[6].trim();
            let rt = if ret.is_empty() {
                Some(String::new())
            } else {
                pty(ret)
            };
            match (
                ok,
                rt,
                STRUCTS.with(|s| s.borrow().iter().any(|x| x == tname)),
            ) {
                (true, Some(rt), true) => {
                    let r = if rt.is_empty() {
                        String::new()
                    } else {
                        format!(" -> {rt}")
                    };
                    let sf = if star == "*" { "&mut self" } else { "&self" };
                    let sep = if params.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", params.join(", "))
                    };
                    out.push_str(&format!(
                        "impl {tname} {{\nfn {mname}({sf}{sep}){r} {{\nlet {recv} = self;\n"
                    ));
                    stack.push("\u{1}impl".to_string());
                }
                _ => {
                    todo(rep, &mut out, "対応外のメソッド");
                    out.push_str("fn __todo_method() {\n");
                    stack.push(String::new());
                }
            }
            continue;
        }
        if let Some(c) = func.captures(l) {
            FVARS.with(|v| v.borrow_mut().clear());
            let mut params = Vec::new();
            let mut bad = false;
            // `a, b int` のように型を共有する書き方も受ける
            let mut pending: Vec<String> = Vec::new();
            for p in split_args(&c[2]) {
                let parts: Vec<&str> = p.split_whitespace().collect();
                if parts.len() == 1 {
                    pending.push(parts[0].to_string());
                } else if parts.len() >= 3 && parts[1].starts_with("func(") {
                    match pty(p
                        .trim()
                        .split_once(char::is_whitespace)
                        .map(|x| x.1.trim())
                        .unwrap_or(""))
                    {
                        Some(t) => params.push(format!("{}: {t}", parts[0])),
                        None => bad = true,
                    }
                } else if parts.len() == 2 {
                    if parts[1] == "float64" {
                        FVARS.with(|v| {
                            let mut v = v.borrow_mut();
                            v.extend(pending.iter().cloned());
                            v.push(parts[0].to_string());
                        });
                    }
                    match pty(parts[1]) {
                        Some(t) => {
                            for n in pending.drain(..) {
                                params.push(format!("{n}: {t}"));
                            }
                            params.push(format!("{}: {t}", parts[0]));
                        }
                        None => bad = true,
                    }
                } else {
                    bad = true;
                }
            }
            let ret = c[3].trim();
            let rt = if ret.is_empty() {
                Some(String::new())
            } else if let Some(inner) = ret.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
                let ts: Vec<Option<String>> = inner.split(',').map(pty).collect();
                if ts.iter().all(|t| t.is_some()) {
                    Some(format!(
                        "({})",
                        ts.into_iter().flatten().collect::<Vec<_>>().join(", ")
                    ))
                } else {
                    None
                }
            } else if let Some(el) = ret
                .strip_prefix("[]")
                .and_then(|e| ty(e))
                .filter(|x| *x != "&str")
            {
                Some(format!("Vec<{el}>"))
            } else {
                pty(ret)
            };
            if bad || !pending.is_empty() || rt.is_none() {
                todo(rep, &mut out, "対応外の関数シグネチャ");
                stack.push(String::new());
                out.push_str("fn __todo() {\n");
                continue;
            }
            let rt = rt.unwrap().replace("&str", "&'static str");
            let r = if rt.is_empty() {
                String::new()
            } else {
                format!(" -> {rt}")
            };
            out.push_str(&format!("fn {}({}){r} {{\n", &c[1], params.join(", ")));
            stack.push(String::new());
            continue;
        }
        if let Some(c) =
            crate::util::rxc(r"^(\w+)\s*:=\s*func\(([^()]*)\)\s*(\w*)\s*\{\s*return\s+(.+?)\s*\}$")
                .unwrap()
                .captures(l)
        {
            let ps: Option<Vec<String>> = split_args(&c[2])
                .iter()
                .map(|x| {
                    let q: Vec<&str> = x.split_whitespace().collect();
                    (q.len() == 2)
                        .then(|| ty(q[1]))
                        .flatten()
                        .map(|t| format!("{}: {t}", q[0]))
                })
                .collect();
            let r = if c[3].is_empty() {
                Some(String::new())
            } else {
                ty(&c[3]).map(|y| format!(" -> {}", if y == "&str" { "String" } else { y }))
            };
            if let (Some(ps), Some(r)) = (ps, r) {
                let body = if r.contains("f64") || ps.iter().any(|x| x.ends_with(": f64")) {
                    floatify(&expr(&c[4]))
                } else {
                    expr(&c[4])
                };
                out.push_str(&format!(
                    "let {} = |{}|{r} {{ {} }};\n",
                    &c[1],
                    ps.join(", "),
                    body
                ));
                continue;
            }
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\s*:=\s*func\(([^()]*)\)\s*(\w*)\s*\{$")
            .unwrap()
            .captures(l)
        {
            let ps: Option<Vec<String>> = split_args(&c[2])
                .iter()
                .map(|x| {
                    let q: Vec<&str> = x.split_whitespace().collect();
                    (q.len() == 2)
                        .then(|| ty(q[1]))
                        .flatten()
                        .map(|t| format!("{}: {t}", q[0]))
                })
                .collect();
            let r = if c[3].is_empty() {
                Some(String::new())
            } else {
                ty(&c[3]).map(|y| format!(" -> {}", if y == "&str" { "String" } else { y }))
            };
            if let (Some(ps), Some(r)) = (ps, r) {
                out.push_str(&format!("let mut {} = |{}|{r} {{\n", &c[1], ps.join(", ")));
                stack.push("\u{4}closure".to_string());
                continue;
            }
        }
        if let Some(c) = for3.captures(l) {
            // 更新を条件の評価の側に入れて、`continue` でも更新が飛ばないようにする
            let op = if &c[5] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{{ let mut {} = {}; let mut __first = true; while {{ if !__first {{ {} {op} 1; }} __first = false; {} }} {{\n", &c[1], expr(&c[2]), &c[4], expr(&c[3])));
            stack.push("} ".to_string());
            continue;
        }
        if crate::util::rxc(r"^for\s+(\w+)\.Scan\(\)\s*\{$")
            .unwrap()
            .captures(l)
            .is_some_and(|c| SCANNERS.with(|s| s.borrow().iter().any(|x| x == &c[1])))
        {
            out.push_str(
                "for __line in std::io::stdin().lines().map(|l| l.unwrap_or_default()) {\n",
            );
            stack.push(String::new());
            continue;
        }
        if l == "for {" {
            out.push_str("loop {\n");
            stack.push(String::new());
            continue;
        }
        let rng = crate::util::rxc(r#"^for\s+(\w+)\s*,\s*(\w+)\s*:=\s*range\s+([\w\.]+|"[^"]*"|strings\.\w+\([^{}]*\))\s*\{$"#).unwrap();
        if let Some(c) = rng.captures(l) {
            let (i, v) = (&c[1], &c[2]);
            let sl_owned = if c[3].starts_with("strings.") {
                go_strings(&c[3])
            } else {
                c[3].to_string()
            };
            let sl = sl_owned.as_str();
            if (sl.starts_with('"') && sl.ends_with('"') && !sl.contains("."))
                || GSTRS.with(|g| g.borrow().iter().any(|x| x == sl))
            {
                match (i == "_", v == "_") {
                    (true, false) => out.push_str(&format!("for {v} in {sl}.chars().map(|b| b as i64) {{\n")),
                    (false, true) => out.push_str(&format!("for ({i}, _) in {sl}.char_indices().map(|(a, b)| (a as i64, b)) {{\n")),
                    (false, false) => out.push_str(&format!("for ({i}, {v}) in {sl}.char_indices().map(|(a, b)| (a as i64, b as i64)) {{\n")),
                    _ => out.push_str(&format!("for _ in {sl}.chars() {{\n")),
                }
                stack.push(String::new());
                continue;
            }
            if map_zero(sl).is_some() {
                let it = format!("{sl}.iter().map(|(a, b)| (a.clone(), b.clone()))");
                match (i == "_", v == "_") {
                    (false, false) => out.push_str(&format!("for ({i}, {v}) in {it} {{\n")),
                    (false, true) => out.push_str(&format!("for ({i}, _) in {it} {{\n")),
                    (true, false) => out.push_str(&format!("for (_, {v}) in {it} {{\n")),
                    _ => out.push_str(&format!("for _ in {it} {{\n")),
                }
                stack.push(String::new());
                continue;
            }
            match (i == "_", v == "_") {
                (true, false) => out.push_str(&format!("for {v} in {sl}.iter().cloned() {{
")),
                (false, true) => out.push_str(&format!("for {i} in 0..({sl}.len() as i64) {{
")),
                (false, false) => out.push_str(&format!("for ({i}, {v}) in {sl}.iter().cloned().enumerate().map(|(a, b)| (a as i64, b)) {{
")),
                _ => out.push_str(&format!("for _ in {sl}.iter() {{
")),
            }
            stack.push(String::new());
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^for\s+(\w+)\s*:=\s*range\s+(\w+)\s*\{$")
            .unwrap()
            .captures(l)
        {
            let (k, s) = (&c[1], &c[2]);
            if map_zero(s).is_some() {
                out.push_str(&format!("for {k} in {s}.keys().cloned() {{\n"));
            } else if s.chars().all(|ch| ch.is_ascii_digit()) {
                out.push_str(&format!("for {k} in 0..{s} {{\n"));
            } else {
                out.push_str(&format!("for {k} in 0..({s}.len() as i64) {{\n"));
            }
            stack.push(String::new());
            continue;
        }
        if let Some(rest) = l.strip_prefix("for ") {
            if let Some(cond) = rest.strip_suffix('{') {
                if !cond.contains(":=") && !cond.contains("range") {
                    out.push_str(&format!("while {} {{\n", expr(cond.trim())));
                    stack.push(String::new());
                    continue;
                }
            }
            todo(rep, &mut out, "対応外の for");
            out.push_str("{\n");
            stack.push(String::new());
            continue;
        }
        if l == "} else {" {
            out.push_str("} else {\n");
            continue;
        }
        if let Some(rest) = l.strip_prefix("} else if ") {
            out.push_str(&format!(
                "}} else if {} {{\n",
                expr(rest.trim_end_matches('{').trim())
            ));
            continue;
        }
        if let Some(rest) = l.strip_prefix("if ") {
            if let Some(cond) = rest.strip_suffix('{') {
                if !cond.contains(":=") {
                    out.push_str(&format!("if {} {{\n", expr(cond.trim())));
                    stack.push(String::new());
                    continue;
                }
            }
            todo(rep, &mut out, "対応外の if");
            out.push_str("{\n");
            stack.push(String::new());
            continue;
        }
        if let Some(c) =
            crate::util::rxc(r"^sort\.Slice\((\w+),\s*func\((\w+),\s*(\w+)\s+int\)\s*bool\s*\{$")
                .unwrap()
                .captures(l)
        {
            out.push_str(&format!(
                "{{\nlet less = |{}: usize, {}: usize| -> bool {{\n",
                &c[2], &c[3]
            ));
            stack.push(format!("\u{2}{}", &c[1]));
            continue;
        }
        if l == "})" {
            let post = stack.pop().unwrap_or_default();
            if let Some(xs) = post.strip_prefix('\u{2}') {
                out.push_str(&format!(
                    "}};\nlet mut __idx: Vec<usize> = (0..{xs}.len()).collect();\n__idx.sort_by(|&a, &b| if less(a, b) {{ std::cmp::Ordering::Less }} else if less(b, a) {{ std::cmp::Ordering::Greater }} else {{ std::cmp::Ordering::Equal }});\nlet __new: Vec<_> = __idx.iter().map(|&k| {xs}[k].clone()).collect();\n{xs} = __new;\n}}\n"
                ));
            } else {
                out.push_str(&post);
                out.push_str("});\n");
            }
            continue;
        }
        if l == "}" {
            let post = stack.pop().unwrap_or_default();
            if post == "\u{1}impl" {
                out.push_str("}\n}\n");
            } else if post == "\u{4}closure" {
                out.push_str("};\n");
            } else {
                out.push_str(&post);
                out.push_str("}\n");
            }
            continue;
        }
        if let Some(c) = print.captures(l) {
            let args = split_args(&c[2]);
            match &c[1] {
                "Printf" if !args.is_empty() && args[0].starts_with('"') => {
                    let (f, ok) = fmt_verbs(&args[0]);
                    if ok {
                        let f = f
                            .strip_suffix("\\n\"")
                            .map(|s| format!("{s}\""))
                            .unwrap_or(f);
                        let nl = args[0].ends_with("\\n\"");
                        let m = if nl { "println" } else { "print" };
                        let rest: Vec<String> = args[1..].iter().map(|a| show_arg(a)).collect();
                        let tail = if rest.is_empty() {
                            String::new()
                        } else {
                            format!(", {}", rest.join(", "))
                        };
                        out.push_str(&format!("{m}!({f}{tail});\n"));
                    } else {
                        todo(rep, &mut out, "対応外の書式");
                    }
                }
                "Println" | "Print" => {
                    let n = args.len();
                    let f = vec!["{}"; n].join(" ");
                    let rest: Vec<String> = args.iter().map(|a| show_arg(a)).collect();
                    let m = if &c[1] == "Println" {
                        "println"
                    } else {
                        "print"
                    };
                    if n == 0 {
                        out.push_str(&format!("{m}!();\n"));
                    } else {
                        out.push_str(&format!("{m}!(\"{f}\", {});\n", rest.join(", ")));
                    }
                }
                _ => todo(rep, &mut out, "対応外の出力"),
            }
            continue;
        }
        let vslice = crate::util::rxc(r"^var\s+(\w+)\s+\[\](\w+)$").unwrap();
        if let Some(c) = vslice.captures(l) {
            match ty(&c[2]) {
                Some(t) => {
                    note_slice(&c[1]);
                    out.push_str(&format!(
                        "let mut {}: Vec<{t}> = Vec::new();
",
                        &c[1]
                    ))
                }
                None => todo(rep, &mut out, "対応外の型"),
            }
            continue;
        }
        if let Some(c) = var.captures(l) {
            match ty(&c[2]) {
                Some(t) => {
                    let init = c
                        .get(3)
                        .map(|m| expr(m.as_str()))
                        .unwrap_or_else(|| match t {
                            "f64" => "0.0".into(),
                            "bool" => "false".into(),
                            "&str" => "\"\"".into(),
                            _ => "0".into(),
                        });
                    if t == "f64" {
                        FVARS.with(|v| v.borrow_mut().push(c[1].to_string()));
                    }
                    if t == "&str" {
                        GSTRS.with(|g| g.borrow_mut().push(c[1].to_string()));
                    }
                    out.push_str(&format!("let mut {}: {t} = {init};\n", &c[1]));
                }
                None => todo(rep, &mut out, "対応外の型"),
            }
            continue;
        }
        let mapdef = crate::util::rxc(r"^(\w+)\s*:=\s*map\[(\w+)\](\w+)\{(.*)\}$").unwrap();
        if let Some(c) = mapdef.captures(l) {
            match (ty(&c[2]), ty(&c[3])) {
                (Some(kt), Some(vt)) => {
                    note_map(&c[1], vt);
                    let mut items = Vec::new();
                    for it in split_args(&c[4]) {
                        match it.split_once(':') {
                            Some((k, v)) => {
                                items.push(format!("({}, {})", expr(k.trim()), expr(v.trim())))
                            }
                            None => items.push("__bad".into()),
                        }
                    }
                    out.push_str(&format!(
                        "let mut {}: std::collections::HashMap<{kt}, {vt}> = std::collections::HashMap::from([{}]);\n",
                        &c[1],
                        items.join(", ")
                    ));
                }
                _ => todo(rep, &mut out, "対応外のマップ型"),
            }
            continue;
        }
        let mapok = crate::util::rxc(r"^(\w+)\s*,\s*(\w+)\s*:=\s*(\w+)\[(.+)\]$").unwrap();
        if let Some(c) = mapok.captures(l) {
            if let Some(z) = map_zero(&c[3]) {
                out.push_str(&format!(
                    "let __o = {m}.get(&({k})).copied();\nlet mut {ok} = __o.is_some();\nlet mut {v} = __o.unwrap_or({z});\n",
                    m = &c[3],
                    k = expr(&c[4]),
                    ok = &c[2],
                    v = &c[1]
                ));
                continue;
            }
        }
        let del = crate::util::rxc(r"^delete\((\w+),\s*(.+)\)$").unwrap();
        if let Some(c) = del.captures(l) {
            if map_zero(&c[1]).is_some() {
                out.push_str(&format!("{}.remove(&({}));\n", &c[1], expr(&c[2])));
                continue;
            }
        }
        let idx = crate::util::rxc(r"^(\w+)\[(.+?)\]\s*(\+\+|--|[+\-*/%]?=)\s*(.*)$").unwrap();
        if let Some(c) = idx.captures(l) {
            let (n, k, op, rhs) = (&c[1], expr(&c[2]), &c[3], c[4].trim());
            if let Some(z) = map_zero(n) {
                match op {
                    "=" => out.push_str(&format!("{n}.insert({k}, {});\n", expr(rhs))),
                    "++" | "--" => {
                        let o = if op == "++" { "+=" } else { "-=" };
                        out.push_str(&format!("*{n}.entry({k}).or_insert({z}) {o} 1;\n"));
                    }
                    _ => out.push_str(&format!(
                        "*{n}.entry({k}).or_insert({z}) {op} {};\n",
                        expr(rhs)
                    )),
                }
            } else {
                match op {
                    "++" | "--" => {
                        let o = if op == "++" { "+=" } else { "-=" };
                        out.push_str(&format!("{n}[({k}) as usize] {o} 1;\n"));
                    }
                    _ => out.push_str(&format!("{n}[({k}) as usize] {op} {};\n", expr(rhs))),
                }
            }
            continue;
        }
        let multi = crate::util::rxc(r"^(\w+(?:\s*,\s*\w+)+)\s*:=\s*(.+)$").unwrap();
        if let Some(c) =
            crate::util::rxc(r"^(\w+)\s*,\s*(\w+)\s*:=\s*strconv\.ParseFloat\((.+),\s*64\)$")
                .unwrap()
                .captures(l)
        {
            FVARS.with(|v| v.borrow_mut().push(c[1].to_string()));
            out.push_str(&format!("let (mut {}, mut {}) = match {}.parse::<f64>() {{ Ok(v) => (v, None), Err(e) => (0.0, Some(e.to_string())) }};\n", &c[1], &c[2], expr(&c[3])));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\s*,\s*(\w+)\s*:?=\s*(\w+)\.ReadString\(.\\n.\)$")
            .unwrap()
            .captures(l)
            .filter(|c| READERS.with(|s| s.borrow().iter().any(|x| x == &c[3])))
        {
            let (v, e) = (c[1].to_string(), c[2].to_string());
            out.push_str(&format!(
                "let mut {v}: &str = Box::leak(__read_line_nl().into_boxed_str());\n"
            ));
            if e != "_" {
                out.push_str(&format!("let mut {e}: Option<String> = if {v}.is_empty() {{ Some(\"EOF\".to_string()) }} else {{ None }};\n"));
            }
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\s*,\s*(\w+)\s*:=\s*strconv\.Atoi\((.+)\)$")
            .unwrap()
            .captures(l)
        {
            out.push_str(&format!("let ({}, {}) = match {}.parse::<i64>() {{ Ok(v) => (v, None), Err(e) => (0, Some(e.to_string())) }};\n", format_args!("mut {}", &c[1]), format_args!("mut {}", &c[2]), expr(&c[3])));
            continue;
        }
        if let Some(c) = multi.captures(l) {
            let names: Vec<String> = c[1]
                .split(',')
                .map(|x| format!("mut {}", x.trim()))
                .collect();
            out.push_str(&format!("let ({}) = {};\n", names.join(", "), expr(&c[2])));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^fmt\.Scan(?:ln)?\((.*)\)$")
            .unwrap()
            .captures(l)
        {
            let names: Vec<String> = split_args(&c[1])
                .iter()
                .map(|a| a.trim_start_matches('&').to_string())
                .collect();
            if names.iter().all(|n| {
                !n.is_empty()
                    && n.chars()
                        .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.')
            }) {
                for n in names {
                    if GSTRS.with(|g| g.borrow().iter().any(|x| x == &n)) {
                        // 文字列の変数は `&str` で表しているので、読んだ文字列は(小さいので)リークして借用にする
                        out.push_str(&format!(
                            "{n} = Box::leak(__scan::<String>().into_boxed_str());\n"
                        ));
                    } else {
                        out.push_str(&format!("{n} = __scan();\n"));
                    }
                }
                continue;
            }
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\s*:=\s*bufio\.NewReader\(os\.Stdin\)$")
            .unwrap()
            .captures(l)
        {
            READERS.with(|s| s.borrow_mut().push(c[1].to_string()));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\s*:=\s*bufio\.NewScanner\(os\.Stdin\)$")
            .unwrap()
            .captures(l)
        {
            SCANNERS.with(|s| s.borrow_mut().push(c[1].to_string()));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^var\s+(\w+)\s+strings\.Builder$")
            .unwrap()
            .captures(l)
        {
            BUILDERS.with(|b| b.borrow_mut().push(c[1].to_string()));
            GSTRS.with(|g| g.borrow_mut().push(c[1].to_string()));
            out.push_str(&format!("let mut {} = String::new();\n", &c[1]));
            continue;
        }
        if let Some(c) = define.captures(l) {
            if c[2].starts_with("[]")
                || RET_SLICES.with(|r| {
                    r.borrow()
                        .iter()
                        .any(|f| c[2].trim().starts_with(&format!("{f}(")))
                })
            {
                note_slice(&c[1]);
            }
            if c[2].trim().starts_with('"') && c[2].trim().ends_with('"') {
                GSTRS.with(|g| g.borrow_mut().push(c[1].to_string()));
            }
            if crate::util::rxc(r"^-?\d+\.\d+$|^float64\(")
                .unwrap()
                .is_match(c[2].trim())
            {
                FVARS.with(|v| v.borrow_mut().push(c[1].to_string()));
            }
            out.push_str(&format!("let mut {} = {};\n", &c[1], expr(&c[2])));
            continue;
        }
        if let Some(c) = incr.captures(l) {
            let op = if &c[2] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{} {op} 1;\n", &c[1]));
            continue;
        }
        if let Some(r) = l.strip_prefix("return") {
            let r = r.trim();
            if r.is_empty() {
                out.push_str("return;\n");
            } else {
                let parts = split_args(r);
                if parts.len() > 1 {
                    let v: Vec<String> = parts.iter().map(|x| expr(x)).collect();
                    out.push_str(&format!("return ({});\n", v.join(", ")));
                } else {
                    out.push_str(&format!("return {};\n", expr(r)));
                }
            }
            continue;
        }
        if l == "break" || l == "continue" {
            out.push_str(&format!("{l};\n"));
            continue;
        }
        let swap = crate::util::rxc(r"^(\w+),\s*(\w+)\s*=\s*([^,]+),\s*(.+)$").unwrap();
        if let Some(c) = swap.captures(l) {
            out.push_str(&format!(
                "let (__t1, __t2) = ({}, {});
{} = __t1;
{} = __t2;
",
                expr(&c[3]),
                expr(&c[4]),
                &c[1],
                &c[2]
            ));
            continue;
        }
        let app = crate::util::rxc(r"^([\w\.]+)\s*=\s*append\(([\w\.]+),\s*(.+)\)$").unwrap();
        if let Some(c) = app.captures(l) {
            if c[1] == c[2]
                && crate::util::rxc(r"^\w+\.\.\.$")
                    .unwrap()
                    .is_match(c[3].trim())
            {
                out.push_str(&format!(
                    "{}.extend({}.iter().cloned());\n",
                    &c[1],
                    c[3].trim().trim_end_matches("...")
                ));
                continue;
            }
            if c[1] == c[2] {
                for a in split_args(&c[3]) {
                    out.push_str(&format!(
                        "{}.push({});
",
                        &c[1],
                        expr(&a)
                    ));
                }
                continue;
            }
        }
        if let Some(c) = crate::util::rxc(r"^sort\.Slice\((\w+),\s*func\((\w+),\s*(\w+)\s+int\)\s*bool\s*\{\s*return\s+(.+?)\s*\}\)$").unwrap().captures(l) {
            let (xs, i, j, body) = (&c[1], &c[2], &c[3], c[4].to_string());
            let sub = |x: &str, y: &str| {
                let r1 = crate::util::rxc(&format!(r"\b{xs}\[{i}\]")).unwrap().replace_all(&body, "\u{1}A").into_owned();
                let r2 = crate::util::rxc(&format!(r"\b{xs}\[{j}\]")).unwrap().replace_all(&r1, "\u{1}B").into_owned();
                let e = expr(&r2.replace("\u{1}A", &format!("(*{x})")).replace("\u{1}B", &format!("(*{y})")));
                crate::util::rxc(r"\blen\((\(\*[ab]\))\)").unwrap().replace_all(&e, "(($1).len() as i64)").into_owned()
            };
            out.push_str(&format!(
                "{xs}.sort_by(|a, b| if {} {{ std::cmp::Ordering::Less }} else if {} {{ std::cmp::Ordering::Greater }} else {{ std::cmp::Ordering::Equal }});\n",
                sub("a", "b"),
                sub("b", "a")
            ));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^sort\.(Ints|Strings|Float64s)\((\w+)\)$")
            .unwrap()
            .captures(l)
        {
            if &c[1] == "Float64s" {
                out.push_str(&format!(
                    "{}.sort_by(|a, b| a.partial_cmp(b).unwrap());\n",
                    &c[2]
                ));
            } else {
                out.push_str(&format!("{}.sort();\n", &c[2]));
            }
            continue;
        }
        let assign = crate::util::rxc(r"^([\w\.]+)\s*([+\-*/%]?=)\s*(.+)$").unwrap();
        if let Some(c) = assign.captures(l) {
            let rhs = expr(&c[3]);
            // float64 変数への整数リテラルの代入は小数にする(`a = 3` → `a = 3.0`)
            let is_ffield = c[1].rsplit_once('.').is_some_and(|(_, f)| {
                SFIELDS.with(|s| s.borrow().iter().any(|(_, k, t)| k == f && t == "float64"))
            });
            let rhs = if (is_ffield || FVARS.with(|v| v.borrow().iter().any(|x| x == &c[1])))
                && !rhs.is_empty()
                && rhs.chars().all(|ch| ch.is_ascii_digit())
            {
                format!("{rhs}.0")
            } else {
                rhs
            };
            out.push_str(&format!("{} {} {};\n", &c[1], &c[2], rhs));
            continue;
        }
        let call = crate::util::rxc(r"^[\w\.]+\(.*\)$").unwrap();
        if call.is_match(l) {
            out.push_str(&format!("{};\n", expr(l)));
            continue;
        }
        todo(rep, &mut out, "対応外の文");
    }
    // Go のインターフェースは構造的に満たされる。必要な名前のメソッドを(値レシーバーで)すべて持つ構造体に `impl Trait for 構造体` を出す
    for (iname, methods) in &ifaces {
        for st in STRUCTS.with(|x| x.borrow().clone()) {
            let mre = crate::util::rxc(&format!(
                r"(?m)^func\s+\(\w+\s+(\*?){}\)\s+(\w+)\(",
                regex::escape(&st)
            ))
            .unwrap();
            let have: Vec<(String, bool)> = mre
                .captures_iter(src)
                .map(|c| (c[2].to_string(), c[1].is_empty()))
                .collect();
            if methods.is_empty()
                || !methods
                    .iter()
                    .all(|(m, _, _)| have.iter().any(|(h, byval)| h == m && *byval))
            {
                continue;
            }
            out.push_str(&format!("impl {iname} for {st} {{\n"));
            for (m, params, ret) in methods {
                let mut ps = Vec::new();
                let mut names = Vec::new();
                for (k, p) in split_args(params).iter().enumerate() {
                    let parts: Vec<&str> = p.split_whitespace().collect();
                    if let Some(t) = parts.get(1).and_then(|t| pty(t)) {
                        ps.push(format!("p{k}: {t}"));
                        names.push(format!("p{k}"));
                    }
                }
                let r = if ret.trim().is_empty() {
                    String::new()
                } else {
                    format!(" -> {}", pty(ret.trim()).unwrap_or_default())
                };
                let sep = if ps.is_empty() {
                    String::new()
                } else {
                    format!(", {}", ps.join(", "))
                };
                let args = if names.is_empty() {
                    String::new()
                } else {
                    format!(", {}", names.join(", "))
                };
                out.push_str(&format!(
                    "fn {m}(&self{sep}){r} {{ {st}::{m}(self{args}) }}\n"
                ));
            }
            out.push_str("}\n");
        }
    }
    let rname = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .trim_end_matches(".go")
        .to_string()
        + ".rs";
    if out.contains("__read_line_nl(") {
        out.push_str("fn __read_line_nl() -> String {\n    let mut s = String::new();\n    std::io::stdin().read_line(&mut s).unwrap_or_default();\n    s\n}\n");
    }
    if out.contains("__scan(") {
        out.push_str("fn __scan<T: std::str::FromStr>() -> T\nwhere\n    T::Err: std::fmt::Debug,\n{\n    use std::io::Read;\n    thread_local! {\n        static TOK: std::cell::RefCell<Option<std::collections::VecDeque<String>>> = const { std::cell::RefCell::new(None) };\n    }\n    TOK.with(|t| {\n        let mut t = t.borrow_mut();\n        if t.is_none() {\n            let mut s = String::new();\n            std::io::stdin().read_to_string(&mut s).unwrap_or_default();\n            *t = Some(s.split_whitespace().map(|x| x.to_string()).collect());\n        }\n        t.as_mut().and_then(|q| q.pop_front()).unwrap_or_default().parse().expect(\"scan\")\n    })\n}\n");
    }
    vec![(rname, out)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basics() {
        let src = "package main\nimport \"fmt\"\nfunc f(a, b int) int {\n\treturn a + b\n}\nfunc main() {\n\tx := 1\n\tfor i := 0; i < 3; i++ {\n\t\tx += i\n\t}\n\tfmt.Println(f(x, 2))\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "a.go", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn f(a: i64, b: i64) -> i64 {"));
        assert!(s.contains("i < 3 }") || s.contains("(i < 3) }"), "{s}");
        assert!(s.contains("println!(\"{}\", f(x, 2));"));
    }

    #[test]
    fn unsupported_is_reported() {
        let mut rep = Vec::new();
        convert(
            "package main\nfunc main() {\n\tgo run()\n}\n",
            "b.go",
            &mut rep,
        );
        assert_eq!(rep.len(), 1);
    }
}

#[cfg(test)]
mod expr_tests {
    use super::*;
    #[test]
    fn len_and_index() {
        assert_eq!(expr("i < len(a)"), "i < (a.len() as i64)");
        assert_eq!(expr("a[i]*2"), "a[(i) as usize]*2");
    }
}

#[cfg(test)]
mod struct_tests {
    use super::*;
    #[test]
    fn struct_and_multi_return() {
        let src = "package main\ntype P struct {\n\tX int\n\tY int\n}\nfunc mk(a int) (P, int) {\n\treturn P{X: a, Y: 2}, a\n}\nfunc main() {\n\tp, n := mk(3)\n\tp.X = 5\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "c.go", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("#[derive(Clone, Copy, Debug)]\nstruct P {"));
        assert!(s.contains("fn mk(a: i64) -> (P, i64) {"));
        assert!(s.contains("let (mut p, mut n) = mk(3);"));
        assert!(s.contains("p.X = 5;"));
    }
}

#[cfg(test)]
mod method_tests {
    use super::*;
    #[test]
    fn methods_become_impl_blocks() {
        let src = "package main\ntype R struct {\n\tW int\n}\nfunc (r R) Area() int {\n\treturn r.W\n}\nfunc (r *R) Grow(k int) {\n\tr.W = r.W * k\n}\nfunc main() {\n\tx := R{W: 1}\n\tx.Grow(2)\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "d.go", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("impl R {\nfn Area(&self) -> i64 {\nlet r = self;"));
        assert!(s.contains("fn Grow(&mut self, k: i64) {"));
        assert!(s.contains("x.Grow(2);"));
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    #[test]
    fn maps_and_indexed_assignment() {
        let src = "package main\nfunc main() {\n\tm := map[string]int{\"a\": 1}\n\tm[\"b\"] = 2\n\tm[\"a\"]++\n\tv, ok := m[\"b\"]\n\ta := []int{1, 2}\n\ta[0] += 3\n\tdelete(m, \"a\")\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "e.go", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("m.insert(\"b\", 2);"));
        assert!(s.contains("*m.entry(\"a\").or_insert(0) += 1;"));
        assert!(s.contains("let mut ok = __o.is_some();"));
        assert!(s.contains("a[(0) as usize] += 3;"));
        assert!(s.contains("m.remove(&(\"a\"));"));
    }

    #[test]
    fn range_over_map_is_converted() {
        let mut rep = Vec::new();
        let out = convert("package main\nfunc main() {\n\tm := map[string]int{\"a\": 1}\n\tfor k, v := range m {\n\t}\n}\n", "f.go", &mut rep);
        assert_eq!(rep.len(), 0);
        assert!(out
            .iter()
            .any(|(_, s)| s.contains("for (k, v) in m.iter()")));
    }
}

#[cfg(test)]
mod iface_tests {
    use super::*;
    #[test]
    fn interface_becomes_trait() {
        let src = "package main\n\nimport \"fmt\"\n\ntype Shape interface {\n\tArea() float64\n}\n\ntype Rect struct {\n\tW float64\n\tH float64\n}\n\nfunc (r Rect) Area() float64 {\n\treturn r.W * r.H\n}\n\nfunc total(a Shape, b Shape) float64 {\n\treturn a.Area() + b.Area()\n}\n\nfunc main() {\n\tr := Rect{W: 2, H: 3}\n\tfmt.Println(total(r, r))\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "x.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains("trait Shape {\nfn Area(&self) -> f64;\n}"));
        assert!(s.contains("fn total(a: &dyn Shape, b: &dyn Shape) -> f64 {"));
        assert!(s.contains("total(&r, &r)") && s.contains("Rect{W: 2.0, H: 3.0}"));
        assert!(s.contains("impl Shape for Rect {"));
    }
}

#[cfg(test)]
mod error_tests {
    use super::*;
    #[test]
    fn error_returns() {
        let src = "package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n)\n\nfunc div(a int, b int) (int, error) {\n\tif b == 0 {\n\t\treturn 0, errors.New(\"zero\")\n\t}\n\treturn a / b, nil\n}\n\nfunc main() {\n\tq, err := div(6, 3)\n\tif err != nil {\n\t\tfmt.Println(\"error:\", err)\n\t\treturn\n\t}\n\tfmt.Println(q)\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "y.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains("fn div(a: i64, b: i64) -> (i64, Option<String>) {"));
        assert!(
            s.contains("Some((\"zero\").to_string())")
                && s.contains("err.is_some()")
                && s.contains("err.as_deref()")
        );
    }
}

#[cfg(test)]
mod errorf_tests {
    use super::*;
    #[test]
    fn errorf_and_error_method() {
        let src = "package main\n\nimport \"fmt\"\n\nfunc f(n int) error {\n\tif n < 0 {\n\t\treturn fmt.Errorf(\"bad %d\", n)\n\t}\n\treturn nil\n}\n\nfunc main() {\n\te := f(-3)\n\tif e != nil {\n\t\tfmt.Println(e.Error())\n\t}\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "z.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("Some(format!(\"bad {}\", n))")
                && s.contains("e.clone().unwrap_or_default()"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod pointer_tests {
    use super::*;
    #[test]
    fn pointer_params_and_address_of() {
        let src = "package main\n\nimport \"fmt\"\n\ntype Counter struct {\n\tN int\n}\n\nfunc (c *Counter) Inc() {\n\tc.N++\n}\n\nfunc bump(c *Counter, k int) {\n\tc.Inc()\n}\n\nfunc main() {\n\tc := Counter{N: 1}\n\tbump(&c, 3)\n\tp := &Counter{N: 10}\n\tfmt.Println(c.N, p.N)\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "a2.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn bump(c: &mut Counter, k: i64) {")
                && s.contains("bump(&mut c, 3)")
                && s.contains("let mut p = Counter{N: 10};"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod switch_tests {
    use super::*;
    #[test]
    fn switch_becomes_if_chain() {
        let src = "package main\n\nimport \"fmt\"\n\nfunc grade(n int) string {\n\tswitch {\n\tcase n >= 90:\n\t\treturn \"A\"\n\tdefault:\n\t\treturn \"C\"\n\t}\n}\n\nfunc main() {\n\tswitch 3 {\n\tcase 1, 2:\n\t\tfmt.Println(\"low\")\n\tcase 3:\n\t\tfmt.Println(\"three\")\n\t}\n\tfmt.Println(grade(95))\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "s.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn grade(n: i64) -> &'static str {")
                && s.contains("if n >= 90 {")
                && s.contains("} else if 3 == 3 {"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod strings_tests {
    use super::*;
    #[test]
    fn strings_package_and_range_over_string() {
        let src = "package main\n\nimport (\n\t\"fmt\"\n\t\"strings\"\n)\n\nfunc main() {\n\ts := \"Hello\"\n\tfmt.Println(strings.ToUpper(s), strings.Contains(s, \"el\"), strings.Repeat(\"ab\", 2))\n\tfor i, r := range s {\n\t\tfmt.Println(i, r)\n\t}\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "c.go", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("s.to_uppercase()")
                && s.contains("s.contains(\"el\")")
                && s.contains("\"ab\".repeat((2) as usize)")
                && s.contains("s.char_indices()"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod nested_struct_tests {
    use super::*;
    #[test]
    fn nested_struct_fields_and_literals() {
        let src = "package main\nimport \"fmt\"\ntype Pt struct {\n\tX int\n\tY int\n}\ntype Seg struct {\n\tA Pt\n\tName string\n}\nfunc main() {\n\ts := Seg{Pt{1, 2}, \"ab\"}\n\tfmt.Printf(\"%+v\\n\", s)\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("A: Pt,")
                && s.contains("Seg{A: Pt{X: 1, Y: 2}, Name: \"ab\".to_string()}")
                && s.contains("A:{:#}"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod slice_field_tests {
    use super::*;
    #[test]
    fn slice_fields_in_structs() {
        let src = "package main\nimport \"fmt\"\ntype Bag struct {\n\tName string\n\tItems []int\n}\nfunc main() {\n\tb := Bag{Name: \"x\", Items: []int{1, 2}}\n\tb.Items = append(b.Items, 3)\n\tfmt.Println(len(b.Items), b)\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("Items: Vec<i64>,")
                && s.contains("b.Items.push(3);")
                && s.contains("(b.Items.len() as i64)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod func_value_tests {
    use super::*;
    #[test]
    fn function_parameters_and_literals() {
        let src = "package main\nimport \"fmt\"\nfunc apply(x int, f func(int) int) int {\n\treturn f(f(x))\n}\nfunc scale(x float64, g func(float64) float64) float64 {\n\treturn g(x) + 1.0\n}\nfunc main() {\n\tdouble := func(x int) int { return x * 2 }\n\thalf := func(v float64) float64 { return v / 2 }\n\tfmt.Println(apply(3, double), scale(5, half))\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("f: impl Fn(i64) -> i64")
                && s.contains("let double = |x: i64| -> i64 { x * 2 };")
                && s.contains("v / 2.0")
                && s.contains("scale(5.0, half)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod defer_tests {
    use super::*;
    #[test]
    fn defer_runs_at_function_end_in_reverse_order() {
        let src = "package main\nimport \"fmt\"\nfunc main() {\n\tdefer fmt.Println(\"a\")\n\tdefer fmt.Println(\"b\")\n\tfmt.Println(\"body\")\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        let (body, b, a) = (
            s.find("\"body\"").unwrap(),
            s.find("\"b\"").unwrap(),
            s.find("\"a\"").unwrap(),
        );
        assert!(body < b && b < a, "{s}");
    }
}

#[cfg(test)]
mod ret_slice_tests {
    use super::*;
    #[test]
    fn functions_returning_slices() {
        let src = "package main\nimport \"fmt\"\nfunc squares(n int) []int {\n\tout := []int{}\n\tfor i := 1; i <= n; i++ {\n\t\tout = append(out, i*i)\n\t}\n\treturn out\n}\nfunc sum(xs []int) int {\n\tt := 0\n\tfor _, x := range xs {\n\t\tt += x\n\t}\n\treturn t\n}\nfunc main() {\n\ts := squares(4)\n\tfmt.Println(s, sum(s), sum(squares(3)))\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn squares(n: i64) -> Vec<i64>")
                && (s.contains("sum(&squares(3))") || s.contains("sum(&mut squares(3))"))
                && s.contains("sum(&s)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod closure_tests {
    use super::*;
    #[test]
    fn multi_line_closures() {
        let src = "package main\nimport \"fmt\"\nfunc main() {\n\tcount := 0\n\tadd := func(n int) int {\n\t\tcount += n\n\t\treturn count\n\t}\n\tadd(2)\n\tfmt.Println(add(5))\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("let mut add = |n: i64| -> i64 {") && s.contains("};"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod defer_func_tests {
    use super::*;
    #[test]
    fn defer_func_literal_runs_at_end() {
        let src = "package main\nimport \"fmt\"\nfunc main() {\n\tdefer func() {\n\t\tfmt.Println(\"bye\")\n\t}()\n\tfmt.Println(\"body\")\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.find("\"body\"").unwrap() < s.find("\"bye\"").unwrap(),
            "{s}"
        );
    }
}

#[cfg(test)]
mod strconv_tests {
    use super::*;
    #[test]
    fn strconv_builder_min_max() {
        let src = "package main\nimport (\n\t\"fmt\"\n\t\"strconv\"\n\t\"strings\"\n)\nfunc main() {\n\tn, err := strconv.Atoi(\"42\")\n\tif err != nil {\n\t\treturn\n\t}\n\ts := strconv.Itoa(n + 1)\n\tvar sb strings.Builder\n\tsb.WriteString(s)\n\tfmt.Println(sb.String(), min(3, 7), max(3, 7))\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains(".parse::<i64>()")
                && s.contains("let mut sb = String::new();")
                && s.contains("sb.push_str(")
                && s.contains("std::cmp::min(3, 7)")
                && s.contains(".to_string())"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod parsefloat_tests {
    use super::*;
    #[test]
    fn parse_float_pair() {
        let src = "package main\nimport (\n\t\"fmt\"\n\t\"strconv\"\n)\nfunc main() {\n\tf, err := strconv.ParseFloat(\"2.5\", 64)\n\tfmt.Println(f, err != nil)\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains(".parse::<f64>()"), "{s}");
    }
}

#[cfg(test)]
mod float_var_tests {
    use super::*;
    #[test]
    fn float_variables_get_float_literals() {
        let src = "package main\nimport \"fmt\"\nfunc half(x float64) float64 {\n\treturn x / 2\n}\nfunc main() {\n\tvar a float64\n\ta = 3\n\tb := 1.5\n\tc := a*2 + b*4\n\tfmt.Println(c, half(9))\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("x / 2.0") && s.contains("a*2.0") && s.contains("b*4.0"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod float_field_tests {
    use super::*;
    #[test]
    fn float64_struct_fields_get_float_literals() {
        let src = "package main\nimport \"fmt\"\ntype Acc struct {\n\tW float64\n\tN int\n}\nfunc main() {\n\ta := Acc{W: 1.5, N: 2}\n\ta.W = 4\n\tb := a.W * 2\n\tfmt.Println(b)\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains("a.W = 4.0;") && s.contains("a.W * 2.0"), "{s}");
    }
}

#[cfg(test)]
mod stdin_args_tests {
    use super::*;
    #[test]
    fn scanner_lines_and_os_args() {
        let src = "package main\nimport (\n\t\"bufio\"\n\t\"fmt\"\n\t\"os\"\n)\nfunc main() {\n\tfmt.Println(len(os.Args), os.Args[1])\n\tsc := bufio.NewScanner(os.Stdin)\n\tfor sc.Scan() {\n\t\tfmt.Println(sc.Text())\n\t}\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("for __line in std::io::stdin().lines()")
                && s.contains("__line.as_str()")
                && s.contains("std::env::args().nth(1)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod fmt_scan_tests {
    use super::*;
    #[test]
    fn fmt_scan_reads_tokens() {
        let src = "package main\nimport \"fmt\"\nfunc main() {\n\tvar n int\n\tvar x float64\n\tfmt.Scanln(&n, &x)\n\tfmt.Println(n, x)\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "m.go", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("n = __scan();") && s.contains("x = __scan();") && s.contains("fn __scan<T"),
            "{s}"
        );
    }

    #[cfg(test)]
    mod reader_tests {
        use super::*;
        #[test]
        fn bufio_reader_readstring() {
            let src = "package main\n\nimport (\n\t\"bufio\"\n\t\"fmt\"\n\t\"os\"\n)\n\nfunc main() {\n\tr := bufio.NewReader(os.Stdin)\n\tline, _ := r.ReadString(\x27\\n\x27)\n\tfmt.Println(line)\n}\n";
            let mut rep = Vec::new();
            let o = convert(src, "a.go", &mut rep);
            let s = &o[0].1;
            assert!(
                s.contains("let mut line: &str = Box::leak(__read_line_nl()")
                    && s.contains("fn __read_line_nl()"),
                "{s}"
            );
        }
    }
}
