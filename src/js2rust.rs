//! `pl2pl js2rust`: 単純な JavaScript(`let`/`const`/`var`・`function`・for/while/if/else・
//! `console.log`・テンプレート文字列・数値・文字列・真偽値)を Rust へ変換する最初の一歩。
//! JavaScript の数値は全て f64 なので、Rust でも f64 に統一する(整数リテラルは `2.0` にする)。
//! オブジェクト・配列・クロージャ・非同期・クラス・例外・文字列を返す関数は TODO として残しレポートに載せる。
//! 検証には Node.js ではなく RNode.js(Rust 製、Boa)を使える。
use regex::Regex;

/// 文字列リテラルの外側だけに `f` を適用する。
fn outside<F: Fn(&str) -> String>(s: &str, f: F) -> String {
    let (mut out, mut cur, mut q): (String, String, Option<char>) = (String::new(), String::new(), None);
    let mut esc = false;
    for ch in s.chars() {
        match q {
            Some(c) => {
                cur.push(ch);
                if esc {
                    esc = false;
                } else if ch == '\\' {
                    esc = true;
                } else if ch == c {
                    out.push_str(&cur);
                    cur.clear();
                    q = None;
                }
            }
            None => {
                if ch == '"' || ch == '\'' || ch == '`' {
                    out.push_str(&f(&cur));
                    cur.clear();
                    cur.push(ch);
                    q = Some(ch);
                } else {
                    cur.push(ch);
                }
            }
        }
    }
    if q.is_some() {
        out.push_str(&cur);
    } else {
        out.push_str(&f(&cur));
    }
    out
}

fn split_args(a: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut q): (Vec<String>, String, i32, Option<char>) = (Vec::new(), String::new(), 0, None);
    for ch in a.chars() {
        match q {
            Some(c) => {
                cur.push(ch);
                if ch == c {
                    q = None;
                }
            }
            None => match ch {
                '"' | '\'' | '`' => {
                    q = Some(ch);
                    cur.push(ch)
                }
                '(' | '[' | '{' => {
                    depth += 1;
                    cur.push(ch)
                }
                ')' | ']' | '}' => {
                    depth -= 1;
                    cur.push(ch)
                }
                c if c == sep && depth == 0 => out.push(std::mem::take(&mut cur).trim().to_string()),
                _ => cur.push(ch),
            },
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn expr(e: &str) -> String {
    let math = Regex::new(r"Math\.(sqrt|abs|floor|ceil|pow|max|min)\(([^()]*)\)").unwrap();
    let mut s = e.trim().replace("Math.PI", "std::f64::consts::PI");
    s = outside(&s, |t| t.replace("===", "==").replace("!==", "!="));
    for _ in 0..4 {
        let n = math.replace_all(&s, |m: &regex::Captures| {
            let a = split_args(&m[2], ',');
            match (&m[1], a.len()) {
                ("sqrt", 1) => format!("(({}) as f64).sqrt()", a[0]),
                ("abs", 1) => format!("(({}) as f64).abs()", a[0]),
                ("floor", 1) => format!("(({}) as f64).floor()", a[0]),
                ("ceil", 1) => format!("(({}) as f64).ceil()", a[0]),
                ("pow", 2) => format!("(({}) as f64).powf({})", a[0], a[1]),
                ("max", 2) => format!("(({}) as f64).max({})", a[0], a[1]),
                ("min", 2) => format!("(({}) as f64).min({})", a[0], a[1]),
                _ => m[0].to_string(),
            }
        });
        if n == s {
            break;
        }
        s = n.into_owned();
    }
    let lit = Regex::new(r"(^|[^\w\.])(\d+)([^\w\.]|$)").unwrap();
    outside(&s, |t| {
        let mut cur = t.to_string();
        for _ in 0..3 {
            cur = lit.replace_all(&cur, "${1}${2}.0${3}").into_owned();
        }
        cur
    })
}

fn is_str_lit(a: &str) -> bool {
    let a = a.trim();
    a.len() >= 2 && (a.starts_with('"') && a.ends_with('"') && a.matches('"').count() == 2 || a.starts_with('\'') && a.ends_with('\'') && a.matches('\'').count() == 2)
}

fn lit_body(a: &str) -> String {
    a[1..a.len() - 1].replace('{', "{{").replace('}', "}}")
}

/// `console.log(..)` の引数を (書式, 引数列) にする。
fn log_format(args: &[String]) -> Option<(String, Vec<String>)> {
    let mut fmt: Vec<String> = Vec::new();
    let mut vals = Vec::new();
    for a in args {
        if is_str_lit(a) {
            fmt.push(lit_body(a));
        } else if a.starts_with('`') && a.ends_with('`') && a.len() >= 2 {
            let body = &a[1..a.len() - 1];
            let hole = Regex::new(r"\$\{([^{}]+)\}").unwrap();
            let mut hv = Vec::new();
            let f = hole.replace_all(&body.replace('{', "\u{1}").replace('}', "\u{2}"), "$0").into_owned();
            let _ = f;
            let mut rest = body.to_string();
            let mut out = String::new();
            while let Some(m) = hole.find(&rest) {
                out.push_str(&rest[..m.start()].replace('{', "{{").replace('}', "}}"));
                out.push_str("{}");
                hv.push(expr(&rest[m.start() + 2..m.end() - 1]));
                rest = rest[m.end()..].to_string();
            }
            out.push_str(&rest.replace('{', "{{").replace('}', "}}"));
            fmt.push(out);
            vals.extend(hv);
        } else if split_args(a, '+').len() > 1 && (a.contains('"') || a.contains('\'')) {
            let parts = split_args(a, '+');
            let mut f = String::new();
            for p in parts {
                if is_str_lit(&p) {
                    f.push_str(&lit_body(&p));
                } else if p.contains('"') || p.contains('\'') || p.is_empty() {
                    return None;
                } else {
                    f.push_str("{}");
                    vals.push(expr(&p));
                }
            }
            fmt.push(f);
        } else if a.contains('"') || a.contains('\'') || a.contains('`') {
            return None;
        } else {
            fmt.push("{}".to_string());
            vals.push(expr(a));
        }
    }
    Some((fmt.join(" "), vals))
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let func = Regex::new(r"^function\s+(\w+)\s*\((.*)\)\s*\{$").unwrap();
    let decl = Regex::new(r"^(?:let|const|var)\s+(\w+)\s*=\s*(.+?);?$").unwrap();
    let for3 = Regex::new(r"^for\s*\(\s*(?:let|var)\s+(\w+)\s*=\s*(.+?);\s*(.+?);\s*(\w+)(\+\+|--)\s*\)\s*\{$").unwrap();
    let assign = Regex::new(r"^(\w+)\s*([+\-*/%]?=)\s*(.+?);?$").unwrap();
    let incr = Regex::new(r"^(\w+)(\+\+|--);?$").unwrap();
    let log = Regex::new(r"^console\.log\((.*)\);?$").unwrap();
    let call = Regex::new(r"^\w+\(.*\);?$").unwrap();
    let mut out = String::from("#![allow(unused_mut, unused_variables, unused_parens, dead_code)]\n");
    // 関数が値を返すか(`return expr` を含むか)を先に調べる
    let mut returns: Vec<String> = Vec::new();
    {
        let mut cur: Option<String> = None;
        for raw in src.lines() {
            let l = raw.trim();
            if let Some(c) = func.captures(l) {
                cur = Some(c[1].to_string());
            }
            if let Some(f) = &cur {
                if l.starts_with("return ") {
                    returns.push(f.clone());
                }
            }
        }
    }
    let mut stack: Vec<String> = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let l = raw.trim();
        let todo = |rep: &mut Vec<String>, out: &mut String, why: &str| {
            rep.push(format!("{name}:{}: TODO(js2rust) {why}: {l}", i + 1));
            out.push_str(&format!("// TODO(js2rust) {why}: {l}\n"));
        };
        if l.is_empty() {
            continue;
        }
        if l.starts_with("//") {
            out.push_str(&format!("{l}\n"));
            continue;
        }
        if l == "}" || l == "};" {
            let post = stack.pop().unwrap_or_default();
            out.push_str(&post);
            out.push_str("}\n");
            continue;
        }
        if l == "} else {" {
            out.push_str("} else {\n");
            continue;
        }
        if let Some(r) = l.strip_prefix("} else if ") {
            let cond = r.trim_end_matches('{').trim();
            out.push_str(&format!("}} else if {} {{\n", expr(strip_paren(cond))));
            continue;
        }
        if let Some(c) = func.captures(l) {
            let ps: Vec<String> = split_args(&c[2], ',').iter().map(|p| format!("{p}: f64")).collect();
            let r = if returns.contains(&c[1].to_string()) { " -> f64" } else { "" };
            let fname = if &c[1] == "main" { "main_js" } else { &c[1] };
            out.push_str(&format!("fn {fname}({}){r} {{\n", ps.join(", ")));
            stack.push(String::new());
            continue;
        }
        if let Some(c) = for3.captures(l) {
            let op = if &c[5] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{{ let mut {}: f64 = {}; while {} {{\n", &c[1], expr(&c[2]), expr(&c[3])));
            stack.push(format!("{} {op} 1.0;\n}} ", &c[4]));
            continue;
        }
        if let Some(r) = l.strip_prefix("while") {
            if let Some(cond) = r.trim().strip_suffix('{') {
                out.push_str(&format!("while {} {{\n", expr(strip_paren(cond.trim()))));
                stack.push(String::new());
                continue;
            }
        }
        if let Some(r) = l.strip_prefix("if") {
            if let (true, Some(cond)) = (r.starts_with(' ') || r.starts_with('('), r.trim().strip_suffix('{')) {
                out.push_str(&format!("if {} {{\n", expr(strip_paren(cond.trim()))));
                stack.push(String::new());
                continue;
            }
        }
        if let Some(c) = log.captures(l) {
            let args = split_args(&c[1], ',');
            if args.is_empty() {
                out.push_str("println!();\n");
            } else {
                match log_format(&args) {
                    Some((f, v)) => {
                        let tail = if v.is_empty() { String::new() } else { format!(", {}", v.join(", ")) };
                        out.push_str(&format!("println!(\"{f}\"{tail});\n"));
                    }
                    None => todo(rep, &mut out, "対応外の console.log"),
                }
            }
            continue;
        }
        if let Some(c) = decl.captures(l) {
            let v = c[2].trim();
            if is_str_lit(v) {
                out.push_str(&format!("let mut {} = \"{}\";\n", &c[1], &v[1..v.len() - 1]));
            } else if v == "true" || v == "false" {
                out.push_str(&format!("let mut {}: bool = {v};\n", &c[1]));
            } else if v.starts_with('[') || v.starts_with('{') || v.contains("=>") || v.contains("function") || v.contains("new ") || v.contains('"') || v.contains('\'') || v.contains('`') {
                todo(rep, &mut out, "対応外の初期化");
            } else {
                out.push_str(&format!("let mut {}: f64 = {};\n", &c[1], expr(v)));
            }
            continue;
        }
        if let Some(c) = incr.captures(l) {
            let op = if &c[2] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{} {op} 1.0;\n", &c[1]));
            continue;
        }
        if let Some(r) = l.strip_prefix("return") {
            let r = r.trim().trim_end_matches(';').trim();
            if r.is_empty() {
                out.push_str("return;\n");
            } else if r.contains('"') || r.contains('\'') || r.contains('`') {
                todo(rep, &mut out, "文字列を返す return");
            } else {
                out.push_str(&format!("return {};\n", expr(r)));
            }
            continue;
        }
        if l == "break;" || l == "continue;" || l == "break" || l == "continue" {
            out.push_str(&format!("{};\n", l.trim_end_matches(';')));
            continue;
        }
        if let Some(c) = assign.captures(l) {
            if c[3].contains('"') || c[3].contains('\'') || c[3].contains('`') {
                todo(rep, &mut out, "文字列の代入");
            } else {
                out.push_str(&format!("{} {} {};\n", &c[1], &c[2], expr(&c[3])));
            }
            continue;
        }
        if call.is_match(l) {
            out.push_str(&format!("{};\n", expr(l.trim_end_matches(';'))));
            continue;
        }
        todo(rep, &mut out, "対応外の文");
    }
    // main 関数を持たないスクリプトは、トップレベルの文を `fn main()` に包む(最小の形: 関数定義以外の文を集める)
    let rname = name.rsplit('/').next().unwrap_or(name).trim_end_matches(".js").to_string() + ".rs";
    vec![(rname, wrap_main(&out))]
}

fn strip_paren(c: &str) -> &str {
    c.strip_prefix('(').and_then(|x| x.strip_suffix(')')).unwrap_or(c)
}

/// 関数定義の外にある文を `fn main()` に集める(JS はトップレベルに文を書けるため)。
/// `fn ` で始まる行から対応する閉じ括弧までを関数、それ以外をトップレベルの文として、ブロックごとに振り分ける。
fn wrap_main(rust: &str) -> String {
    let mut header = String::new();
    let mut funcs = String::new();
    let mut top = String::new();
    let mut depth = 0i32;
    let mut in_fn = false;
    for l in rust.lines() {
        if depth == 0 && l.starts_with("#![") {
            header.push_str(l);
            header.push('\n');
            continue;
        }
        if depth == 0 {
            in_fn = l.starts_with("fn ");
        }
        let target = if in_fn { &mut funcs } else { &mut top };
        target.push_str(l);
        target.push('\n');
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
    }
    format!("{header}{funcs}fn main() {{
{top}}}
")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basics() {
        let src = "function add(a, b) {\n  return a + b;\n}\nlet x = add(1, 2);\nfor (let i = 0; i < 3; i++) {\n  x += i;\n}\nconsole.log(\"x=\" + x, `y=${x * 2}`);\n";
        let mut rep = Vec::new();
        let o = convert(src, "a.js", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn add(a: f64, b: f64) -> f64 {"));
        assert!(s.contains("let mut x: f64 = add(1.0, 2.0);"));
        assert!(s.contains("while i < 3.0 {"));
        assert!(s.contains("println!(\"x={} y={}\", x, x * 2.0);"));
        assert!(s.contains("fn main() {"));
    }

    #[test]
    fn unsupported_is_reported() {
        let mut rep = Vec::new();
        convert("const a = [1, 2];\n", "b.js", &mut rep);
        assert_eq!(rep.len(), 1);
    }
}
