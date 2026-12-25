//! `pl2pl js2rust`: 単純な JavaScript(`let`/`const`/`var`・`function`・for/while/if/else・
//! `console.log`・テンプレート文字列・数値・文字列・真偽値)を Rust へ変換する最初の一歩。
//! JavaScript の数値は全て f64 なので、Rust でも f64 に統一する(整数リテラルは `2.0` にする)。
//! オブジェクト・配列・クロージャ・非同期・クラス・例外・文字列を返す関数は TODO として残しレポートに載せる。
//! 検証には Node.js ではなく RNode.js(Rust 製、Boa)を使える。

/// 文字列リテラルの外側だけに `f` を適用する。
fn outside<F: Fn(&str) -> String>(s: &str, f: F) -> String {
    let (mut out, mut cur, mut q): (String, String, Option<char>) =
        (String::new(), String::new(), None);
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

/// `function* g() { yield a; }` を、値を集めて返す普通の関数にする(遅延評価ではなく、有限のジェネレーターだけ正しい)。
fn desugar_generators(src: &str) -> String {
    let head = crate::util::rxc(r"^(\s*)function\*\s*(\w+)\s*\((.*)\)\s*\{\s*$").unwrap();
    let mut out = Vec::new();
    let mut depth_stack: Vec<i32> = Vec::new();
    let mut depth = 0i32;
    for line in src.lines() {
        let opens = line.matches('{').count() as i32;
        let closes = line.matches('}').count() as i32;
        if let Some(c) = head.captures(line) {
            out.push(format!("{}function {}({}) {{", &c[1], &c[2], &c[3]));
            out.push(format!("{}  const __y = [];", &c[1]));
            depth_stack.push(depth);
            depth += opens - closes;
            continue;
        }
        let in_gen = !depth_stack.is_empty();
        let trimmed = line.trim();
        if in_gen && trimmed.starts_with("yield ") {
            let v = trimmed
                .trim_start_matches("yield ")
                .trim_end_matches(';')
                .trim();
            out.push(format!(
                "{}__y.push({v});",
                &line[..line.len() - line.trim_start().len()]
            ));
            continue;
        }
        depth += opens - closes;
        if in_gen && trimmed == "}" && depth == *depth_stack.last().unwrap() {
            depth_stack.pop();
            out.push(format!(
                "{}  return __y;",
                &line[..line.len() - line.trim_start().len()]
            ));
        }
        out.push(line.to_string());
    }
    let mut s = out.join("\n");
    if src.ends_with('\n') {
        s.push('\n');
    }
    s
}

pub(crate) fn split_args(a: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut q): (Vec<String>, String, i32, Option<char>) =
        (Vec::new(), String::new(), 0, None);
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
                c if c == sep && depth == 0 => {
                    out.push(std::mem::take(&mut cur).trim().to_string())
                }
                _ => cur.push(ch),
            },
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

thread_local! {
    /// 配列変数の名前(`.length` や添字、関数への受け渡しで使う)。
    static VECS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// 文字列変数の名前(`+=` での連結、`.length` で使う)。
    static STRS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn is_str_var(n: &str) -> bool {
    STRS.with(|v| v.borrow().iter().any(|x| x == n))
}

fn str_length(e: &str) -> String {
    let names = STRS.with(|v| v.borrow().clone());
    let mut s = e.to_string();
    for n in &names {
        let len = crate::util::rxc(&format!(r"\b{}\.length\b", regex::escape(n))).unwrap();
        s = len
            .replace_all(&s, format!("({n}.len() as f64)").as_str())
            .into_owned();
    }
    s
}

fn note_vec(n: &str) {
    VECS.with(|v| v.borrow_mut().push(n.to_string()));
}

/// `Math.fn(args)` を、括弧の対応を見ながら Rust のメソッド呼び出しに直す(引数の中の呼び出しも可)。
fn rewrite_math(s: &str) -> String {
    let names = ["sqrt", "abs", "floor", "ceil", "pow", "max", "min"];
    let mut cur = s.to_string();
    for _ in 0..8 {
        let Some(pos) = cur.find("Math.") else { break };
        let rest = &cur[pos + 5..];
        let Some(fname) = names.iter().find(|n| rest.starts_with(&format!("{n}("))) else {
            break;
        };
        let open = pos + 5 + fname.len();
        let bytes: Vec<char> = cur[open..].chars().collect();
        let mut depth = 0i32;
        let mut end = None;
        for (k, ch) in bytes.iter().enumerate() {
            if *ch == '(' {
                depth += 1;
            } else if *ch == ')' {
                depth -= 1;
                if depth == 0 {
                    end = Some(k);
                    break;
                }
            }
        }
        let Some(end) = end else { break };
        let inner: String = bytes[1..end].iter().collect();
        let after: String = bytes[end + 1..].iter().collect();
        let a = split_args(&rewrite_math(&inner), ',');
        let repl = match (*fname, a.len()) {
            ("sqrt", 1) => format!("(({}) as f64).sqrt()", a[0]),
            ("abs", 1) => format!("(({}) as f64).abs()", a[0]),
            ("floor", 1) => format!("(({}) as f64).floor()", a[0]),
            ("ceil", 1) => format!("(({}) as f64).ceil()", a[0]),
            ("pow", 2) => format!("(({}) as f64).powf({})", a[0], a[1]),
            ("max", 2) => format!("(({}) as f64).max({})", a[0], a[1]),
            ("min", 2) => format!("(({}) as f64).min({})", a[0], a[1]),
            _ => break,
        };
        cur = format!("{}{}{}", &cur[..pos], repl, after);
    }
    cur
}

/// 三項演算子 `c ? a : b` を `(if c { a } else { b })` にする(括弧の外の最初の `?` と、対応する `:` だけ。入れ子は else 側のみ)。
fn ternary(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let (mut depth, mut q, mut qi) = (0i32, None::<char>, None::<usize>);
    let mut nest = 0i32;
    for (i, &c) in b.iter().enumerate() {
        if let Some(qc) = q {
            if c == qc {
                q = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => q = Some(c),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '?' if depth == 0 => {
                if qi.is_none() {
                    qi = Some(i);
                } else {
                    nest += 1;
                }
            }
            ':' if depth == 0 && qi.is_some() => {
                if nest > 0 {
                    nest -= 1;
                } else {
                    let q0 = qi.unwrap();
                    let c0: String = b[..q0].iter().collect();
                    let a: String = b[q0 + 1..i].iter().collect();
                    let e: String = b[i + 1..].iter().collect();
                    return format!(
                        "(if {} {{ {} }} else {{ {} }})",
                        c0.trim(),
                        a.trim(),
                        ternary(e.trim())
                    );
                }
            }
            _ => {}
        }
    }
    s.to_string()
}

/// 文字列メソッド(`indexOf` `includes` `slice` `substring` `replace` `charAt` `repeat` など)を Rust の文字列メソッドにする。
/// 位置はバイト単位(非 ASCII では JS の UTF-16 と異なる)。
fn str_methods(e: &str) -> String {
    let id = r"([A-Za-z_]\w*)";
    let mut s = e.to_string();
    let rules: [(&str, &str); 14] = [
        (
            r"\.slice\(\s*(\d+)\s*,\s*-(\d+)\s*\)",
            ".get(${2}usize..${1}.len().saturating_sub(${3}usize)).unwrap_or_default()",
        ),
        (
            r"\.slice\(\s*-(\d+)\s*\)",
            ".get(${1}.len().saturating_sub(${2}usize)..).unwrap_or_default()",
        ),
        (r"\.toUpperCase\(\)", ".to_uppercase()"),
        (r"\.toLowerCase\(\)", ".to_lowercase()"),
        (r"\.includes\(([^()]*)\)", ".contains($2)"),
        (r"\.startsWith\(([^()]*)\)", ".starts_with($2)"),
        (r"\.endsWith\(([^()]*)\)", ".ends_with($2)"),
        (r"\.repeat\(([^(),]*)\)", ".repeat(($2) as usize)"),
        (
            r"\.replace\(([^(),]*),\s*([^(),]*)\)",
            ".replacen($2, $3, 1usize)",
        ),
        (
            r"\.replaceAll\(([^(),]*),\s*([^(),]*)\)",
            ".replace($2, $3)",
        ),
        (
            r"\.charAt\(([^()]*)\)",
            ".chars().nth(($2) as usize).map(|c| c.to_string()).unwrap_or_default()",
        ),
        (
            r"\.indexOf\(([^()]*)\)",
            ".find($2).map(|i| i as f64).unwrap_or(-1.0)",
        ),
        (
            r"\.(?:slice|substring)\(([^(),]+),\s*([^(),]+)\)",
            ".get(($2) as usize..($3) as usize).unwrap_or_default()",
        ),
        (
            r"\.(?:slice|substring)\(([^(),]+)\)",
            ".get(($2) as usize..).unwrap_or_default()",
        ),
    ];
    for (re, to) in rules {
        let re = crate::util::rxc(&format!(r"{id}{re}")).unwrap();
        let rep = format!("${{1}}{to}");
        s = re.replace_all(&s, rep.as_str()).into_owned();
    }
    let names = VECS.with(|v| v.borrow().clone());
    for n in names {
        let re = crate::util::rxc(&format!(
            r"\b{}\.findIndex\(\s*(\w+)\s*=>\s*([^()]*(?:\([^()]*\)[^()]*)*)\)",
            regex::escape(&n)
        ))
        .unwrap();
        s = re
            .replace_all(
                &s,
                format!(
                    "({n}.iter().position(|&${{1}}| ${{2}}).map(|i| i as f64).unwrap_or(-1.0))"
                )
                .as_str(),
            )
            .into_owned();
        let re = crate::util::rxc(&format!(
            r"\b{}\.find\(\s*(\w+)\s*=>\s*([^()]*(?:\([^()]*\)[^()]*)*)\)",
            regex::escape(&n)
        ))
        .unwrap();
        s = re.replace_all(&s, format!("({n}.iter().copied().find(|&${{1}}| ${{2}}).map(|v| v.to_string()).unwrap_or(\"undefined\".to_string()))").as_str()).into_owned();
    }
    s
}
fn expr(e: &str) -> String {
    ternary(&expr_plain(e))
}

fn expr_plain(e: &str) -> String {
    let e = &array_syntax(&str_length(e));
    let e = &str_methods(e);
    let mut s = e.trim().replace("Math.PI", "std::f64::consts::PI");
    s = outside(&s, |t| t.replace("===", "==").replace("!==", "!="));
    s = rewrite_math(&s);
    let lit = crate::util::rxc(r"(^|[^\w\.])(\d+)([^\w\.]|$)").unwrap();
    outside(&s, |t| {
        let mut cur = t.to_string();
        for _ in 0..3 {
            cur = lit.replace_all(&cur, "${1}${2}.0${3}").into_owned();
        }
        cur
    })
}

/// `a.length` → `(a.len() as f64)`、`a[i]` → `a[(i) as usize]`、配列変数を関数へ渡すとき `&` を付ける。
fn array_syntax(e: &str) -> String {
    let e = &str_length(e);
    let names = VECS.with(|v| v.borrow().clone());
    if names.is_empty() {
        return e.to_string();
    }
    let mut s = e.to_string();
    for n in &names {
        let len = crate::util::rxc(&format!(r"\b{}\.length\b", regex::escape(n))).unwrap();
        s = len
            .replace_all(&s, format!("({n}.len() as f64)").as_str())
            .into_owned();
        let ix = crate::util::rxc(&format!(r"\b{}\[([^\[\]]+)\]", regex::escape(n))).unwrap();
        s = ix
            .replace_all(&s, format!("{n}[(${{1}}) as usize]").as_str())
            .into_owned();
        let arg = crate::util::rxc(&format!(r"([(,]\s*){}\s*([,)])", regex::escape(n))).unwrap();
        for _ in 0..2 {
            s = arg
                .replace_all(&s, format!("${{1}}&{n}${{2}}").as_str())
                .into_owned();
        }
    }
    s
}

fn is_str_lit(a: &str) -> bool {
    let a = a.trim();
    a.len() >= 2
        && (a.starts_with('"') && a.ends_with('"') && a.matches('"').count() == 2
            || a.starts_with('\'') && a.ends_with('\'') && a.matches('\'').count() == 2)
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
            let hole = crate::util::rxc(r"\$\{([^{}]+)\}").unwrap();
            let mut hv = Vec::new();
            let f = hole
                .replace_all(&body.replace('{', "\u{1}").replace('}', "\u{2}"), "$0")
                .into_owned();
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
        } else if crate::util::rxc(r"^[A-Za-z_][\w.]*(\([^()]*(\([^()]*\)[^()]*)*\))+$")
            .unwrap()
            .is_match(a)
        {
            fmt.push("{}".to_string());
            vals.push(expr(a));
        } else if a.contains('"') || a.contains('\'') || a.contains('`') {
            return None;
        } else {
            fmt.push("{}".to_string());
            vals.push(expr(a));
        }
    }
    Some((fmt.join(" "), vals))
}

/// アロー関数 `const f = (a, b) => expr;` / `=> {` を普通の `function` に書き直す(文字列の中は触らない)。
fn desugar_arrows(src: &str) -> String {
    let block =
        crate::util::rxc(r"^(?:const|let|var)\s+(\w+)\s*=\s*\(?([\w\s,]*)\)?\s*=>\s*\{$").unwrap();
    let short =
        crate::util::rxc(r"^(?:const|let|var)\s+(\w+)\s*=\s*\(?([\w\s,]*)\)?\s*=>\s*([^{].*?);?$")
            .unwrap();
    let mut out = String::new();
    for raw in src.lines() {
        let l = raw.trim();
        if let Some(c) = block.captures(l) {
            out.push_str(&format!("function {}({}) {{\n", &c[1], c[2].trim()));
        } else if let Some(c) = short.captures(l) {
            out.push_str(&format!(
                "function {}({}) {{\nreturn {};\n}}\n",
                &c[1],
                c[2].trim(),
                &c[3]
            ));
        } else {
            out.push_str(raw);
            out.push('\n');
        }
    }
    out
}

/// `switch (e) { case a: ..; break; default: .. }` を `if / else if / else` に直す。
/// 各 case が `break` か `return` で終わるものだけ(落ち込み・途中の `break` があれば元のまま残す)。
fn expand_switch(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let head = crate::util::rxc(r"^\s*switch\s*\((.*)\)\s*\{\s*$").unwrap();
    let case = crate::util::rxc(r"^\s*case\s+(.+?)\s*:\s*$").unwrap();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(h) = head.captures(lines[i]) else {
            out.push_str(lines[i]);
            out.push('\n');
            i += 1;
            continue;
        };
        // switch ブロックの終わりを探す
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
        // (ラベル一覧, 本体) の並びに分ける
        let mut groups: Vec<(Vec<String>, Vec<String>)> = Vec::new();
        let (mut labels, mut body): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        let mut ok = true;
        let mut d = 0i32;
        for l in &lines[i + 1..end] {
            let t = l.trim();
            if d == 0 && (case.is_match(l) || t == "default:") {
                if !body.is_empty() {
                    groups.push((std::mem::take(&mut labels), std::mem::take(&mut body)));
                }
                labels.push(
                    case.captures(l)
                        .map(|c| c[1].to_string())
                        .unwrap_or_else(|| "default".to_string()),
                );
                continue;
            }
            d += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            body.push(t.to_string());
        }
        if !body.is_empty() || !labels.is_empty() {
            groups.push((labels, body));
        }
        for (k, (_, b)) in groups.iter().enumerate() {
            let last = b
                .last()
                .map(|s| s.trim_end_matches(';').trim().to_string())
                .unwrap_or_default();
            let ends = last == "break" || last.starts_with("return");
            let inner_break = b
                .iter()
                .take(b.len().saturating_sub(1))
                .any(|s| s.trim_end_matches(';').trim() == "break");
            if !ends && k + 1 != groups.len() || inner_break || b.is_empty() {
                ok = false;
            }
        }
        if !ok || groups.is_empty() {
            for l in &lines[i..=end] {
                out.push_str(l);
                out.push('\n');
            }
            i = end + 1;
            continue;
        }
        let subject = h[1].trim().to_string();
        let mut default_body: Option<Vec<String>> = None;
        let mut first = true;
        for (labels, b) in &groups {
            let mut b = b.clone();
            if b.last()
                .map(|s| s.trim_end_matches(';').trim() == "break")
                .unwrap_or(false)
            {
                b.pop();
            }
            if labels.iter().any(|x| x == "default") {
                default_body = Some(b);
                continue;
            }
            let cond: Vec<String> = labels
                .iter()
                .map(|v| format!("{subject} === {v}"))
                .collect();
            out.push_str(&format!(
                "{}if ({}) {{\n",
                if first { "" } else { "} else " },
                cond.join(" || ")
            ));
            first = false;
            for s in b {
                out.push_str(&format!("{s}\n"));
            }
        }
        if let Some(b) = default_body {
            out.push_str(if first { "{\n" } else { "} else {\n" });
            for s in b {
                out.push_str(&format!("{s}\n"));
            }
        }
        out.push_str("}\n");
        i = end + 1;
    }
    out
}

/// 1行にまとめた `if (c) { a; b; }` を複数行に開く(波括弧の対応は1行内だけを見る)。
pub(crate) fn expand_one_line_if(src: &str) -> String {
    expand_blocks(src, true)
}

/// `expand_one_line_if` から do-while の書き換えを除いたもの(C# など、`do` を別の経路で扱う言語用)。
pub(crate) fn expand_one_line_if_only(src: &str) -> String {
    expand_blocks(src, false)
}

fn expand_blocks(src: &str, dowhile: bool) -> String {
    let re = crate::util::rxc(
        r"^(\s*)(if\s*\(.*\)|\}?\s*else\s+if\s*\(.*\)|\}?\s*else)\s*\{\s*(.+?)\s*\}\s*$",
    )
    .unwrap();
    let mut out = String::new();
    let mut foreach_open = 0usize;
    let dow = crate::util::rxc(r"^\s*\}\s*while\s*\((.*)\)\s*;?\s*$").unwrap();
    for line in src.lines() {
        if dowhile {
            let fe_expr =
                crate::util::rxc(r"^(\s*)(\w+)\.forEach\(\s*(\w+)\s*=>\s*([^{].*)\)\s*;?\s*$")
                    .unwrap();
            let fe_block =
                crate::util::rxc(r"^(\s*)(\w+)\.forEach\(\s*(\w+)\s*=>\s*\{\s*$").unwrap();
            if let Some(c) = fe_expr.captures(line) {
                out.push_str(&format!(
                    "{}for (const {} of {}) {{\n{};\n}}\n",
                    &c[1],
                    &c[3],
                    &c[2],
                    c[4].trim().trim_end_matches(';')
                ));
                continue;
            }
            if let Some(c) = fe_block.captures(line) {
                out.push_str(&format!("{}for (const {} of {}) {{\n", &c[1], &c[3], &c[2]));
                foreach_open += 1;
                continue;
            }
            if foreach_open > 0 && line.trim() == "});" {
                foreach_open -= 1;
                out.push_str("}\n");
                continue;
            }
        }
        if dowhile && line.trim() == "do {" {
            out.push_str(
                "while (true) {
",
            );
            continue;
        }
        if let Some(c) = dow.captures(line).filter(|_| dowhile) {
            out.push_str(&format!(
                "if (!({})) {{
break;
}}
}}
",
                &c[1]
            ));
            continue;
        }
        if let Some(c) = re.captures(line) {
            let body = &c[3];
            if !body.contains('{') && !body.contains('}') {
                out.push_str(&format!("{}{} {{\n", &c[1], c[2].trim()));
                for st in split_args(body, ';') {
                    if !st.trim().is_empty() {
                        out.push_str(&format!("{};\n", st.trim()));
                    }
                }
                out.push_str("}\n");
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// `a.map(x => e)`・`a.filter(x => c)`・`a.reduce((s, x) => e, init)` を、配列変数 `a` に対するイテレーターの呼び出しにする。
/// 戻り値は (種類, 出力する行)。種類は配列なら "vec"、数値なら "num"。
fn array_call(name: &str, v: &str) -> Option<(&'static str, String)> {
    let v = v.trim();
    let map = crate::util::rxc(r"^(\w+)\.(map|filter)\(\s*(\w+)\s*=>\s*(.+)\)$").unwrap();
    if let Some(c) = map.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        let body = expr(&c[4]);
        let line = if &c[2] == "map" {
            format!(
                "let mut {name}: Vec<f64> = {}.iter().copied().map(|{}| {body}).collect();\n",
                &c[1], &c[3]
            )
        } else {
            format!(
                "let mut {name}: Vec<f64> = {}.iter().copied().filter(|&{}| {body}).collect();\n",
                &c[1], &c[3]
            )
        };
        return Some(("vec", line));
    }
    let split = crate::util::rxc(r#"^(\w+|"[^"]*")\.split\(\s*("[^"]*")\s*\)$"#).unwrap();
    if let Some(c) = split.captures(v) {
        if c[2] != *"\"\"" {
            return Some((
                "vec",
                format!(
                    "let mut {name}: Vec<&str> = {}.split({}).collect();\n",
                    &c[1], &c[2]
                ),
            ));
        }
    }
    let idx = crate::util::rxc(r"^(\w+)\.indexOf\((.+)\)$").unwrap();
    if let Some(c) = idx.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        return Some(("num", format!("let mut {name}: f64 = {}.iter().position(|&e| e == ({})).map(|i| i as f64).unwrap_or(-1.0);\n", &c[1], expr(&c[2]))));
    }
    let join = crate::util::rxc(r#"^(\w+)\.join\(\s*"([^"]*)"\s*\)$"#).unwrap();
    if let Some(c) = join.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        STRS.with(|x| x.borrow_mut().push(name.to_string()));
        return Some(("str", format!("let mut {name}: String = {}.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(\"{}\");\n", &c[1], &c[2])));
    }
    let slice = crate::util::rxc(r"^(\w+)\.slice\(\s*(\d+)\s*,\s*(\d+)\s*\)$").unwrap();
    if let Some(c) = slice.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        return Some((
            "vec",
            format!(
                "let mut {name}: Vec<f64> = {}[{}..{}].to_vec();\n",
                &c[1], &c[2], &c[3]
            ),
        ));
    }
    let popshift = crate::util::rxc(r"^(\w+)\.(pop|shift)\(\s*\)$").unwrap();
    if let Some(c) = popshift.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        let take = if &c[2] == "pop" {
            format!("{}.pop().unwrap_or(f64::NAN)", &c[1])
        } else {
            format!(
                "if {0}.is_empty() {{ f64::NAN }} else {{ {0}.remove(0) }}",
                &c[1]
            )
        };
        return Some(("num", format!("let mut {name}: f64 = {take};\n")));
    }
    let inc = crate::util::rxc(r"^(\w+)\.includes\((.+)\)$").unwrap();
    if let Some(c) = inc.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        return Some((
            "bool",
            format!(
                "let mut {name}: bool = {}.contains(&({}));\n",
                &c[1],
                expr(&c[2])
            ),
        ));
    }
    let sev = crate::util::rxc(r"^(\w+)\.(some|every)\(\s*(\w+)\s*=>\s*(.+)\)$").unwrap();
    if let Some(c) = sev.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        let m = if &c[2] == "some" { "any" } else { "all" };
        return Some((
            "bool",
            format!(
                "let mut {name}: bool = {}.iter().copied().{m}(|{}| {});\n",
                &c[1],
                &c[3],
                expr(&c[4])
            ),
        ));
    }
    let red = crate::util::rxc(
        r"^(\w+)\.reduce\(\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)\s*=>\s*(.+?)\s*,\s*([^,()]+)\)$",
    )
    .unwrap();
    if let Some(c) = red.captures(v) {
        if !VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])) {
            return None;
        }
        let (body, init) = (expr(&c[4]), expr(&c[5]));
        return Some((
            "num",
            format!(
                "let mut {name}: f64 = {}.iter().copied().fold({init}, |{}, {}| {body});\n",
                &c[1], &c[2], &c[3]
            ),
        ));
    }
    None
}

/// 数値だけのオブジェクトリテラル `{ x: 3, y: 4 }` を (名前, 値) の並びにする。それ以外は None。
fn object_fields(v: &str) -> Option<Vec<(String, String)>> {
    let v = v.trim();
    if !(v.starts_with('{') && v.ends_with('}')) {
        return None;
    }
    let inner = &v[1..v.len() - 1];
    if inner.contains('`') || inner.contains('{') || inner.contains('[') || inner.contains("=>") {
        return None;
    }
    let mut fields = Vec::new();
    for part in split_args(inner, ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (k, x) = part.split_once(':')?;
        let k = k.trim();
        if k.is_empty() || !k.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return None;
        }
        let x = x.trim();
        if !is_str_lit(x) && (x.contains('"') || x.contains('\'')) {
            return None;
        }
        fields.push((k.to_string(), x.to_string()));
    }
    if fields.is_empty() {
        None
    } else {
        Some(fields)
    }
}

thread_local! {
    /// JS のクラスの配列フィールド(`self.items`)。convert のたびに VECS へ入れ直す。
    static JS_VEC_FIELDS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// JS のクラスのメソッド名(`c.inc();` を呼び出し文にする)。
    static JS_METHODS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `class C { constructor(..) {..} m(..) {..} }` を Rust の struct + impl にし、クラス以外の行を返す。
/// 型は推論しない: フィールドと引数は f64、文字列リテラルで初期化したフィールドは String。
/// クラス本体の `count = 0;`(インスタンスフィールドの宣言)を、コンストラクターの先頭の `this.count = 0;` へ移す。
/// コンストラクターが無ければ作る。static は触らない。
fn hoist_class_fields(src: &str) -> String {
    let head = crate::util::rxc(r"^class\s+\w+(?:\s+extends\s+\w+)?\s*\{$").unwrap();
    let field = crate::util::rxc(r"^(\w+)\s*=\s*([^{}]+?);?$").unwrap();
    let ctor = crate::util::rxc(r"^constructor\s*\(.*\)\s*\{$").unwrap();
    let lines: Vec<&str> = src.lines().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !head.is_match(lines[i].trim()) {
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
        let mut inits: Vec<String> = Vec::new();
        let mut body: Vec<String> = Vec::new();
        let mut d = 1i32;
        for l in &lines[i + 1..end] {
            let tl = l.trim();
            if d == 1 && !tl.starts_with("static") {
                if let Some(f) = field.captures(tl) {
                    inits.push(format!("this.{} = {};", &f[1], f[2].trim()));
                    continue;
                }
            }
            d += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            body.push(l.to_string());
        }
        out.push(lines[i].to_string());
        if inits.is_empty() {
            out.extend(body);
        } else if let Some(ci) = body.iter().position(|l| ctor.is_match(l.trim())) {
            for (k, l) in body.into_iter().enumerate() {
                out.push(l);
                if k == ci {
                    out.extend(inits.iter().cloned());
                }
            }
        } else {
            out.push("constructor() {".to_string());
            out.extend(inits.iter().cloned());
            out.push("}".to_string());
            out.extend(body);
        }
        out.push(lines[end].to_string());
        i = end + 1;
    }
    out.join("\n") + "\n"
}

fn extract_js_classes(src: &str, name: &str, rep: &mut Vec<String>) -> (String, String) {
    // `#private` は同名の通常のフィールド(`priv_x`)として扱う(Rust 側では外から見えない構造体のフィールドと同じ扱い)
    let priv_src = crate::util::rxc(r"(?m)(^\s*|\bthis\.)#(\w+)")
        .unwrap()
        .replace_all(src, "${1}priv_${2}")
        .into_owned();
    let hoisted = hoist_class_fields(&priv_src);
    let src = hoisted.as_str();
    let head = crate::util::rxc(r"^class\s+(\w+)(?:\s+extends\s+(\w+))?\s*\{$").unwrap();
    let ctor_re = crate::util::rxc(r"^constructor\s*\((.*)\)\s*\{$").unwrap();
    let meth_re = crate::util::rxc(r"^(?:static\s+|get\s+)?(\w+)\s*\((.*)\)\s*\{$").unwrap();
    let getter_re = crate::util::rxc(r"^get\s+(\w+)\s*\(\s*\)\s*\{$").unwrap();
    let mut getters: Vec<String> = Vec::new();
    let setter_re = crate::util::rxc(r"^set\s+(\w+)\s*\((\w+)\)\s*\{$").unwrap();
    let mut setters: Vec<String> = Vec::new();
    let mut statics: Vec<(String, String)> = Vec::new();
    let mut static_fields: Vec<(String, String, String)> = Vec::new();
    let sfield_re = crate::util::rxc(r"^static\s+(\w+)\s*=\s*(-?[\d\.]+)\s*;?$").unwrap();
    let this_assign = crate::util::rxc(r"^this\.(\w+)\s*=\s*(.+?);?$").unwrap();
    if !src.lines().any(|l| head.is_match(l.trim())) {
        return (String::new(), src.to_string());
    }
    let lines: Vec<&str> = src.lines().collect();
    let mut rust = String::new();
    let mut rest = String::new();
    let mut i = 0;
    let mut parsed: Vec<(
        String,
        Vec<(String, &str)>,
        Option<(String, Vec<String>)>,
        Vec<(String, String, Vec<String>)>,
    )> = Vec::new();
    JS_METHODS.with(|m| m.borrow_mut().clear());
    let block = |from: usize| -> usize {
        let mut depth = 0i32;
        let mut j = from;
        while j < lines.len() {
            depth += lines[j].matches('{').count() as i32 - lines[j].matches('}').count() as i32;
            if depth == 0 {
                return j;
            }
            j += 1;
        }
        lines.len().saturating_sub(1)
    };
    while i < lines.len() {
        let Some(c) = head.captures(lines[i].trim()) else {
            rest.push_str(lines[i]);
            rest.push('\n');
            i += 1;
            continue;
        };
        let cname = c[1].to_string();
        let end = block(i);
        let call_re =
            crate::util::rxc(&format!(r"new\s+{}\((.*)\)", regex::escape(&cname))).unwrap();
        let str_params: Vec<bool> = call_re
            .captures(src)
            .map(|c| {
                split_args(&c[1], ',')
                    .iter()
                    .map(|a| a.starts_with('"') || a.starts_with('\''))
                    .collect()
            })
            .unwrap_or_default();
        let mut fields: Vec<(String, &str)> = Vec::new();
        let mut ctor: Option<(String, Vec<String>)> = None;
        let mut methods: Vec<(String, String, Vec<String>)> = Vec::new();
        let mut k = i + 1;
        while k < end {
            let l = lines[k].trim();
            if !l.contains('{') {
                if let Some(s) = sfield_re.captures(l) {
                    static_fields.push((cname.clone(), s[1].to_string(), s[2].to_string()));
                } else if !l.is_empty() {
                    rep.push(format!(
                        "{name}: TODO(js2rust) クラス {cname} の対応外のメンバー: {l}"
                    ));
                }
                k += 1;
                continue;
            }
            let mend = block(k);
            let body: Vec<String> = lines[k + 1..mend]
                .iter()
                .map(|x| x.trim().to_string())
                .collect();
            if let Some(m) = ctor_re.captures(l) {
                let pnames: Vec<String> = split_args(&m[1], ',');
                for b in &body {
                    if let Some(a) = this_assign.captures(b) {
                        if !fields.iter().any(|f| f.0 == a[1]) {
                            let from_str_param = pnames
                                .iter()
                                .position(|p| *p == a[2])
                                .is_some_and(|k| str_params.get(k).copied().unwrap_or(false));
                            let ty = if a[2].trim() == "[]"
                                || crate::util::rxc(r"^\[[\d\s,\.\-]+\]$")
                                    .unwrap()
                                    .is_match(a[2].trim())
                            {
                                "Vec<f64>"
                            } else if a[2].starts_with('"')
                                || a[2].starts_with('\'')
                                || from_str_param
                            {
                                "String"
                            } else if &a[2] == "true" || &a[2] == "false" {
                                "bool"
                            } else {
                                "f64"
                            };
                            fields.push((a[1].to_string(), ty));
                        }
                    }
                }
                ctor = Some((m[1].to_string(), body));
            } else if let Some(s) = setter_re.captures(l) {
                setters.push(s[1].to_string());
                methods.push((format!("set_{}", &s[1]), s[2].to_string(), body));
                JS_METHODS.with(|x| x.borrow_mut().push(format!("set_{}", &s[1])));
            } else if let Some(m) = meth_re.captures(l) {
                if l.starts_with("static ") {
                    statics.push((cname.clone(), m[1].to_string()));
                }
                if let Some(g) = getter_re.captures(l) {
                    getters.push(g[1].to_string());
                }
                methods.push((m[1].to_string(), m[2].to_string(), body));
                JS_METHODS.with(|x| x.borrow_mut().push(m[1].to_string()));
            } else if !l.is_empty() {
                rep.push(format!(
                    "{name}: TODO(js2rust) クラス {cname} の対応外のメンバー: {l}"
                ));
            }
            k = mend + 1;
        }
        if let Some(bn) = c.get(2).map(|x| x.as_str().to_string()) {
            if let Some((_, bf, bc, bm)) = parsed.iter().find(|x| x.0 == bn).cloned() {
                let mut nf = bf.clone();
                for f in &fields {
                    if !nf.iter().any(|x| x.0 == f.0) {
                        nf.push(f.clone());
                    }
                }
                fields = nf;
                // super(a, b); を基底のコンストラクター本体に展開する
                if let Some((own_params, own_body)) = ctor.clone() {
                    let mut nb: Vec<String> = Vec::new();
                    for line in &own_body {
                        if let Some(sc) = crate::util::rxc(r"^super\((.*)\);?$")
                            .unwrap()
                            .captures(line)
                        {
                            if let Some((bp, bb)) = &bc {
                                let args = split_args(&sc[1], ',');
                                for bl in bb {
                                    let mut l2 = bl.clone();
                                    for (k, p) in split_args(bp, ',').iter().enumerate() {
                                        if let Some(a) = args.get(k) {
                                            l2 = crate::util::rxc(&format!(
                                                r"\b{}\b",
                                                regex::escape(p)
                                            ))
                                            .unwrap()
                                            .replace_all(&l2, a.as_str())
                                            .into_owned();
                                        }
                                    }
                                    nb.push(l2);
                                }
                            }
                        } else {
                            nb.push(line.clone());
                        }
                    }
                    ctor = Some((own_params, nb));
                } else {
                    ctor = bc.clone();
                }
                let own_names: Vec<String> = methods.iter().map(|m| m.0.clone()).collect();
                let mut nm: Vec<(String, String, Vec<String>)> = Vec::new();
                for m in &bm {
                    if !own_names.contains(&m.0) {
                        nm.push(m.clone());
                    } else if methods
                        .iter()
                        .any(|om| om.2.iter().any(|l| l.contains(&format!("super.{}(", m.0))))
                    {
                        nm.push((format!("base_{}", m.0), m.1.clone(), m.2.clone()));
                    }
                }
                for m in &methods {
                    let body: Vec<String> =
                        m.2.iter()
                            .map(|l| {
                                crate::util::rxc(r"\bsuper\.(\w+)\(")
                                    .unwrap()
                                    .replace_all(l, "this.base_${1}(")
                                    .into_owned()
                            })
                            .collect();
                    nm.push((m.0.clone(), m.1.clone(), body));
                }
                for m in &nm {
                    JS_METHODS.with(|x| {
                        if !x.borrow().contains(&m.0) {
                            x.borrow_mut().push(m.0.clone());
                        }
                    });
                }
                methods = nm;
            }
        }
        if c.get(2).is_some() {
            if let Some((params, body)) = &ctor {
                let pnames: Vec<String> = split_args(params, ',');
                for b in body {
                    if let Some(a) = this_assign.captures(b) {
                        let from_str_param = pnames
                            .iter()
                            .position(|p| *p == a[2])
                            .is_some_and(|k| str_params.get(k).copied().unwrap_or(false));
                        if let Some(f) = fields.iter_mut().find(|f| f.0 == a[1]) {
                            if a[2].starts_with('"') || from_str_param {
                                f.1 = "String";
                            }
                        }
                    }
                }
            }
        }
        parsed.push((cname.clone(), fields.clone(), ctor.clone(), methods.clone()));
        rust.push_str(&format!("#[derive(Clone, Debug)]\nstruct {cname} {{\n"));
        for (f, t) in &fields {
            rust.push_str(&format!("    {f}: {t},\n"));
        }
        rust.push_str(&format!("}}\nimpl {cname} {{\n"));
        let extract = |generated: &str, fname: &str| -> String {
            let start = generated.find(&format!("fn {fname}(")).unwrap_or(0);
            let stop = generated.rfind("fn main()").unwrap_or(generated.len());
            generated[start..stop].trim_end().to_string()
        };
        let init: Vec<String> = fields
            .iter()
            .map(|(f, t)| {
                format!(
                    "{f}: {}",
                    match *t {
                        "String" => "String::new()",
                        "bool" => "false",
                        "Vec<f64>" => "Vec::new()",
                        _ => "0.0",
                    }
                )
            })
            .collect();
        JS_VEC_FIELDS.with(|v| {
            *v.borrow_mut() = fields
                .iter()
                .filter(|f| f.1 == "Vec<f64>")
                .map(|f| format!("self.{}", f.0))
                .collect()
        });
        if let Some((params, body)) = &ctor {
            let arr_init = crate::util::rxc(r"^this\.(\w+)\s*=\s*\[([\d\s,\.\-]*)\];?$").unwrap();
            let mut array_lines: Vec<String> = Vec::new();
            for b in body.iter() {
                if let Some(a) = arr_init.captures(b) {
                    if !a[2].trim().is_empty() {
                        let elems: Vec<String> =
                            split_args(&a[2], ',').iter().map(|e| expr(e)).collect();
                        array_lines.push(format!("self_.{} = vec![{}];", &a[1], elems.join(", ")));
                    }
                }
            }
            let body_no_init: Vec<String> = body
                .iter()
                .filter(|b| !arr_init.is_match(b))
                .cloned()
                .collect();
            let js = format!(
                "function new_({params}) {{\n{}\n}}\n",
                body_no_init.join("\n").replace("this.", "self_.")
            );
            let mut sub = Vec::new();
            let g = convert(&js, name, &mut sub)
                .into_iter()
                .next()
                .map(|x| x.1)
                .unwrap_or_default();
            rep.extend(sub);
            let f = extract(&g, "new_");
            let f = f.replacen("fn new_(", "fn new(", 1);
            let mut f = f;
            for (k, p) in split_args(params, ',').iter().enumerate() {
                if str_params.get(k).copied().unwrap_or(false) {
                    f = f.replacen(&format!("{p}: f64"), &format!("{p}: &str"), 1);
                }
            }
            for (fname, ft) in &fields {
                if *ft == "String" {
                    let r =
                        crate::util::rxc(&format!(r"(self_\.{} = )(.+);", regex::escape(fname)))
                            .unwrap();
                    f = r.replace_all(&f, "${1}(${2}).to_string();").into_owned();
                }
            }
            let f = f.replacen(
                ") {",
                &format!(
                    ") -> {cname} {{\nlet mut self_ = {cname} {{ {} }};",
                    init.join(", ")
                ),
                1,
            );
            let cut = f.rfind('}').unwrap_or(f.len());
            rust.push_str(&format!(
                "{}\n{}\nself_\n}}\n",
                &f[..cut],
                array_lines.join("\n")
            ));
        } else {
            rust.push_str(&format!(
                "fn new() -> {cname} {{\n{cname} {{ {} }}\n}}\n",
                init.join(", ")
            ));
        }
        // 直接フィールドを書き換えるメソッドと、それを呼ぶメソッド(推移的)は `&mut self`
        let direct_mut = crate::util::rxc(r"self\.\w+\s*(\+\+|--|[+\-*/%]?=)[^=]").unwrap();
        let mut mut_methods: Vec<String> = methods
            .iter()
            .filter(|(_, _, b)| direct_mut.is_match(&b.join("\n").replace("this.", "self.")))
            .map(|m| m.0.clone())
            .collect();
        loop {
            let before = mut_methods.len();
            for (mn, _, b) in &methods {
                let tx = b.join("\n").replace("this.", "self.");
                if !mut_methods.contains(mn)
                    && mut_methods
                        .iter()
                        .any(|m| tx.contains(&format!("self.{m}(")))
                {
                    mut_methods.push(mn.clone());
                }
            }
            if mut_methods.len() == before {
                break;
            }
        }
        for (mname, params, body) in &methods {
            let text = body.join("\n").replace("this.", "self.");
            let mutating = mut_methods.contains(mname);
            let js = format!("function {mname}({params}) {{\n{text}\n}}\n");
            let mut sub = Vec::new();
            let g = convert(&js, name, &mut sub)
                .into_iter()
                .next()
                .map(|x| x.1)
                .unwrap_or_default();
            rep.extend(sub);
            let mut f = extract(&g, mname);
            if f.contains("-> f64")
                && crate::util::rxc(r"return [^;]*(==|!=|<=|>=|[^-]>|<|&&|\|\|)[^;]*;")
                    .unwrap()
                    .is_match(&f)
            {
                f = f.replacen("-> f64", "-> bool", 1);
            }
            {
                let cat =
                    crate::util::rxc(r#"(?m)^return (.*"[^"]*".*\+.*|.*\+.*"[^"]*".*);$"#).unwrap();
                if f.contains("-> f64") && cat.is_match(&f) {
                    f = cat
                        .replace_all(&f, |c: &regex::Captures| {
                            let parts = split_args(&c[1], '+');
                            format!(
                                "return format!(\"{}\", {});",
                                "{}".repeat(parts.len()),
                                parts.join(", ")
                            )
                        })
                        .into_owned()
                        .replacen("-> f64", "-> String", 1);
                }
            }
            if let Some(rf) = crate::util::rxc(r"return self\.(\w+);")
                .unwrap()
                .captures(&f)
                .map(|c| c[1].to_string())
            {
                match fields.iter().find(|x| x.0 == rf).map(|x| x.1) {
                    Some("bool") => f = f.replacen("-> f64", "-> bool", 1),
                    Some("String") => {
                        f = f.replacen("-> f64", "-> String", 1).replace(
                            &format!("return self.{rf};"),
                            &format!("return self.{rf}.clone();"),
                        )
                    }
                    _ => {}
                }
            }
            let is_static = statics.iter().any(|s| s.0 == cname && s.1 == *mname);
            let selfp = if mutating { "&mut self" } else { "&self" };
            let sep = if params.trim().is_empty() { "" } else { ", " };
            if is_static {
                rust.push_str(&f);
            } else {
                rust.push_str(&f.replacen(
                    &format!("fn {mname}("),
                    &format!("fn {mname}({selfp}{sep}"),
                    1,
                ));
            }
            rust.push('\n');
        }
        rust.push_str("}\n");
        i = end + 1;
    }
    for (cn, fnm, init) in &static_fields {
        let init = if init.contains('.') {
            init.clone()
        } else {
            format!("{init}.0")
        };
        let g = format!("{cn}_{fnm}");
        let stmt = crate::util::rxc(&format!(
            r"(?m)^(\s*){}\.{}\s*([+\-*/]?=)\s*(.+?);\s*$",
            regex::escape(cn),
            regex::escape(fnm)
        ))
        .unwrap();
        let rd = crate::util::rxc(&format!(
            r"\b{}\.{}\b",
            regex::escape(cn),
            regex::escape(fnm)
        ))
        .unwrap();
        let fix = |text: &str| -> String {
            let a = stmt
                .replace_all(text, |c: &regex::Captures| {
                    format!("{}unsafe {{ {g} {} {}; }}", &c[1], &c[2], &c[3])
                })
                .into_owned();
            rd.replace_all(&a, format!("(unsafe {{ {g} }})").as_str())
                .into_owned()
        };
        rust = fix(&rust);
        rest = fix(&rest);
        rust = format!("#[allow(non_upper_case_globals)]\nstatic mut {g}: f64 = {init};\n{rust}");
    }
    for (cn, mn) in &statics {
        let r = crate::util::rxc(&format!(
            r"\b{}\.{}\(",
            regex::escape(cn),
            regex::escape(mn)
        ))
        .unwrap();
        rest = r
            .replace_all(&rest, format!("{cn}::{mn}(").as_str())
            .into_owned();
    }
    for s in &setters {
        let ri = crate::util::rxc(&format!(r"(?m)^(\s*)(?:// TODO\(js2rust\)[^\n]*? )?(?:(\w+)\.{n}(\+\+|--)|(\+\+|--)(\w+)\.{n});?\s*$", n = regex::escape(s))).unwrap();
        rest = ri
            .replace_all(&rest, |c: &regex::Captures| {
                let (obj, op) = if let Some(o) = c.get(2) {
                    (o.as_str(), &c[3])
                } else {
                    (&c[5], &c[4])
                };
                let sign = if op == "++" { "+" } else { "-" };
                format!("{}{obj}.set_{s}({obj}.{s}() {sign} 1.0);", &c[1])
            })
            .into_owned();
        let rc = crate::util::rxc(&format!(
            r"(?m)^(\s*)(\w+)\.{}\s*([+\-*/])=\s*(.+?);?\s*$",
            regex::escape(s)
        ))
        .unwrap();
        rest = rc
            .replace_all(
                &rest,
                format!("${{1}}${{2}}.set_{s}(${{2}}.{s}() ${{3}} (${{4}}));").as_str(),
            )
            .into_owned();
        let r = crate::util::rxc(&format!(
            r"(?m)^(\s*)(\w+)\.{}\s*=\s*(.+?);?\s*$",
            regex::escape(s)
        ))
        .unwrap();
        rest = r
            .replace_all(&rest, format!("${{1}}${{2}}.set_{s}(${{3}});").as_str())
            .into_owned();
    }
    for g in &getters {
        let r = crate::util::rxc(&format!(r"\b(\w+)\.{}\b(\s*\()?", regex::escape(g))).unwrap();
        let fix = |text: &str| -> String {
            r.replace_all(text, |c: &regex::Captures| {
                if c.get(2).is_some() {
                    c[0].to_string()
                } else {
                    format!("{}.{}()", &c[1], g)
                }
            })
            .into_owned()
        };
        rest = fix(&rest);
        rust = fix(&rust);
    }
    (rust, rest)
}
/// 関数 `fname` の最初の呼び出しで、`pi` 番目の引数が文字列リテラルか。
fn str_param(src: &str, fname: &str, pi: usize) -> bool {
    let call = crate::util::rxc(&format!(r"\b{}\((.*)\)", regex::escape(fname))).unwrap();
    for l in src.lines() {
        let l = l.trim();
        if l.starts_with("function") {
            continue;
        }
        if let Some(c) = call.captures(l) {
            return split_args(&c[1], ',')
                .get(pi)
                .is_some_and(|a| a.starts_with('"') || a.starts_with('\''));
        }
    }
    false
}
/// `async function` / `async` メソッドと `await` を同期の呼び出しに直す(Promise を使わない単純な逐次の async だけ)。
/// 注意: 本物の async では `await` のたびに他の処理へ制御が移るので、`await` の外の同期コードとの実行順が変わる場合がある。
fn strip_async(src: &str, name: &str, rep: &mut Vec<String>) -> String {
    let has_async = crate::util::rxc(r"\basync\s+(function\b|\w+\s*\()")
        .unwrap()
        .is_match(src);
    if !has_async {
        return src.to_string();
    }
    if crate::util::rxc(r"\b(new\s+Promise|Promise\.|\.then\()")
        .unwrap()
        .is_match(src)
    {
        rep.push(format!("{name}: TODO(js2rust) Promise を使う async は対応外(async/await を同期に直す変換は行わない)"));
        return src.to_string();
    }
    rep.push(format!("{name}: NOTE(js2rust) async/await を同期に直した(await の外の同期コードとの実行順が変わる場合がある)"));
    let s = crate::util::rxc(r"\basync\s+")
        .unwrap()
        .replace_all(src, "")
        .into_owned();
    crate::util::rxc(r"\bawait\s+")
        .unwrap()
        .replace_all(&s, "")
        .into_owned()
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let sync_src = strip_async(src.trim_start_matches('\u{feff}'), name, rep);
    // JS の関数名 `main` は Rust の `fn main` と衝突して自己再帰になるので `js_main` に改名する
    let sync_src = if crate::util::rxc(r"\bfunction\s+main\s*\(")
        .unwrap()
        .is_match(&sync_src)
    {
        crate::util::rxc(r"(^|[^\w\.])main\b")
            .unwrap()
            .replace_all(&sync_src, "${1}js_main")
            .into_owned()
    } else {
        sync_src
    };
    let desugared = desugar_arrows(&sync_src);
    let expanded = expand_one_line_if(&expand_switch(&desugared));
    let (class_rust, expanded) = extract_js_classes(&expanded, name, rep);
    let class_names: Vec<String> = crate::util::rxc(r"(?m)^struct (\w+) \{")
        .unwrap()
        .captures_iter(&class_rust)
        .map(|c| c[1].to_string())
        .collect();
    let mut expanded = expanded;
    for cn in &class_names {
        expanded = expanded.replace(&format!("new {cn}("), &format!("{cn}::new("));
    }
    let expanded = desugar_generators(&expanded);
    let src = expanded.as_str();
    let func = crate::util::rxc(r"^function\s+(\w+)\s*\((.*)\)\s*\{$").unwrap();
    let decl = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*(.+?);?$").unwrap();
    let for3 = crate::util::rxc(
        r"^for\s*\(\s*(?:let|var)\s+(\w+)\s*=\s*(.+?);\s*(.+?);\s*(\w+)(\+\+|--)\s*\)\s*\{$",
    )
    .unwrap();
    let assign = crate::util::rxc(r"^([\w\.]+)\s*([+\-*/%]?=)\s*(.+?);?$").unwrap();
    let incr = crate::util::rxc(r"^(\w+)(\+\+|--);?$").unwrap();
    let log = crate::util::rxc(r"^console\.log\((.*)\);?$").unwrap();
    let call = crate::util::rxc(r"^\w+\(.*\);?$").unwrap();
    let mut out = String::from("#![allow(unused_mut, unused_variables, unused_parens, dead_code, non_camel_case_types, while_true)]\n");
    out.push_str(&class_rust);
    // 関数が値を返すか(`return expr` を含むか)を先に調べる
    let mut returns: Vec<String> = Vec::new();
    let mut str_returns: Vec<String> = Vec::new();
    let mut vec_returns: Vec<String> = Vec::new();
    {
        let mut cur: Option<String> = None;
        let mut local_arrays: Vec<String> = Vec::new();
        let local_arr = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*\[\];?$").unwrap();
        for raw in src.lines() {
            let l = raw.trim();
            if let Some(c) = func.captures(l) {
                cur = Some(c[1].to_string());
                local_arrays.clear();
            }
            if let Some(c) = local_arr.captures(l) {
                local_arrays.push(c[1].to_string());
            }
            if let Some(f) = &cur {
                if let Some(r) = l.strip_prefix("return ") {
                    if local_arrays
                        .iter()
                        .any(|a| a == r.trim().trim_end_matches(';'))
                    {
                        vec_returns.push(f.clone());
                    }
                }
                if l.starts_with("return ") {
                    returns.push(f.clone());
                    if l.contains('"') || l.contains('`') {
                        str_returns.push(f.clone());
                    }
                }
            }
        }
    }
    let mut array_params: Vec<(String, String)> = Vec::new(); // (関数名, 引数名)
    {
        let lines: Vec<&str> = src.lines().map(|x| x.trim()).collect();
        let mut k = 0;
        while k < lines.len() {
            if let Some(c) = func.captures(lines[k]) {
                let fname = c[1].to_string();
                let params: Vec<String> = split_args(&c[2], ',');
                let mut depth = 0i32;
                let mut j = k;
                let mut body = String::new();
                while j < lines.len() {
                    depth +=
                        lines[j].matches('{').count() as i32 - lines[j].matches('}').count() as i32;
                    body.push_str(lines[j]);
                    body.push('\n');
                    if depth == 0 && j > k {
                        break;
                    }
                    j += 1;
                }
                for p in params {
                    let used =
                        crate::util::rxc(&format!(r"\b{}(\.length\b|\[)", regex::escape(&p)))
                            .unwrap();
                    if used.is_match(&body) {
                        array_params.push((fname.clone(), p));
                    }
                }
                k = j;
            }
            k += 1;
        }
    }
    VECS.with(|v| v.borrow_mut().clear());
    JS_VEC_FIELDS.with(|f| VECS.with(|v| v.borrow_mut().extend(f.borrow().iter().cloned())));
    STRS.with(|v| v.borrow_mut().clear());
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
            VECS.with(|v| v.borrow_mut().clear());
            JS_VEC_FIELDS
                .with(|f| VECS.with(|v| v.borrow_mut().extend(f.borrow().iter().cloned())));
            STRS.with(|v| v.borrow_mut().clear());
            let ps: Vec<String> = split_args(&c[2], ',')
                .iter()
                .enumerate()
                .map(|(pi, p)| {
                    if array_params.iter().any(|(f, a)| *f == c[1] && a == p) {
                        note_vec(p);
                        format!("{p}: &[f64]")
                    } else if str_param(src, &c[1], pi) {
                        format!("{p}: &str")
                    } else {
                        format!("{p}: f64")
                    }
                })
                .collect();
            let r = if vec_returns.contains(&c[1].to_string()) {
                " -> Vec<f64>"
            } else if str_returns.contains(&c[1].to_string()) {
                " -> String"
            } else if returns.contains(&c[1].to_string()) {
                " -> f64"
            } else {
                ""
            };
            let fname = if &c[1] == "main" { "main_js" } else { &c[1] };
            out.push_str(&format!("fn {fname}({}){r} {{\n", ps.join(", ")));
            stack.push(String::new());
            continue;
        }
        if let Some(c) = for3.captures(l) {
            let op = if &c[5] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{{ let mut {}: f64 = {}; let mut __first = true; while {{ if !__first {{ {} {op} 1.0; }} __first = false; {} }} {{\n", &c[1], expr(&c[2]), &c[4], expr(&c[3])));
            stack.push("} ".to_string());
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
            if let (true, Some(cond)) = (
                r.starts_with(' ') || r.starts_with('('),
                r.trim().strip_suffix('{'),
            ) {
                out.push_str(&format!("if {} {{\n", expr(strip_paren(cond.trim()))));
                stack.push(String::new());
                continue;
            }
        }
        if let Some(c) = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*(\w+::new\(.*\));?$")
            .unwrap()
            .captures(l)
        {
            out.push_str(&format!("let mut {} = {};\n", &c[1], expr(&c[2])));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(\w+)\.(\w+)\((.*)\);?$")
            .unwrap()
            .captures(l)
            .filter(|c| JS_METHODS.with(|m| m.borrow().iter().any(|x| x == &c[2])))
        {
            let args: Vec<String> = split_args(&c[3], ',').iter().map(|a| expr(a)).collect();
            out.push_str(&format!("{}.{}({});\n", &c[1], &c[2], args.join(", ")));
            continue;
        }
        if let Some(c) = log.captures(l) {
            let args = split_args(&c[1], ',');
            if args.is_empty() {
                out.push_str("println!();\n");
            } else {
                match log_format(&args) {
                    Some((f, v)) => {
                        let tail = if v.is_empty() {
                            String::new()
                        } else {
                            format!(", {}", v.join(", "))
                        };
                        out.push_str(&format!("println!(\"{f}\"{tail});\n"));
                    }
                    None => todo(rep, &mut out, "対応外の console.log"),
                }
            }
            continue;
        }
        if let Some(c) = crate::util::rxc(
            r"^(?:let|const|var)\s+(\w+)\s*=\s*\[\s*\.\.\.\s*(\w+)\((.*)\)\s*\];?$",
        )
        .unwrap()
        .captures(l)
        .filter(|c| vec_returns.contains(&c[2].to_string()))
        {
            note_vec(&c[1]);
            out.push_str(&format!(
                "let mut {}: Vec<f64> = {};\n",
                &c[1],
                expr(&format!("{}({})", &c[2], &c[3]))
            ));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*\[(.*\.\.\..*)\];?$")
            .unwrap()
            .captures(l)
        {
            let items = split_args(&c[2], ',');
            let spread_ok = items.iter().all(|x| {
                let x = x.trim();
                match x.strip_prefix("...") {
                    Some(n) => VECS.with(|v| v.borrow().iter().any(|y| y == n.trim())),
                    None => {
                        !x.contains('"')
                            && !x.contains('[')
                            && !x.contains('{')
                            && !x.contains('`')
                            && !x.is_empty()
                    }
                }
            });
            if spread_ok {
                note_vec(&c[1]);
                out.push_str(&format!("let mut {}: Vec<f64> = Vec::new();\n", &c[1]));
                for x in &items {
                    let x = x.trim();
                    match x.strip_prefix("...") {
                        Some(n) => out.push_str(&format!(
                            "{}.extend({}.iter().copied());\n",
                            &c[1],
                            n.trim()
                        )),
                        None => out.push_str(&format!("{}.push({});\n", &c[1], expr(x))),
                    }
                }
                continue;
            }
        }
        let arrdecl = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*\[(.*)\];?$").unwrap();
        if let Some(c) = arrdecl.captures(l) {
            let items = split_args(&c[2], ',');
            if items.iter().any(|x| {
                x.contains('"')
                    || x.contains('\'')
                    || x.contains('`')
                    || x.contains('[')
                    || x.contains('{')
            }) {
                todo(rep, &mut out, "対応外の配列");
            } else {
                note_vec(&c[1]);
                let v: Vec<String> = items.iter().map(|x| expr(x)).collect();
                out.push_str(&format!(
                    "let mut {}: Vec<f64> = vec![{}];\n",
                    &c[1],
                    v.join(", ")
                ));
            }
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(?:let|const|var)\s+(\w+)\s*=\s*(\w+)\((.*)\);?$")
            .unwrap()
            .captures(l)
            .filter(|c| vec_returns.contains(&c[2].to_string()))
        {
            note_vec(&c[1]);
            out.push_str(&format!(
                "let mut {}: Vec<f64> = {};\n",
                &c[1],
                expr(&format!("{}({})", &c[2], &c[3]))
            ));
            continue;
        }
        if let Some(c) = crate::util::rxc(
            r"^for\s*\(\s*(?:let|const|var)\s+(\w+)\s+of\s+(\w+)\((.*)\)\s*\)\s*\{$",
        )
        .unwrap()
        .captures(l)
        .filter(|c| vec_returns.contains(&c[2].to_string()))
        {
            out.push_str(&format!(
                "for {} in {} {{\n",
                &c[1],
                expr(&format!("{}({})", &c[2], &c[3]))
            ));
            stack.push(String::new());
            continue;
        }
        let forof =
            crate::util::rxc(r"^for\s*\(\s*(?:let|const|var)\s+(\w+)\s+of\s+(\w+)\s*\)\s*\{$")
                .unwrap();
        if let Some(c) = forof.captures(l) {
            if VECS.with(|v| v.borrow().iter().any(|x| *x == c[2])) {
                out.push_str(&format!("for {} in {}.iter().copied() {{\n", &c[1], &c[2]));
                stack.push(String::new());
                continue;
            }
        }
        let idx = crate::util::rxc(r"^(\w+)\[(.+?)\]\s*(\+\+|--|[+\-*/%]?=)\s*(.*?);?$").unwrap();
        if let Some(c) = idx.captures(l) {
            if VECS.with(|v| v.borrow().iter().any(|x| *x == c[1])) {
                let (n, k, op, rhs) = (&c[1], expr(&c[2]), &c[3], c[4].trim());
                match op {
                    "++" | "--" => {
                        let o = if op == "++" { "+=" } else { "-=" };
                        out.push_str(&format!("{n}[({k}) as usize] {o} 1.0;\n"));
                    }
                    _ => out.push_str(&format!("{n}[({k}) as usize] {op} {};\n", expr(rhs))),
                }
                continue;
            }
        }
        if let Some(c) = decl.captures(l) {
            let v = c[2].trim();
            if is_str_lit(v) {
                STRS.with(|x| x.borrow_mut().push(c[1].to_string()));
                out.push_str(&format!(
                    "let mut {}: String = \"{}\".to_string();\n",
                    &c[1],
                    &v[1..v.len() - 1]
                ));
            } else if let Some((kind, code)) = array_call(&c[1], v) {
                if kind == "vec" {
                    note_vec(&c[1]);
                }
                out.push_str(&code);
            } else if let Some(fields) = object_fields(v) {
                let name = format!("Obj_{}", &c[1]);
                let defs: Vec<String> = fields
                    .iter()
                    .map(|(k, x)| {
                        format!(
                            "{k}: {}",
                            if is_str_lit(x) { "&'static str" } else { "f64" }
                        )
                    })
                    .collect();
                let vals: Vec<String> = fields
                    .iter()
                    .map(|(k, x)| {
                        format!(
                            "{k}: {}",
                            if is_str_lit(x) {
                                format!("\"{}\"", &x[1..x.len() - 1])
                            } else {
                                expr(x)
                            }
                        )
                    })
                    .collect();
                out.push_str(&format!(
                    "#[derive(Clone, Copy)] struct {name} {{ {} }}
",
                    defs.join(", ")
                ));
                out.push_str(&format!(
                    "let mut {} = {name} {{ {} }};
",
                    &c[1],
                    vals.join(", ")
                ));
            } else if v == "true" || v == "false" {
                out.push_str(&format!("let mut {}: bool = {v};\n", &c[1]));
            } else if v.starts_with('[')
                || v.starts_with('{')
                || v.contains("=>")
                || v.contains("function")
                || v.contains("new ")
                || v.contains('"')
                || v.contains('\'')
                || v.contains('`')
            {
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
            } else if r.contains('"') && !r.contains('`') && !r.contains('\'') {
                let parts = split_args(r, '+');
                if parts.len() == 1 {
                    out.push_str(&format!("return {}.to_string();\n", expr(r)));
                } else {
                    let vals: Vec<String> = parts.iter().map(|p| expr(p)).collect();
                    out.push_str(&format!(
                        "return format!(\"{}\", {});\n",
                        "{}".repeat(parts.len()),
                        vals.join(", ")
                    ));
                }
            } else if r.starts_with('`') && r.ends_with('`') && r.len() >= 2 {
                match log_format(&[r.to_string()]) {
                    Some((f, vals)) => {
                        let tail = if vals.is_empty() {
                            String::new()
                        } else {
                            format!(", {}", vals.join(", "))
                        };
                        out.push_str(&format!("return format!(\"{f}\"{tail});\n"));
                    }
                    None => todo(rep, &mut out, "文字列を返す return"),
                }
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
            let (lhs, op, rhs) = (
                c[1].to_string(),
                c[2].to_string(),
                c[3].trim_end_matches(';').trim().to_string(),
            );
            let part = |x: &str| -> Option<String> {
                let x = x.trim();
                if is_str_lit(x) {
                    Some(format!("\"{}\"", &x[1..x.len() - 1]))
                } else if is_str_var(x) {
                    Some(format!("&{x}"))
                } else {
                    None
                }
            };
            if lhs.contains('.') && op == "=" && is_str_lit(&rhs) {
                out.push_str(&format!(
                    "{lhs} = \"{}\";
",
                    &rhs[1..rhs.len() - 1]
                ));
            } else if is_str_var(&lhs) && op == "=" && is_str_lit(&rhs) {
                out.push_str(&format!(
                    "{lhs} = \"{}\".to_string();\n",
                    &rhs[1..rhs.len() - 1]
                ));
            } else if is_str_var(&lhs) && op == "+=" && part(&rhs).is_some() {
                out.push_str(&format!("{lhs}.push_str({});\n", part(&rhs).unwrap()));
            } else if is_str_var(&lhs)
                && op == "="
                && rhs.starts_with(&format!("{lhs} + "))
                && part(&rhs[lhs.len() + 3..]).is_some()
            {
                out.push_str(&format!(
                    "{lhs}.push_str({});\n",
                    part(&rhs[lhs.len() + 3..]).unwrap()
                ));
            } else if c[3].contains('"') || c[3].contains('\'') || c[3].contains('`') {
                todo(rep, &mut out, "文字列の代入");
            } else {
                out.push_str(&format!("{} {} {};\n", &c[1], &c[2], expr(&c[3])));
            }
            continue;
        }
        let vecstmt =
            crate::util::rxc(r"^([\w\.]+)\.(push|unshift|pop|shift|reverse|splice)\((.*)\)\s*;?$")
                .unwrap();
        if let Some(c) = vecstmt
            .captures(l)
            .filter(|c| VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])))
        {
            let (n, args) = (&c[1], split_args(&c[3], ','));
            match (&c[2], args.iter().all(|a| !a.trim().is_empty())) {
                ("push", true) if !args.is_empty() => {
                    for a in &args {
                        out.push_str(&format!("{n}.push({});\n", expr(a)));
                    }
                    continue;
                }
                ("unshift", true) if args.len() == 1 => {
                    out.push_str(&format!("{n}.insert(0, {});\n", expr(&args[0])));
                    continue;
                }
                ("splice", true) if args.len() == 2 => {
                    out.push_str(&format!(
                        "{{ let s = (({}) as usize).min({n}.len()); let e = (s + (({}) as usize)).min({n}.len()); {n}.drain(s..e); }}\n",
                        expr(&args[0]),
                        expr(&args[1])
                    ));
                    continue;
                }
                ("splice", true) if args.len() >= 3 => {
                    let items: Vec<String> = args[2..].iter().map(|a| expr(a)).collect();
                    out.push_str(&format!(
                        "{{ let s = (({}) as usize).min({n}.len()); let e = (s + (({}) as usize)).min({n}.len()); {n}.splice(s..e, [{}]); }}\n",
                        expr(&args[0]),
                        expr(&args[1]),
                        items.join(", ")
                    ));
                    continue;
                }
                ("pop", _) if c[3].trim().is_empty() => {
                    out.push_str(&format!("{n}.pop();\n"));
                    continue;
                }
                ("shift", _) if c[3].trim().is_empty() => {
                    out.push_str(&format!("if !{n}.is_empty() {{ {n}.remove(0); }}\n"));
                    continue;
                }
                ("reverse", _) if c[3].trim().is_empty() => {
                    out.push_str(&format!("{n}.reverse();\n"));
                    continue;
                }
                _ => {}
            }
        }
        let sort = crate::util::rxc(
            r"^(\w+)\.sort\(\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)\s*=>\s*(\w+)\s*-\s*(\w+)\s*\)\s*;?$",
        )
        .unwrap();
        if let Some(c) = sort
            .captures(l)
            .filter(|c| VECS.with(|x| x.borrow().iter().any(|n| n == &c[1])))
        {
            let (p, q) = (&c[2], &c[3]);
            if &c[4] == p && &c[5] == q {
                out.push_str(&format!(
                    "{}.sort_by(|{p}, {q}| {p}.partial_cmp({q}).unwrap());\n",
                    &c[1]
                ));
                continue;
            }
            if &c[4] == q && &c[5] == p {
                out.push_str(&format!(
                    "{}.sort_by(|{p}, {q}| {q}.partial_cmp({p}).unwrap());\n",
                    &c[1]
                ));
                continue;
            }
        }
        if call.is_match(l) {
            out.push_str(&format!("{};\n", expr(l.trim_end_matches(';'))));
            continue;
        }
        todo(rep, &mut out, "対応外の文");
    }
    // main 関数を持たないスクリプトは、トップレベルの文を `fn main()` に包む(最小の形: 関数定義以外の文を集める)
    let rname = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .trim_end_matches(".js")
        .to_string()
        + ".rs";
    vec![(rname, wrap_main(&out))]
}

fn strip_paren(c: &str) -> &str {
    c.strip_prefix('(')
        .and_then(|x| x.strip_suffix(')'))
        .unwrap_or(c)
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
            in_fn = l.starts_with("fn ")
                || l.starts_with("#[derive")
                || l.starts_with("#[allow")
                || l.starts_with("static mut ")
                || l.starts_with("struct ")
                || l.starts_with("impl ");
        }
        let target = if in_fn { &mut funcs } else { &mut top };
        target.push_str(l);
        target.push('\n');
        depth += l.matches('{').count() as i32 - l.matches('}').count() as i32;
    }
    format!(
        "{header}{funcs}fn main() {{
{top}}}
"
    )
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
        assert!(s.contains("i < 3.0 } {"), "{s}");
        assert!(s.contains("println!(\"x={} y={}\", x, x * 2.0);"));
        assert!(s.contains("fn main() {"));
    }

    #[test]
    fn unsupported_is_reported() {
        let mut rep = Vec::new();
        convert("const o = { x: [1] };\n", "b.js", &mut rep);
        assert_eq!(rep.len(), 1);
    }
}

#[cfg(test)]
mod array_tests {
    use super::*;
    #[test]
    fn arrays_push_index_and_params() {
        let src = "function sum(xs) {\n  let t = 0;\n  for (let i = 0; i < xs.length; i++) {\n    t += xs[i];\n  }\n  return t;\n}\nlet a = [1, 2];\na.push(3);\na[0] += 5;\nlet s = sum(a);\n";
        let mut rep = Vec::new();
        let o = convert(src, "c.js", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn sum(xs: &[f64]) -> f64 {"));
        assert!(s.contains("i < (xs.len() as f64) } {"), "{s}");
        assert!(s.contains("t += xs[(i) as usize];"));
        assert!(s.contains("let mut a: Vec<f64> = vec![1.0, 2.0];"));
        assert!(s.contains("a.push(3.0);"));
        assert!(s.contains("a[(0.0) as usize] += 5.0;"));
        assert!(s.contains("sum(&a)"));
    }
}

#[cfg(test)]
mod arrow_tests {
    use super::*;
    #[test]
    fn arrows_become_functions() {
        let src = "const sq = x => x * x;\nconst add = (a, b) => {\n  return a + b;\n};\nconsole.log(add(1, sq(2)));\n";
        let mut rep = Vec::new();
        let o = convert(src, "d.js", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn sq(x: f64) -> f64 {"));
        assert!(s.contains("fn add(a: f64, b: f64) -> f64 {"));
    }

    #[test]
    fn nested_math_calls() {
        assert_eq!(
            rewrite_math("Math.sqrt(f(a) + g(b))"),
            "((f(a) + g(b)) as f64).sqrt()"
        );
        assert_eq!(
            rewrite_math("Math.max(Math.abs(x), 2)"),
            "((((x) as f64).abs()) as f64).max(2)"
        );
    }
}

#[cfg(test)]
mod str_tests {
    use super::*;
    #[test]
    fn string_concat_and_length() {
        let mut rep = Vec::new();
        let out = convert(
            "let s = \"ab\";\ns = s + \"cd\";\ns += \"!\";\nconsole.log(s, s.length);\n",
            "d",
            &mut rep,
        );
        let code = &out[0].1;
        assert!(code.contains("let mut s: String = \"ab\".to_string();"));
        assert!(code.contains("s.push_str(\"cd\");") && code.contains("s.push_str(\"!\");"));
        assert!(code.contains("(s.len() as f64)"));
        assert!(rep.is_empty());
    }
}

#[cfg(test)]
mod ternary_tests {
    use super::*;
    #[test]
    fn ternary_and_one_line_if() {
        let mut rep = Vec::new();
        let out = convert("function f(x) {\n  if (x < 0) { return -1; }\n  return x > 0 ? 1 : 0;\n}\nconsole.log(f(2));\n", "e", &mut rep);
        let code = &out[0].1;
        assert!(
            code.contains("if x < 0.0 {") && code.contains("(if x > 0.0 { 1.0 } else { 0.0 })")
        );
        assert!(rep.is_empty());
    }
}

#[cfg(test)]
mod object_tests {
    use super::*;
    #[test]
    fn numeric_object_becomes_struct() {
        let mut rep = Vec::new();
        let out = convert(
            "let p = { x: 3, y: 4 };
p.x = p.x + 1;
p.y += 2;
console.log(p.x, p.y);
",
            "g",
            &mut rep,
        );
        let code = &out[0].1;
        assert!(
            code.contains("struct Obj_p { x: f64, y: f64 }")
                && code.contains("p.x = p.x + 1.0;")
                && code.contains("p.y += 2.0;")
        );
        assert!(rep.is_empty());
    }
}

#[cfg(test)]
mod object_str_tests {
    use super::*;
    #[test]
    fn object_with_string_field() {
        let mut rep = Vec::new();
        let out = convert(
            "let u = { name: \"ann\", age: 30 };
u.age += 1;
console.log(u.name, u.age);
",
            "h",
            &mut rep,
        );
        let code = &out[0].1;
        assert!(code.contains("name: &'static str, age: f64") && code.contains("name: \"ann\""));
    }
}

#[cfg(test)]
mod dowhile_tests {
    use super::*;
    #[test]
    fn do_while_runs_body_first() {
        let mut rep = Vec::new();
        let out = convert(
            "let i = 0;
do {
  i++;
} while (i < 3);
console.log(i);
",
            "i",
            &mut rep,
        );
        let code = &out[0].1;
        assert!(code.contains("while true {") && code.contains("break;"));
        assert!(rep.is_empty());
    }
}

#[cfg(test)]
mod switch_tests {
    use super::*;
    #[test]
    fn switch_becomes_if_chain() {
        let mut rep = Vec::new();
        let out = convert(
            "function f(d) {
  switch (d) {
    case 1:
      return 10;
    case 2:
    case 3:
      return 20;
    default:
      return 0;
  }
}
console.log(f(1));
",
            "s",
            &mut rep,
        );
        let code = &out[0].1;
        assert!(
            code.contains("if d == 1.0 {")
                && code.contains("d == 2.0 || d == 3.0")
                && code.contains("} else {")
        );
        assert!(rep.is_empty());
    }
}

#[cfg(test)]
mod array_call_tests {
    use super::*;
    #[test]
    fn map_filter_reduce() {
        let mut rep = Vec::new();
        let out = convert("const a = [1, 2, 3, 4];\nconst sq = a.map(x => x * x);\nconst ev = a.filter(x => x % 2 === 0);\nconst t = a.reduce((s, x) => s + x, 0);\nconsole.log(sq.length, ev.length, t, sq[3]);\n", "m", &mut rep);
        let code = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            code.contains(".map(|x| x * x).collect()")
                && code.contains(".filter(|&x| x % 2.0 == 0.0)")
                && code.contains(".fold(0.0, |s, x| s + x)"),
            "{code}"
        );
    }
}

#[cfg(test)]
mod foreach_tests {
    use super::*;
    #[test]
    fn foreach_some_every() {
        let mut rep = Vec::new();
        let out = convert("const a = [1, 2, 3];\na.forEach(x => console.log(x));\na.forEach(x => {\n  console.log(x * 2);\n});\nconst s = a.some(x => x > 2);\nconst e = a.every(x => x > 2);\nconsole.log(s, e);\n", "f", &mut rep);
        let code = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            code.contains(".any(|x| x > 2.0)")
                && code.contains(".all(|x| x > 2.0)")
                && code.matches("for x in a.iter().copied()").count() == 2,
            "{code}"
        );
    }
}

#[cfg(test)]
mod sort_tests {
    use super::*;
    #[test]
    fn sort_and_includes() {
        let mut rep = Vec::new();
        let out = convert("const a = [3, 1, 2];\na.sort((p, q) => p - q);\nconst h = a.includes(2);\na.sort((p, q) => q - p);\nconsole.log(a[0], h);\n", "s", &mut rep);
        let code = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            code.contains("a.sort_by(|p, q| p.partial_cmp(q).unwrap());")
                && code.contains("a.sort_by(|p, q| q.partial_cmp(p).unwrap());")
                && code.contains("a.contains(&(2.0))"),
            "{code}"
        );
    }
}

#[cfg(test)]
mod indexof_tests {
    use super::*;
    #[test]
    fn index_of_join_slice() {
        let mut rep = Vec::new();
        let out = convert("const a = [5, 6, 7, 8];\nconst i = a.indexOf(7);\nconst s = a.join(\"-\");\nconst b = a.slice(1, 3);\nconsole.log(i, s, b.length, s.length);\n", "i", &mut rep);
        let code = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            code.contains(".position(|&e| e == (7.0))")
                && code.contains(".join(\"-\")")
                && code.contains("a[1..3].to_vec()"),
            "{code}"
        );
    }
}

#[cfg(test)]
mod push_pop_tests {
    use super::*;
    #[test]
    fn push_pop_shift_reverse() {
        let mut rep = Vec::new();
        let out = convert("const a = [1, 2];\na.push(3, 4);\na.pop();\na.unshift(0);\nconst f = a.shift();\na.reverse();\nconsole.log(a.length, f, a[0]);\n", "q", &mut rep);
        let code = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            code.contains("a.push(3.0);\na.push(4.0);")
                && code.contains("a.insert(0, 0.0);")
                && code.contains("a.reverse();")
                && code.contains("a.remove(0)"),
            "{code}"
        );
    }
}

#[cfg(test)]
mod class_tests {
    use super::*;
    #[test]
    fn class_becomes_struct_and_impl() {
        let src = "class Counter {\n  constructor(start) {\n    this.n = start;\n  }\n  inc() {\n    this.n += 1;\n  }\n  get() {\n    return this.n;\n  }\n}\nconst c = new Counter(5);\nc.inc();\nconsole.log(c.get());\n";
        let mut rep = Vec::new();
        let out = convert(src, "c.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("struct Counter {\n    n: f64,")
                && s.contains("fn inc(&mut self)")
                && s.contains("fn get(&self) -> f64")
                && s.contains("let mut c = Counter::new(5.0);")
                && s.contains("c.inc();"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod extends_tests {
    use super::*;
    #[test]
    fn extends_copies_base_members() {
        let src = "class A {\n  constructor(n) {\n    this.n = n;\n  }\n  get() {\n    return this.n;\n  }\n  who() {\n    return 1;\n  }\n}\nclass B extends A {\n  constructor(n) {\n    super(n);\n  }\n  who() {\n    return 2;\n  }\n}\nconst b = new B(4);\nconsole.log(b.get(), b.who());\n";
        let mut rep = Vec::new();
        let out = convert(src, "e.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        let b = &s[s.find("struct B").unwrap()..];
        assert!(
            b.contains("n: f64")
                && b.contains("fn get(&self)")
                && b.contains("return 2.0;")
                && !b.contains("return 1.0;"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod class_array_tests {
    use super::*;
    #[test]
    fn class_array_field_push_and_length() {
        let src = "class Stack {\n  constructor() {\n    this.items = [];\n  }\n  push(x) {\n    this.items.push(x);\n  }\n  size() {\n    return this.items.length;\n  }\n}\nconst s = new Stack();\ns.push(4);\nconsole.log(s.size());\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("items: Vec<f64>")
                && s.contains("self.items.push(x);")
                && s.contains("(self.items.len() as f64)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod setter_tests {
    use super::*;
    #[test]
    fn setter_becomes_set_method() {
        let src = "class Acc {\n  constructor() {\n    this.total = 0;\n  }\n  set value(v) {\n    this.total = v * 2;\n  }\n  get value() {\n    return this.total;\n  }\n}\nconst a = new Acc();\na.value = 5;\nconsole.log(a.value);\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn set_value(&mut self, v: f64)") && s.contains("a.set_value(5.0);"),
            "{s}"
        );
        let src3 = format!("{src}a.value++;\n--a.value;\n");
        let out3 = convert(&src3, "s.js", &mut Vec::new());
        assert!(
            out3[0].1.contains("a.set_value(a.value() + 1.0);")
                && out3[0].1.contains("a.set_value(a.value() - 1.0);"),
            "{}",
            out3[0].1
        );
        let src2 = format!("{src}a.value += 3;\n");
        let out2 = convert(&src2, "s.js", &mut Vec::new());
        assert!(
            out2[0].1.contains("a.set_value(a.value() + (3.0));"),
            "{}",
            out2[0].1
        );
    }
}

#[cfg(test)]
mod static_field_tests {
    use super::*;
    #[test]
    fn static_numeric_fields() {
        let src = "class Counter {\n  static total = 0;\n  constructor(n) {\n    this.n = n;\n    Counter.total += n;\n  }\n  static getTotal() {\n    return Counter.total;\n  }\n}\nconst a = new Counter(3);\nconsole.log(Counter.getTotal(), Counter.total);\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("static mut Counter_total: f64 = 0.0;")
                && s.contains("unsafe { Counter_total += n; }"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod instance_field_tests {
    use super::*;
    #[test]
    fn class_field_declarations_move_into_constructor() {
        let src = "class C {\n  count = 0;\n  tag = \"a\";\n  inc() {\n    this.count += 1;\n  }\n}\nconst c = new C();\nc.inc();\nconsole.log(c.count);\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("count: f64,") && s.contains("self_.count = 0.0;"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod private_field_tests {
    use super::*;
    #[test]
    fn hash_private_fields_become_plain_fields() {
        let src = "class C {\n  #n = 1;\n  inc() {\n    this.#n += 2;\n  }\n  get() {\n    return this.#n;\n  }\n}\nconst c = new C();\nc.inc();\nconsole.log(c.get());\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains("priv_n: f64,") && !s.contains("#n"), "{s}");
    }
}

#[cfg(test)]
mod transitive_mut_tests {
    use super::*;
    #[test]
    fn method_calling_mutating_method_is_mut() {
        let src = "class C {\n  #n = 1;\n  #bump(k) {\n    this.#n += k;\n  }\n  run() {\n    this.#bump(4);\n  }\n  get() {\n    return this.#n;\n  }\n}\nconst c = new C();\nc.run();\nconsole.log(c.get());\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(
            s.contains("fn run(&mut self)") && s.contains("fn get(&self)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod async_tests {
    use super::*;
    #[test]
    fn sequential_async_becomes_sync() {
        let src = "async function double(x) {\n  return x * 2;\n}\nasync function main() {\n  const a = await double(2);\n  console.log(a);\n}\nmain();\n";
        let mut rep = Vec::new();
        let out = convert(src, "s.js", &mut rep);
        let s = &out[0].1;
        assert!(
            !s.contains("async") && !s.contains("await") && s.contains("fn double("),
            "{s}"
        );
        assert!(
            rep.iter().any(|r| r.contains("NOTE(js2rust) async")),
            "{rep:?}"
        );
        let mut rep2 = Vec::new();
        let _ = convert(
            "async function f() { return new Promise(r => r(1)); }\n",
            "s.js",
            &mut rep2,
        );
        assert!(rep2.iter().any(|r| r.contains("Promise")), "{rep2:?}");
    }

    #[test]
    fn continue_in_for_still_advances() {
        let src = "let t = 0;\nfor (let i = 0; i < 6; i++) {\n  if (i % 2 === 0) {\n    continue;\n  }\n  t += i;\n}\nconsole.log(t);\n";
        let mut rep = Vec::new();
        let o = convert(src, "c.js", &mut rep);
        let s = &o[0].1;
        assert!(s.contains("if !__first { i += 1.0; }"), "{s}");
    }

    #[test]
    fn generators_collect_yields() {
        let src = "function* tri() {\n  yield 1;\n  yield 3;\n}\nlet t = 0;\nfor (const y of tri()) {\n  t += y;\n}\nconsole.log(t);\n";
        let mut rep = Vec::new();
        let o = convert(src, "g.js", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("fn tri() -> Vec<f64>")
                && s.contains("__y.push(1.0);")
                && s.contains("for y in tri()"),
            "{s}"
        );
        let src2 =
            "function* tri() {\n  yield 1;\n}\nconst a = [...tri()];\nconsole.log(a.length);\n";
        let o2 = convert(src2, "g.js", &mut rep);
        assert!(
            o2[0].1.contains("let mut a: Vec<f64> = tri();"),
            "{}",
            o2[0].1
        );
    }

    #[test]
    fn array_spread_concatenates() {
        let src = "const a = [1, 2];\nconst b = [3];\nconst c = [...a, 10, ...b];\nconsole.log(c.length);\n";
        let mut rep = Vec::new();
        let o = convert(src, "s.js", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("c.extend(a.iter().copied());")
                && s.contains("c.push(10.0);")
                && s.contains("c.extend(b.iter().copied());"),
            "{s}"
        );
    }
}
