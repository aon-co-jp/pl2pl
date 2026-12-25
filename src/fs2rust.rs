//! `pl2pl fs2rust`: 単純な F#(`let` 関数・`let mutable`・`<-`・`for .. in a .. b do`・`while .. do`・
//! `if/elif/else`・`printfn`/`printf`・`[<EntryPoint>] let main`)を Rust へ変換する最初の一歩。
//! インデントでブロックを判断する。判別共用体・レコード・パターンマッチ・リスト・パイプ `|>` は TODO で報告。
//! 注意: 型の書いていない引数・戻り値は `i32`(F# の int)とみなす。

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Fn,
    Main,
    Plain,
}

struct Ctx {
    fns: Vec<(String, usize)>,
    /// レコード型: (名前, [(欄名, Rust の型)])
    recs: Vec<(String, Vec<(String, String)>)>,
    /// 判別共用体の場合: (場合名, 値の数)
    cases: Vec<(String, usize)>,
}

fn ty(t: &str) -> &'static str {
    match t.trim() {
        "int64" | "long" => "i64",
        "float" | "double" => "f64",
        "bool" => "bool",
        "string" => "&str",
        _ => "i32",
    }
}

/// 式を字句に分ける(識別子・数・文字列・括弧のまとまり・演算子)。
fn tokens(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let mut v = vec![];
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '"' {
            let st = i;
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i += 1;
            v.push(c[st..i.min(c.len())].iter().collect());
        } else if ch == '{' {
            // レコード式 `{ .. }` は1つのまとまり
            let st = i;
            let mut d = 0;
            while i < c.len() {
                if c[i] == '{' {
                    d += 1;
                } else if c[i] == '}' {
                    d -= 1;
                    if d == 0 {
                        break;
                    }
                }
                i += 1;
            }
            i += 1;
            v.push(c[st..i.min(c.len())].iter().collect());
        } else if ch == '(' {
            let st = i;
            let mut d = 0;
            while i < c.len() {
                if c[i] == '(' {
                    d += 1;
                } else if c[i] == ')' {
                    d -= 1;
                    if d == 0 {
                        break;
                    }
                }
                i += 1;
            }
            i += 1;
            v.push(c[st..i.min(c.len())].iter().collect());
        } else if ch.is_alphanumeric()
            || ch == '_'
            || ch == '.' && i + 1 < c.len() && c[i + 1].is_ascii_digit()
        {
            let st = i;
            while i < c.len()
                && (c[i].is_alphanumeric()
                    || c[i] == '_'
                    || c[i] == '.' && i + 1 < c.len() && c[i + 1] != '.')
            {
                i += 1;
            }
            v.push(c[st..i].iter().collect());
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if ["<>", "<=", ">=", "&&", "||", "<-", ".."].contains(&two.as_str()) {
                v.push(two);
                i += 2;
            } else {
                v.push(ch.to_string());
                i += 1;
            }
        }
    }
    v
}

fn is_atom(t: &str) -> bool {
    let f = t.chars().next().unwrap_or(' ');
    f == '(' || f == '{' || f == '"' || f.is_alphanumeric() || f == '_'
}

/// 括弧・波括弧・文字列の外にある区切りだけで分ける
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut v, mut d, mut q, mut st) = (vec![], 0i32, false, 0);
    for (i, c) in s.char_indices() {
        match c {
            '"' => q = !q,
            '(' | '{' | '[' if !q => d += 1,
            ')' | '}' | ']' if !q => d -= 1,
            _ if c == sep && d == 0 && !q => {
                v.push(&s[st..i]);
                st = i + c.len_utf8();
            }
            _ => {}
        }
    }
    v.push(&s[st..]);
    v
}

/// `{ X = 1; Y = 2 }` の欄の組から、どのレコード型かを決める。
fn rec_of(s: &str, cx: &Ctx) -> Option<String> {
    let s = s.trim();
    let inner = s.strip_prefix('{')?.strip_suffix('}')?;
    let body = inner.split_once(" with ").map(|(_, b)| b).unwrap_or(inner);
    let names: Vec<&str> = split_top(body, ';')
        .into_iter()
        .filter_map(|f| f.split_once('='))
        .map(|(a, _)| a.trim())
        .collect();
    if inner.contains(" with ") {
        // 更新式: 欄を持つ最初の型
        // 入れ子の更新 `{ p with Pos.X = 1 }` は先頭の欄名で判定
        return cx
            .recs
            .iter()
            .find(|(_, fs)| {
                names.iter().all(|n| {
                    fs.iter()
                        .any(|(f, _)| f == n.split('.').next().unwrap_or(n))
                })
            })
            .map(|(n, _)| n.clone());
    }
    cx.recs
        .iter()
        .find(|(_, fs)| {
            fs.len() == names.len() && names.iter().all(|n| fs.iter().any(|(f, _)| f == n))
        })
        .map(|(n, _)| n.clone())
}

fn expr(s: &str, cx: &Ctx) -> String {
    let s = s.trim();
    // 1行の `if 条件 then 値 else 値` は Rust の if 式に
    if let Some(r) = s.strip_prefix("if ") {
        let parts = split_top(r, ' ');
        let ti = parts.iter().position(|w| *w == "then");
        let ei = parts.iter().position(|w| *w == "else");
        if let (Some(ti), Some(ei)) = (ti, ei) {
            if ti < ei {
                let c = parts[..ti].join(" ");
                let a = parts[ti + 1..ei].join(" ");
                let b = parts[ei + 1..].join(" ");
                return format!(
                    "if {} {{ {} }} else {{ {} }}",
                    expr0(&c, cx),
                    expr(&a, cx),
                    expr(&b, cx)
                );
            }
        }
    }
    // `式.Split('c')` / `式.Split("区切り")` は文字リテラルが字句に分かれる前に処理する
    if let Some(c) = crate::util::rxc(r#"^(.+?)\.Split\s*\(\s*('.'|"[^"]*")\s*\)$"#)
        .unwrap()
        .captures(s)
    {
        return format!(
            "{}.split({}).collect::<Vec<&str>>()",
            expr0(&c[1], cx),
            &c[2]
        );
    }
    strfn(&expr0(s, cx))
}

/// F# の文字列関数・.NET の文字列メソッドを Rust へ(長さは .NET と同じ UTF-16 の単位数)
fn strfn(s: &str) -> String {
    let mut s = s.to_string();
    let rules: [(&str, &str); 12] = [
        (r#"String\.concat\s+("[^"]*"|\w+)\s+(\w+)"#, "$2.join($1)"),
        (r"Array\.length\s+(\w+)", "($1.len() as i32)"),
        (r"List\.length\s+(\w+)", "($1.len() as i32)"),
        (
            r"String\.length\s+(\w+)",
            "($1.encode_utf16().count() as i32)",
        ),
        (
            r#"String\.replicate\s+(\w+)\s+("[^"]*"|\w+)"#,
            "$2.repeat($1 as usize)",
        ),
        (r"\.ToUpper\s*\(\s*\)", ".to_uppercase()"),
        (r"\.ToLower\s*\(\s*\)", ".to_lowercase()"),
        (r"\.Trim\s*\(\s*\)", ".trim()"),
        (r"\.Length\b", ".encode_utf16().count() as i32"),
        (r"\.Contains\s*\(", ".contains("),
        (r"\.StartsWith\s*\(", ".starts_with("),
        (
            r"\.Substring\s*\(\s*([^,()]+?)\s*,\s*([^,()]+?)\s*\)",
            ".chars().skip(($1) as usize).take(($2) as usize).collect::<String>()",
        ),
    ];
    for (a, b) in rules {
        s = crate::util::rxc(a).unwrap().replace_all(&s, b).to_string();
    }
    s
}

fn expr0(s: &str, cx: &Ctx) -> String {
    let s = s.trim();
    // レコードの作成 `{ X = 1; Y = 2 }` と更新 `{ p with X = 3 }`
    if let Some(name) = rec_of(s, cx) {
        let inner = &s[1..s.len() - 1];
        let (base, body) = match inner.split_once(" with ") {
            Some((b, r)) => (Some(b.trim()), r),
            None => (None, inner),
        };
        // 入れ子の欄 `Pos.X = 1` は欄ごとにまとめ、内側のレコードも更新式にする
        let mut fields: Vec<String> = vec![];
        let mut nested: Vec<(String, Vec<String>)> = vec![];
        for (a, v) in split_top(body, ';')
            .into_iter()
            .filter_map(|f| f.split_once('='))
        {
            let a = a.trim();
            match (a.split_once('.'), base) {
                (Some((outer, inner_f)), Some(_)) => {
                    let e = format!("{}: {}", inner_f.trim(), expr(v, cx));
                    match nested.iter_mut().find(|(o, _)| o == outer) {
                        Some((_, l)) => l.push(e),
                        None => nested.push((outer.to_string(), vec![e])),
                    }
                }
                _ => {
                    let is_s = cx
                        .recs
                        .iter()
                        .find(|(n, _)| *n == name)
                        .map(|(_, fs)| fs.iter().any(|(f, t)| f == a && t == "String"))
                        .unwrap_or(false);
                    let e = expr(v, cx);
                    fields.push(if is_s && e.starts_with('"') {
                        format!("{a}: {e}.to_string()")
                    } else {
                        format!("{a}: {e}")
                    })
                }
            }
        }
        for (outer, l) in nested {
            let ty = cx
                .recs
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, fs)| fs.iter().find(|(f, _)| *f == outer))
                .map(|(_, t)| t.clone())
                .unwrap_or_default();
            fields.push(format!(
                "{outer}: {ty} {{ {}, ..{}.{outer}.clone() }}",
                l.join(", "),
                base.unwrap_or("")
            ));
        }
        return match base {
            Some(b) => format!("{name} {{ {}, ..{b}.clone() }}", fields.join(", ")),
            None => format!("{name} {{ {} }}", fields.join(", ")),
        };
    }
    // リスト `[1; 2; 3]` は Vec に
    if s.starts_with('[') && s.ends_with(']') && !s.contains("..") {
        let items: Vec<String> = s[1..s.len() - 1]
            .split(';')
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(|x| expr(x, cx))
            .collect();
        return format!("vec![{}]", items.join(", "));
    }
    // List.sum xs / List.length xs
    let lst = crate::util::rxc(r"\bList\.(sum|length|max|min)\s+(\w+)").unwrap();
    if lst.is_match(s) {
        let r = lst.replace_all(s, |c: &regex::Captures| match &c[1] {
            "sum" => format!("LSUM_{}", &c[2]),
            "length" => format!("LLEN_{}", &c[2]),
            "max" => format!("LMAX_{}", &c[2]),
            _ => format!("LMIN_{}", &c[2]),
        });
        let e = expr(&r, cx);
        let back = crate::util::rxc(r"\bL(SUM|LEN|MAX|MIN)_(\w+)").unwrap();
        return back
            .replace_all(&e, |c: &regex::Captures| match &c[1] {
                "SUM" => format!("{}.iter().sum::<i32>()", &c[2]),
                "LEN" => format!("({}.len() as i32)", &c[2]),
                "MAX" => format!("(*{}.iter().max().unwrap())", &c[2]),
                _ => format!("(*{}.iter().min().unwrap())", &c[2]),
            })
            .to_string();
    }
    // `x |> f a` は `f a (x)`(左から順に)
    // 括弧の外にある `|>` だけで分ける(括弧の中は atom → expr で処理される)
    let mut depth = 0i32;
    let mut cuts = vec![];
    let b = s.as_bytes();
    let mut in_str = false;
    for i in 0..b.len() {
        if b[i] == b'"' {
            in_str = !in_str;
        }
        if in_str {
            continue;
        }
        match b[i] {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b'|' if depth == 0 && b.get(i + 1) == Some(&b'>') => cuts.push(i),
            _ => {}
        }
    }
    if !cuts.is_empty() {
        let mut segs = vec![];
        let mut st = 0;
        for c in cuts {
            segs.push(&s[st..c]);
            st = c + 2;
        }
        segs.push(&s[st..]);
        let mut parts = segs.into_iter();
        let mut acc = parts.next().unwrap_or("").trim().to_string();
        for p in parts {
            acc = format!("{} ({acc})", p.trim());
        }
        return expr(&acc, cx);
    }
    let t = tokens(s);
    let mut out: Vec<String> = vec![];
    let mut i = 0;
    while i < t.len() {
        let w = &t[i];
        // List.map / List.filter: 関数(名前か `(fun x -> 式)`)とリスト
        // List.iter f xs / List.fold (fun acc x -> 式) 初期値 xs
        if w == "List.iter" && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let xs = atom(&t[i + 2], cx);
            let body = body.trim_end_matches(';');
            out.push(format!("{xs}.iter().for_each(|&{v}| {{ {body}; }})"));
            i += 3;
            continue;
        }
        // List.foldBack (fun x acc -> 式) xs 初期値: 右から畳む
        if w == "List.foldBack" && i + 3 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let xs = atom(&t[i + 2], cx);
            let init = atom(&t[i + 3], cx);
            let (x, acc) = v
                .split_once(' ')
                .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                .unwrap_or(("x".into(), "acc".into()));
            out.push(format!(
                "{xs}.iter().rev().fold({init}, |{acc}, &{x}| {body})"
            ));
            i += 4;
            continue;
        }
        // Option.map f o / Option.defaultValue d o
        if w == "Option.map" && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let o = atom(&t[i + 2], cx);
            out.push(format!("{o}.map(|{v}| {body})"));
            i += 3;
            continue;
        }
        // List.sortBy (fun x -> キー) xs(安定)/ List.sort / List.distinct(最初に出た順)/ List.rev
        if (w == "List.sortBy" || w == "List.sortByDescending") && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let xs = atom(&t[i + 2], cx);
            let key = if w == "List.sortBy" {
                body
            } else {
                format!("std::cmp::Reverse({body})")
            };
            out.push(format!(
                "{{ let mut v = {xs}.clone(); v.sort_by_key(|&{v}| {key}); v }}"
            ));
            i += 3;
            continue;
        }
        if (w == "List.sort" || w == "List.distinct" || w == "List.rev") && i + 1 < t.len() {
            let xs = atom(&t[i + 1], cx);
            out.push(match w.as_str() {
                "List.sort" => format!("{{ let mut v = {xs}.clone(); v.sort(); v }}"),
                "List.rev" => format!("{xs}.iter().rev().copied().collect::<Vec<_>>()"),
                _ => format!("{{ let mut s = std::collections::HashSet::new(); {xs}.iter().copied().filter(|x| s.insert(*x)).collect::<Vec<_>>() }}"),
            });
            i += 2;
            continue;
        }
        // Option.bind (fun v -> Some/None を返す式) o / Option.iter (fun v -> 文) o
        if w == "Option.bind" && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let o = atom(&t[i + 2], cx);
            out.push(format!("{o}.and_then(|{v}| {body})"));
            i += 3;
            continue;
        }
        if w == "Option.iter" && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let o = atom(&t[i + 2], cx);
            let body = body.trim_end_matches(';');
            out.push(format!("if let Some({v}) = {o} {{ {body}; }}"));
            i += 3;
            continue;
        }
        if w == "Option.defaultValue" && i + 2 < t.len() {
            // 負の数 `-1` は `-` と `1` に分かれるのでまとめる
            let (d, k) = if t[i + 1] == "-" && i + 3 < t.len() {
                (format!("-{}", atom(&t[i + 2], cx)), 2)
            } else {
                (atom(&t[i + 1], cx), 1)
            };
            let o = atom(&t[i + 1 + k], cx);
            out.push(format!("{o}.unwrap_or({d})"));
            i += 2 + k;
            continue;
        }
        if w == "List.fold" && i + 3 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let init = atom(&t[i + 2], cx);
            let xs = atom(&t[i + 3], cx);
            let (acc, x) = v
                .split_once(' ')
                .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                .unwrap_or(("acc".into(), "x".into()));
            out.push(format!("{xs}.iter().fold({init}, |{acc}, &{x}| {body})"));
            i += 4;
            continue;
        }
        if (w == "List.map" || w == "List.filter") && i + 2 < t.len() {
            let (v, body) = lambda(&t[i + 1], cx);
            let xs = atom(&t[i + 2], cx);
            out.push(if w == "List.map" {
                format!("{xs}.iter().map(|&{v}| {body}).collect::<Vec<_>>()")
            } else {
                format!("{xs}.iter().copied().filter(|&{v}| {body}).collect::<Vec<_>>()")
            });
            i += 3;
            continue;
        }
        if let Some((_, ar)) = cx.fns.iter().find(|(n, _)| n == w) {
            let mut args = vec![];
            let mut j = i + 1;
            while args.len() < *ar && j < t.len() && is_atom(&t[j]) && !is_kw(&t[j]) {
                args.push(atom(&t[j], cx));
                j += 1;
            }
            // 値が複数の場合 `Rect (3, 4)` は括弧をそのまま使う
            let multi = cx.cases.iter().any(|(c, k)| c == w && *k > 1);
            if multi && args.len() == 1 && args[0].starts_with('(') {
                out.push(format!("{w}{}", args[0].replace(" , ", ", ")));
            } else {
                out.push(format!("{w}({})", args.join(", ")));
            }
            i = j;
            continue;
        }
        out.push(match w.as_str() {
            "=" => "==".into(),
            "<>" => "!=".into(),
            "not" => "!".into(),
            "true" | "false" => w.clone(),
            _ => atom(w, cx),
        });
        i += 1;
    }
    let mut r = String::new();
    for (k, p) in out.iter().enumerate() {
        if k > 0 && p != "!" && !(out[k - 1] == "!") {
            r.push(' ');
        }
        r.push_str(p);
    }
    r
}

/// `(fun x -> 式)` か関数名を (変数名, Rust の式) にする。
fn lambda(t: &str, cx: &Ctx) -> (String, String) {
    let inner = t
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    if let Some(r) = inner.strip_prefix("fun ") {
        if let Some((v, b)) = r.split_once("->") {
            let b = b.trim();
            let mut rep = vec![];
            let body = if let Some(p) = b.strip_prefix("printfn ") {
                printf(p, true, cx, &mut rep)
            } else if let Some(p) = b.strip_prefix("printf ") {
                printf(p, false, cx, &mut rep)
            } else if b.starts_with("let ") && b.contains(" in ") {
                // `let a = 式 in 残り` → `{ let a = 式; 残り }`
                let mut rest = b;
                let mut st = vec![];
                while let Some(r) = rest.strip_prefix("let ") {
                    let Some((d, more)) = r.split_once(" in ") else {
                        break;
                    };
                    let (a, e) = d.split_once('=').unwrap_or((d, "0"));
                    st.push(format!("let {} = {};", a.trim(), expr(e, cx)));
                    rest = more.trim();
                }
                format!("{{ {} {} }}", st.join(" "), expr(rest, cx))
            } else {
                expr(b, cx)
            };
            return (v.trim().to_string(), body);
        }
    }
    ("x".to_string(), format!("{inner}(x)"))
}

fn is_kw(t: &str) -> bool {
    matches!(t, "then" | "do" | "else" | "elif" | "not" | "and" | "or")
}

fn atom(t: &str, cx: &Ctx) -> String {
    if t.starts_with('{') && t.ends_with('}') {
        // if の条件などで構造体式を使えるよう括弧で包む
        return format!("({})", expr(t, cx));
    }
    if t.starts_with('(') && t.ends_with(')') {
        let inner = &t[1..t.len() - 1];
        return format!("({})", expr(inner, cx));
    }
    t.to_string()
}

/// `printfn "fmt" a b` を `println!` に。
fn printf(rest: &str, nl: bool, cx: &Ctx, rep: &mut Vec<String>) -> String {
    let t = tokens(rest);
    let mac = if nl { "println!" } else { "print!" };
    let Some(fmt) = t.first().filter(|f| f.starts_with('"')) else {
        rep.push(format!(
            "TODO(fs2rust): printf の書式が文字列ではない: {rest}"
        ));
        return format!("// TODO: printf {rest}");
    };
    let re = crate::util::rxc(r"%(\.\d+)?[disfgAOb]").unwrap();
    let f = re.replace_all(fmt, |c: &regex::Captures| match c.get(1) {
        Some(p) => format!("{{:{}}}", p.as_str()),
        None => "{}".into(),
    });
    let f = f.replace("%%", "%");
    let args: Vec<String> = t[1..].iter().map(|a| atom(a, cx)).collect();
    if args.is_empty() {
        format!("{mac}({f});")
    } else {
        format!("{mac}({f}, {});", args.join(", "))
    }
}

fn indent(l: &str) -> usize {
    l.len() - l.trim_start().len()
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let fdef =
        crate::util::rxc(r"^let\s+(?:rec\s+)?([A-Za-z_]\w*)\s+(.+?)\s*(?::\s*(\w+))?\s*=\s*(.*)$")
            .unwrap();
    let param = crate::util::rxc(r"\(\s*(\w+)\s*:\s*(\w+)\s*\)|(\w+)").unwrap();
    let raw: Vec<&str> = src
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
        .collect();
    // 括弧が閉じないまま次の行へ続く式(複数行のラムダ)は1行にまとめる。
    // `let` の行の後ろは F# の `let ... in` と同じ意味なので ` in ` でつなぐ
    let depth = |l: &str| {
        let (mut d, mut q) = (0i32, false);
        for c in l.chars() {
            match c {
                '"' => q = !q,
                '(' if !q => d += 1,
                ')' if !q => d -= 1,
                _ => {}
            }
        }
        d
    };
    let mut joined: Vec<String> = vec![];
    let mut k = 0;
    while k < raw.len() {
        let mut cur = raw[k].to_string();
        let mut d = depth(raw[k]);
        while d > 0 && k + 1 < raw.len() {
            k += 1;
            let nx = raw[k].trim();
            let prev_let = cur
                .rsplit("->")
                .next()
                .map(|x| {
                    x.trim()
                        .rsplit(" in ")
                        .next()
                        .unwrap_or("")
                        .trim_start()
                        .starts_with("let ")
                })
                .unwrap_or(false)
                || cur
                    .rsplit(" in ")
                    .next()
                    .map(|x| x.trim_start().starts_with("let "))
                    .unwrap_or(false)
                    && !cur.trim_end().ends_with("->");
            cur.push_str(if prev_let && !cur.trim_end().ends_with("->") {
                " in "
            } else {
                " "
            });
            cur.push_str(nx);
            d += depth(nx);
        }
        // `if 条件 then 値` の次の行が同じ深さの `else 値` なら、1行の if 式にまとめる
        let tl = cur.trim_start();
        if tl.starts_with("if ")
            && tl.contains(" then ")
            && !tl.trim_end().ends_with("then")
            && k + 1 < raw.len()
        {
            let nx = raw[k + 1].trim();
            if nx.starts_with("else ") && indent(raw[k + 1]) == indent(raw[k]) {
                cur.push(' ');
                cur.push_str(nx);
                k += 1;
            }
        }
        joined.push(cur);
        k += 1;
    }
    let lines: Vec<&str> = joined.iter().map(|x| x.as_str()).collect();
    let mut cx = Ctx {
        fns: vec![],
        recs: vec![],
        cases: vec![],
    };
    // レコード `type P = { X: int; Y: int }`(1行)
    let rec_re = crate::util::rxc(r"^type\s+(\w+)\s*=\s*\{(.*)\}\s*$").unwrap();
    for l in &lines {
        if let Some(c) = rec_re.captures(l.trim()) {
            let fields: Vec<(String, String)> = c[2]
                .split(';')
                .filter_map(|f| f.split_once(':'))
                .map(|(a, b)| {
                    // 先に定義したレコード型の欄はその型のまま
                    let b = b.trim();
                    let t = if cx.recs.iter().any(|(n, _)| n == b) {
                        b.to_string()
                    } else {
                        ty(b).replace("&str", "String")
                    };
                    (a.trim().to_string(), t)
                })
                .collect();
            cx.recs.push((c[1].to_string(), fields));
        }
    }
    // 先に関数名と引数の数を集める
    for l in &lines {
        if indent(l) == 0 {
            if let Some(c) = fdef.captures(l.trim()) {
                if &c[1] != "main" {
                    cx.fns
                        .push((c[1].to_string(), param.find_iter(&c[2]).count()));
                }
            }
        }
    }
    let mut out: Vec<String> = vec![
        "#![allow(unused_mut, unused_variables, unused_parens, dead_code, non_snake_case)]".into(),
    ];
    // 判別共用体(複数行): `type S =` の次の行から `| Case of int * int` / `| Case`
    let mut skip: Vec<usize> = vec![];
    let mut unions: Vec<(String, Vec<(String, Vec<String>)>)> = vec![];
    let uhead = crate::util::rxc(r"^type\s+(\w+)\s*=\s*$").unwrap();
    let ucase = crate::util::rxc(r"^\|\s*(\w+)(?:\s+of\s+(.+))?$").unwrap();
    for (i, l) in lines.iter().enumerate() {
        if let Some(c) = uhead.captures(l.trim()) {
            let mut cs = vec![];
            let mut j = i + 1;
            while j < lines.len() && indent(lines[j]) > indent(l) {
                match ucase.captures(lines[j].trim()) {
                    Some(k) => {
                        let tys: Vec<String> = k
                            .get(2)
                            .map(|t| {
                                t.as_str()
                                    .split('*')
                                    .map(|x| ty(x.trim()).replace("&str", "String"))
                                    .collect()
                            })
                            .unwrap_or_default();
                        cs.push((k[1].to_string(), tys));
                        skip.push(j);
                    }
                    None => break,
                }
                j += 1;
            }
            if !cs.is_empty() {
                skip.push(i);
                unions.push((c[1].to_string(), cs));
            }
        }
    }
    // F# の Option は Rust の Option(Some は1引数の構築)
    cx.cases.push(("Some".into(), 1));
    cx.cases.push(("None".into(), 0));
    cx.fns.push(("Some".into(), 1));
    for (n, cs) in &unions {
        let copy = if cs.iter().all(|(_, t)| t.iter().all(|x| x != "String")) {
            ", Copy"
        } else {
            ""
        };
        out.push(format!("#[derive(Clone{copy}, Debug, PartialEq)]"));
        let body: Vec<String> = cs
            .iter()
            .map(|(c, t)| {
                if t.is_empty() {
                    c.clone()
                } else {
                    format!("{c}({})", t.join(", "))
                }
            })
            .collect();
        out.push(format!("enum {n} {{ {} }}", body.join(", ")));
        out.push(format!("use {n}::*;"));
        for (c, t) in cs {
            cx.cases.push((c.clone(), t.len()));
            if !t.is_empty() {
                cx.fns.push((c.clone(), 1));
            }
        }
    }
    for (n, fs) in &cx.recs {
        // F# のレコードは不変・構造的な等価。数値だけなら Copy も付ける
        let copy = if fs.iter().all(|(_, t)| t != "String") {
            ", Copy"
        } else {
            ""
        };
        out.push(format!("#[derive(Clone{copy}, Debug, PartialEq)]"));
        out.push(format!(
            "struct {n} {{ {} }}",
            fs.iter()
                .map(|(a, t)| format!("{a}: {t}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    // (インデント, 種類)
    let mut st: Vec<(usize, Kind)> = vec![];
    let mut entry = false;
    let close = |st: &mut Vec<(usize, Kind)>, out: &mut Vec<String>, ind: usize| {
        while let Some(&(i, k)) = st.last() {
            if i < ind {
                break;
            }
            st.pop();
            if k == Kind::Fn {
                // 最後の式を戻り値にする
                if let Some(last) = out.last_mut() {
                    if last.ends_with(';')
                        && !last.starts_with("let ")
                        && !last.contains("println!")
                        && !last.contains(" = ")
                    {
                        last.pop();
                    }
                }
                // 値を返さない(最後が文・ブロック)なら戻り値の型を外す(F# の unit)
                // 最後が値を返す match(腕が `,` で終わる)なら値を返す
                let n = out.len();
                let value_match = n >= 2 && out[n - 1] == "}" && out[n - 2].ends_with(',');
                // 1行の if 式(`if c { a } else { b }`)も値を返す
                let value_if = out
                    .last()
                    .map(|x| x.starts_with("if ") && x.contains("} else {") && !x.contains(';'))
                    .unwrap_or(false);
                let value_match = value_match || value_if;
                let unit = !value_match
                    && out
                        .last()
                        .map(|x| x.ends_with(';') || x.ends_with('}'))
                        .unwrap_or(true);
                if unit {
                    if let Some(h) = out.iter_mut().rev().find(|x| x.starts_with("fn ")) {
                        if let Some(p) = h.rfind(" -> ") {
                            *h = format!("{} {{", &h[..p]);
                        }
                    }
                }
            }
            out.push("}".into());
        }
    };
    for (n, raw) in lines.iter().enumerate() {
        if skip.contains(&n) {
            continue;
        }
        let ind = indent(raw);
        let l = raw.trim();
        let is_else = l == "else" || l.starts_with("elif ") || l.starts_with("else ");
        // else/elif は if と同じ深さ: その if 本体だけ閉じる
        let is_arm = l.starts_with("| ")
            && st
                .last()
                .map(|(i, _)| *i == ind || *i == ind + 1)
                .unwrap_or(false);
        close(
            &mut st,
            &mut out,
            if is_else || is_arm { ind + 1 } else { ind },
        );
        if is_else {
            // if 本体を閉じる
            if let Some(&(i, _)) = st.last() {
                if i >= ind {
                    st.pop();
                }
            }
            let last_close = out.last().map(|x| x == "}").unwrap_or(false);
            if last_close {
                out.pop();
            }
        }
        let next_ind = lines.get(n + 1).map(|x| indent(x)).unwrap_or(0);
        if l == "[<EntryPoint>]" {
            entry = true;
            continue;
        }
        if l.starts_with("open ") || l.starts_with("module ") || l.starts_with("namespace ") {
            continue;
        }
        if let Some(c) = fdef.captures(l).filter(|_| ind == 0) {
            let (fname, ps, rt, body) = (&c[1], &c[2], c.get(3).map(|x| x.as_str()), c[4].trim());
            if fname == "main" || entry {
                entry = false;
                out.push("fn main() {".into());
                st.push((ind, Kind::Main));
                continue;
            }
            let params: Vec<String> = param
                .captures_iter(ps)
                .map(|p| match (p.get(1), p.get(2), p.get(3)) {
                    (Some(a), Some(t), _) => {
                        let t = t.as_str();
                        if cx.recs.iter().any(|(n, _)| n == t) {
                            format!("{}: {t}", a.as_str())
                        } else {
                            format!("{}: {}", a.as_str(), ty(t))
                        }
                    }
                    (_, _, Some(a)) => {
                        // 本体で `match a with` の腕が共用体の場合なら、その型にする
                        let a = a.as_str();
                        let mut t = "i32".to_string();
                        let mut j = n + 1;
                        while j < lines.len() && indent(lines[j]) > ind {
                            if lines[j].trim() == format!("match {a} with") {
                                if let Some(arm) =
                                    lines.get(j + 1).and_then(|x| x.trim().strip_prefix("| "))
                                {
                                    let c = arm
                                        .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                                        .next()
                                        .unwrap_or("");
                                    if let Some((u, _)) =
                                        unions.iter().find(|(_, cs)| cs.iter().any(|(k, _)| k == c))
                                    {
                                        t = u.clone();
                                    }
                                    if c == "Some" || c == "None" {
                                        t = "Option<i32>".into();
                                    }
                                }
                            }
                            j += 1;
                        }
                        format!("{a}: {t}")
                    }
                    _ => String::new(),
                })
                .collect();
            let rec_ret = rt
                .filter(|t| cx.recs.iter().any(|(n, _)| n == t))
                .map(str::to_string)
                .or_else(|| rec_of(body, &cx));
            let mut ret: String = rec_ret.unwrap_or_else(|| ty(rt.unwrap_or("int")).to_string());
            // 本体が Some / None を返すなら Option<i32>
            let mut j = n + 1;
            while j < lines.len() && indent(lines[j]) > ind {
                let b = lines[j].trim();
                let tail = b.rsplit_once("->").map(|(_, x)| x.trim()).unwrap_or(b);
                if tail == "None" || tail.starts_with("Some ") || tail.starts_with("Some(") {
                    ret = "Option<i32>".into();
                }
                // 本体の値が判別共用体の場合(`then Rect (..)`・`else Circle n` を含む)なら、その型を返す
                let tail = tail.rsplit_once(" then ").map(|(_, x)| x).unwrap_or(tail);
                let tail = tail.strip_prefix("else ").unwrap_or(tail).trim();
                let head = tail.split([' ', '(']).next().unwrap_or("");
                if let Some((u, _)) = unions
                    .iter()
                    .find(|(_, cs)| cs.iter().any(|(k, _)| k == head))
                {
                    ret = u.clone();
                }
                j += 1;
            }
            if body.trim() == "None" || body.trim().starts_with("Some ") {
                ret = "Option<i32>".into();
            }
            out.push(format!("fn {fname}({}) -> {ret} {{", params.join(", ")));
            if body.is_empty() {
                st.push((ind, Kind::Fn));
            } else {
                out.push(expr(body, &cx));
                out.push("}".into());
            }
            continue;
        }
        let in_main = st.iter().any(|(_, k)| *k == Kind::Main);
        let (st_len, st0) = (st.len(), st.first().map(|x| x.0).unwrap_or(0));
        let mut opens = |s: String, out: &mut Vec<String>| {
            out.push(s);
            st.push((ind, Kind::Plain));
        };
        if let Some(r) = l.strip_prefix("let mutable ") {
            let (a, b) = r.split_once('=').unwrap_or((r, "0"));
            out.push(format!(
                "let mut {} = {};",
                a.trim().replace(':', ": ").replace("int", "i32"),
                expr(b, &cx)
            ));
        } else if let Some(r) = l.strip_prefix("let ") {
            let (a, b) = r.split_once('=').unwrap_or((r, "0"));
            out.push(format!("let {} = {};", a.trim(), expr(b, &cx)));
        } else if let Some(r) = l.strip_prefix("for ").and_then(|r| r.strip_suffix(" do")) {
            let re = crate::util::rxc(r"^(\w+)\s+in\s+(.+?)\s*\.\.\s*(.+)$").unwrap();
            let re2 = crate::util::rxc(r"^(\w+)\s*=\s*(.+?)\s+to\s+(.+)$").unwrap();
            match re.captures(r).or_else(|| re2.captures(r)) {
                Some(c) => opens(
                    format!(
                        "for {} in ({})..=({}) {{",
                        &c[1],
                        expr(&c[2], &cx),
                        expr(&c[3], &cx)
                    ),
                    &mut out,
                ),
                None if crate::util::rxc(r"^\w+\s+in\s+\w+$").unwrap().is_match(r) => {
                    // リストの走査: `for x in xs do`
                    let (v, xs) = r.split_once(" in ").unwrap();
                    opens(
                        format!("for {} in {}.iter().copied() {{", v.trim(), xs.trim()),
                        &mut out,
                    )
                }
                None => {
                    rep.push(format!("TODO(fs2rust): {name}: for の形が未対応: {l}"));
                    opens(format!("{{ // TODO: {l}"), &mut out);
                }
            }
        } else if let Some(r) = l.strip_prefix("while ").and_then(|r| r.strip_suffix(" do")) {
            opens(format!("while {} {{", expr(r, &cx)), &mut out);
        } else if let Some(r) = l.strip_prefix("if ").and_then(|r| r.strip_suffix(" then")) {
            opens(format!("if {} {{", expr(r, &cx)), &mut out);
        } else if let Some(r) = l
            .strip_prefix("elif ")
            .and_then(|r| r.strip_suffix(" then"))
        {
            opens(format!("}} else if {} {{", expr(r, &cx)), &mut out);
        } else if l == "else" {
            opens("} else {".into(), &mut out);
        } else if let Some(r) = l.strip_prefix("printfn ") {
            out.push(printf(r, true, &cx, rep));
        } else if let Some(r) = l.strip_prefix("printf ") {
            out.push(printf(r, false, &cx, rep));
        } else if l.contains("<-") {
            let (a, b) = l.split_once("<-").unwrap();
            out.push(format!("{} = {};", a.trim(), expr(b, &cx)));
        } else if in_main && st_len == 1 && next_ind <= st0 && l.chars().all(|c| c.is_ascii_digit())
        {
            // main の最後の終了コード
            if l != "0" {
                out.push(format!("std::process::exit({l});"));
            }
        } else if let Some(r) = l
            .strip_prefix("match ")
            .and_then(|r| r.strip_suffix(" with"))
        {
            opens(format!("match {} {{", expr(r, &cx)), &mut out);
        } else if let Some((pat, body)) = l.strip_prefix("| ").and_then(|r| r.split_once("->")) {
            // 腕: `| 1 | 2 -> 文`、`| x when x > 5 -> 文`
            let (pat, guard) = match pat.split_once(" when ") {
                Some((p, g)) => (p, format!(" if {}", expr(g, &cx))),
                None => (pat, String::new()),
            };
            // `Circle r` → `Circle(r)`、`Rect (w, h)` → `Rect(w, h)`
            let pats: Vec<String> = pat
                .split('|')
                .map(str::trim)
                .map(|p| match p.split_once(' ') {
                    Some((c, rest)) if cx.cases.iter().any(|(n, _)| n == c) => {
                        let rest = rest.trim();
                        if rest.starts_with('(') {
                            format!("{c}{rest}")
                        } else {
                            format!("{c}({rest})")
                        }
                    }
                    _ => p.to_string(),
                })
                .collect();
            let body = body.trim();
            if body.is_empty() {
                // 複数行の腕: 次の行から字下げされた本体
                // 腕の塊は match より1つ深い印にし、次の腕で閉じ、match は残す
                out.push(format!("{}{} => {{", pats.join(" | "), guard));
                st.push((ind + 1, Kind::Plain));
                continue;
            }
            let b = if let Some(r) = body.strip_prefix("printfn ") {
                printf(r, true, &cx, rep)
            } else if let Some(r) = body.strip_prefix("printf ") {
                printf(r, false, &cx, rep)
            } else if body == "()" {
                "{}".to_string()
            } else {
                // 値を返す腕
                out.push(format!(
                    "{}{} => {},",
                    pats.join(" | "),
                    guard,
                    expr(body, &cx)
                ));
                continue;
            };
            out.push(format!("{}{} => {{ {b} }}", pats.join(" | "), guard));
        } else if rec_re.is_match(l) {
            // レコード型は先頭で struct にした
        } else if l.starts_with("type ") || l.starts_with('|') {
            rep.push(format!("TODO(fs2rust): {name}: 未対応: {l}"));
            out.push(format!("// TODO: {l}"));
        } else {
            out.push(format!("{};", expr(l, &cx)));
        }
    }
    close(&mut st, &mut out, 0);
    let stem = std::path::Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or("main".into());
    vec![(format!("{stem}.rs"), out.join("\n") + "\n")]
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_fsharp_becomes_rust() {
        let mut r = vec![];
        let src = "let square x = x * x\n[<EntryPoint>]\nlet main argv =\n    let mutable t = 0\n    for i in 1 .. 3 do\n        t <- t + square i\n    if t = 14 then\n        printfn \"ok %d\" t\n    else\n        printfn \"ng\"\n    0\n";
        let o = &super::convert(src, "a.fs", &mut r)[0].1;
        assert!(o.contains("fn square(x: i32) -> i32 {\nx * x\n}"), "{o}");
        assert!(o.contains("for i in (1)..=(3) {"), "{o}");
        assert!(o.contains("t = t + square(i);"), "{o}");
        assert!(o.contains("if t == 14 {"), "{o}");
        assert!(o.contains("} else {\nprintln!(\"ng\");\n}"), "{o}");
        assert!(r.is_empty(), "{r:?}");
    }
}
