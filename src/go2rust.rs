//! `pl2pl go2rust`: 単純な Go(package main、関数、`:=`・`var`、for・if・else、`fmt.Println`・`fmt.Printf`、
//! int/float64/string/bool)を Rust へ変換する最初の一歩。ゴルーチン・チャネル・構造体・スライス・マップ・
//! インターフェース・エラー戻り値は TODO として残しレポートに載せる。
//! 注意: Go は整数の桁あふれで折り返すが、変換後の Rust は(debug では)パニックになる。
use regex::Regex;

/// 引数・戻り値の型。`[]T` は借用スライス `&[T]` にする(関数の中で append はできない)。
fn pty(t: &str) -> Option<String> {
    match t.trim().strip_prefix("[]") {
        Some(inner) => ty(inner).map(|x| format!("&[{x}]")),
        None => ty(t).map(String::from).or_else(|| {
            let n = t.trim();
            STRUCTS.with(|s| s.borrow().iter().any(|x| x == n)).then(|| n.to_string())
        }),
    }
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

/// 式の中の型変換 `float64(x)` / `int(x)` を `as` に直す(単純な場合のみ)。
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
    MAPS.with(|m| m.borrow().iter().find(|(k, _)| k == n).map(|(_, z)| z.clone()))
}

fn note_map(n: &str, vt: &str) {
    MAPS.with(|m| m.borrow_mut().push((n.to_string(), zero_of(vt).to_string())));
}

fn note_slice(n: &str) {
    SLICES.with(|s| s.borrow_mut().push(n.to_string()));
}

fn expr(e: &str) -> String {
    let lit = Regex::new(r"\[\](int|int64|float64|string|bool)\{([^{}]*)\}").unwrap();
    let e = lit.replace_all(e, |m: &regex::Captures| {
        format!("vec![{}]", &m[2])
    });
    let ln = Regex::new(r"\blen\((\w+)\)").unwrap();
    let e = ln.replace_all(&e, "($1.len() as i64)");
    let mut e = e.to_string();
    let maps: Vec<(String, String)> = MAPS.with(|m| m.borrow().clone());
    for (n, z) in maps {
        let r = Regex::new(&format!(r"\b{}\[([^\[\]]+)\]", regex::escape(&n))).unwrap();
        e = r.replace_all(&e, format!("{n}.get(&($1)).copied().unwrap_or({z})").as_str()).into_owned();
    }
    let ix = Regex::new(r"(\w+)\[([^\[\]]+)\]").unwrap();
    let e = ix.replace_all(&e, "$1[($2) as usize]");
    let c = Regex::new(r"\b(float64|int64|int)\(([^()]*)\)").unwrap();
    let mut s = e.to_string();
    let names = SLICES.with(|n| n.borrow().clone());
    for n in names {
        let r = Regex::new(&format!(r"([(,]\s*){}\s*([,)])", regex::escape(&n))).unwrap();
        for _ in 0..2 {
            s = r.replace_all(&s, format!("${{1}}&{n}${{2}}").as_str()).into_owned();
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
    let v = Regex::new(r"%(\.\d+)?[dvsfq]|%%").unwrap();
    let mut ok = true;
    let out = v.replace_all(f, |m: &regex::Captures| {
        let t = &m[0];
        if t == "%%" {
            return "%".to_string();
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

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let func = Regex::new(r"^func\s+(\w+)\((.*?)\)\s*(\([^)]*\)|[\w\.]*)\s*\{$").unwrap();
    let method = Regex::new(r"^func\s+\((\w+)\s+(\*?)(\w+)\)\s+(\w+)\((.*?)\)\s*([\w\.]*)\s*\{$").unwrap();
    let define = Regex::new(r"^(\w+)\s*:=\s*(.+)$").unwrap();
    let var = Regex::new(r"^var\s+(\w+)\s+(\w+)(?:\s*=\s*(.+))?$").unwrap();
    let for3 = Regex::new(r"^for\s+(\w+)\s*:=\s*(.+?);\s*(.+?);\s*(\w+)(\+\+|--)\s*\{$").unwrap();
    let print = Regex::new(r"^fmt\.(Println|Printf|Print)\((.*)\)$").unwrap();
    let incr = Regex::new(r"^([\w\.]+)(\+\+|--)$").unwrap();
    let mut out = String::from("#![allow(unused_mut, unused_variables, unused_parens)]\n");
    let mut stack: Vec<String> = Vec::new(); // 閉じる `}` のときに足す後処理
    let mut in_import = false;
    STRUCTS.with(|s| s.borrow_mut().clear());
    MAPS.with(|m| m.borrow_mut().clear());
    let blocks = Regex::new(r"(?s)type\s+(\w+)\s+struct\s*\{(.*?)\n\}").unwrap();
    let mut copy_ok: Vec<(String, bool)> = Vec::new();
    for b in blocks.captures_iter(src) {
        STRUCTS.with(|s| s.borrow_mut().push(b[1].to_string()));
        copy_ok.push((b[1].to_string(), !b[2].contains("string")));
    }
    let mut in_struct = false;
    let tstruct = Regex::new(r"^type\s+(\w+)\s+struct\s*\{$").unwrap();
    let sfield = Regex::new(r"^(\w+)\s+(\w+)$").unwrap();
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
        if in_struct {
            if l == "}" {
                in_struct = false;
                out.push_str("}\n");
            } else if let Some(c) = sfield.captures(l) {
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
            let d = if copy { "Clone, Copy, Debug" } else { "Clone, Debug" };
            out.push_str(&format!("#[derive({d})]\nstruct {} {{\n", &c[1]));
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
            let rt = if ret.is_empty() { Some(String::new()) } else { pty(ret) };
            match (ok, rt, STRUCTS.with(|s| s.borrow().iter().any(|x| x == tname))) {
                (true, Some(rt), true) => {
                    let r = if rt.is_empty() { String::new() } else { format!(" -> {rt}") };
                    let sf = if star == "*" { "&mut self" } else { "&self" };
                    let sep = if params.is_empty() { String::new() } else { format!(", {}", params.join(", ")) };
                    out.push_str(&format!("impl {tname} {{\nfn {mname}({sf}{sep}){r} {{\nlet {recv} = self;\n"));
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
            let mut params = Vec::new();
            let mut bad = false;
            // `a, b int` のように型を共有する書き方も受ける
            let mut pending: Vec<String> = Vec::new();
            for p in split_args(&c[2]) {
                let parts: Vec<&str> = p.split_whitespace().collect();
                if parts.len() == 1 {
                    pending.push(parts[0].to_string());
                } else if parts.len() == 2 {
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
                    Some(format!("({})", ts.into_iter().flatten().collect::<Vec<_>>().join(", ")))
                } else {
                    None
                }
            } else {
                pty(ret)
            };
            if bad || !pending.is_empty() || rt.is_none() {
                todo(rep, &mut out, "対応外の関数シグネチャ");
                stack.push(String::new());
                out.push_str("fn __todo() {\n");
                continue;
            }
            let rt = rt.unwrap();
            let r = if rt.is_empty() { String::new() } else { format!(" -> {rt}") };
            out.push_str(&format!("fn {}({}){r} {{\n", &c[1], params.join(", ")));
            stack.push(String::new());
            continue;
        }
        if let Some(c) = for3.captures(l) {
            out.push_str(&format!("{{ let mut {} = {}; while {} {{\n", &c[1], expr(&c[2]), expr(&c[3])));
            let op = if &c[5] == "++" { "+=" } else { "-=" };
            stack.push(format!("{} {op} 1;\n}} ", &c[4]));
            continue;
        }
        if l == "for {" {
            out.push_str("loop {\n");
            stack.push(String::new());
            continue;
        }
        let rng = Regex::new(r"^for\s+(\w+)\s*,\s*(\w+)\s*:=\s*range\s+(\w+)\s*\{$").unwrap();
        if let Some(c) = rng.captures(l) {
            let (i, v, sl) = (&c[1], &c[2], &c[3]);
            if map_zero(sl).is_some() {
                todo(rep, &mut out, "マップの range(順序が Go では不定)");
                out.push_str("{\n");
                stack.push(String::new());
                continue;
            }
            match (i == "_", v == "_") {
                (true, false) => out.push_str(&format!("for {v} in {sl}.iter().copied() {{
")),
                (false, true) => out.push_str(&format!("for {i} in 0..({sl}.len() as i64) {{
")),
                (false, false) => out.push_str(&format!("for ({i}, {v}) in {sl}.iter().copied().enumerate().map(|(a, b)| (a as i64, b)) {{
")),
                _ => out.push_str(&format!("for _ in {sl}.iter() {{
")),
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
            out.push_str(&format!("}} else if {} {{\n", expr(rest.trim_end_matches('{').trim())));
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
        if l == "}" {
            let post = stack.pop().unwrap_or_default();
            if post == "\u{1}impl" {
                out.push_str("}\n}\n");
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
                        let f = f.strip_suffix("\\n\"").map(|s| format!("{s}\"")).unwrap_or(f);
                        let nl = args[0].ends_with("\\n\"");
                        let m = if nl { "println" } else { "print" };
                        let rest: Vec<String> = args[1..].iter().map(|a| expr(a)).collect();
                        let tail = if rest.is_empty() { String::new() } else { format!(", {}", rest.join(", ")) };
                        out.push_str(&format!("{m}!({f}{tail});\n"));
                    } else {
                        todo(rep, &mut out, "対応外の書式");
                    }
                }
                "Println" | "Print" => {
                    let n = args.len();
                    let f = vec!["{}"; n].join(" ");
                    let rest: Vec<String> = args.iter().map(|a| expr(a)).collect();
                    let m = if &c[1] == "Println" { "println" } else { "print" };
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
        let vslice = Regex::new(r"^var\s+(\w+)\s+\[\](\w+)$").unwrap();
        if let Some(c) = vslice.captures(l) {
            match ty(&c[2]) {
                Some(t) => {
                    note_slice(&c[1]);
                    out.push_str(&format!("let mut {}: Vec<{t}> = Vec::new();
", &c[1]))
                }
                None => todo(rep, &mut out, "対応外の型"),
            }
            continue;
        }
        if let Some(c) = var.captures(l) {
            match ty(&c[2]) {
                Some(t) => {
                    let init = c.get(3).map(|m| expr(m.as_str())).unwrap_or_else(|| match t {
                        "f64" => "0.0".into(),
                        "bool" => "false".into(),
                        "&str" => "\"\"".into(),
                        _ => "0".into(),
                    });
                    out.push_str(&format!("let mut {}: {t} = {init};\n", &c[1]));
                }
                None => todo(rep, &mut out, "対応外の型"),
            }
            continue;
        }
        let mapdef = Regex::new(r"^(\w+)\s*:=\s*map\[(\w+)\](\w+)\{(.*)\}$").unwrap();
        if let Some(c) = mapdef.captures(l) {
            match (ty(&c[2]), ty(&c[3])) {
                (Some(kt), Some(vt)) => {
                    note_map(&c[1], vt);
                    let mut items = Vec::new();
                    for it in split_args(&c[4]) {
                        match it.split_once(':') {
                            Some((k, v)) => items.push(format!("({}, {})", expr(k.trim()), expr(v.trim()))),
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
        let mapok = Regex::new(r"^(\w+)\s*,\s*(\w+)\s*:=\s*(\w+)\[(.+)\]$").unwrap();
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
        let del = Regex::new(r"^delete\((\w+),\s*(.+)\)$").unwrap();
        if let Some(c) = del.captures(l) {
            if map_zero(&c[1]).is_some() {
                out.push_str(&format!("{}.remove(&({}));\n", &c[1], expr(&c[2])));
                continue;
            }
        }
        let idx = Regex::new(r"^(\w+)\[(.+?)\]\s*(\+\+|--|[+\-*/%]?=)\s*(.*)$").unwrap();
        if let Some(c) = idx.captures(l) {
            let (n, k, op, rhs) = (&c[1], expr(&c[2]), &c[3], c[4].trim());
            if let Some(z) = map_zero(n) {
                match op {
                    "=" => out.push_str(&format!("{n}.insert({k}, {});\n", expr(rhs))),
                    "++" | "--" => {
                        let o = if op == "++" { "+=" } else { "-=" };
                        out.push_str(&format!("*{n}.entry({k}).or_insert({z}) {o} 1;\n"));
                    }
                    _ => out.push_str(&format!("*{n}.entry({k}).or_insert({z}) {op} {};\n", expr(rhs))),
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
        let multi = Regex::new(r"^(\w+(?:\s*,\s*\w+)+)\s*:=\s*(.+)$").unwrap();
        if let Some(c) = multi.captures(l) {
            let names: Vec<String> = c[1].split(',').map(|x| format!("mut {}", x.trim())).collect();
            out.push_str(&format!("let ({}) = {};\n", names.join(", "), expr(&c[2])));
            continue;
        }
        if let Some(c) = define.captures(l) {
            if c[2].starts_with("[]") {
                note_slice(&c[1]);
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
        let swap = Regex::new(r"^(\w+),\s*(\w+)\s*=\s*([^,]+),\s*(.+)$").unwrap();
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
        let app = Regex::new(r"^(\w+)\s*=\s*append\((\w+),\s*(.+)\)$").unwrap();
        if let Some(c) = app.captures(l) {
            if c[1] == c[2] {
                out.push_str(&format!("{}.push({});
", &c[1], expr(&c[3])));
                continue;
            }
        }
        let assign = Regex::new(r"^([\w\.]+)\s*([+\-*/%]?=)\s*(.+)$").unwrap();
        if let Some(c) = assign.captures(l) {
            out.push_str(&format!("{} {} {};\n", &c[1], &c[2], expr(&c[3])));
            continue;
        }
        let call = Regex::new(r"^[\w\.]+\(.*\)$").unwrap();
        if call.is_match(l) {
            out.push_str(&format!("{};\n", expr(l)));
            continue;
        }
        todo(rep, &mut out, "対応外の文");
    }
    let rname = name.rsplit('/').next().unwrap_or(name).trim_end_matches(".go").to_string() + ".rs";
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
        assert!(s.contains("while (i < 3)") || s.contains("while i < 3"));
        assert!(s.contains("println!(\"{}\", f(x, 2));"));
    }

    #[test]
    fn unsupported_is_reported() {
        let mut rep = Vec::new();
        convert("package main\nfunc main() {\n\tgo run()\n}\n", "b.go", &mut rep);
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
    fn range_over_map_is_reported() {
        let mut rep = Vec::new();
        convert("package main\nfunc main() {\n\tm := map[string]int{\"a\": 1}\n\tfor k, v := range m {\n\t}\n}\n", "f.go", &mut rep);
        assert_eq!(rep.len(), 1);
    }
}
