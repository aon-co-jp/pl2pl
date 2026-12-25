//! rust2mojo 用: 構造体を含む小さな Rust プログラムの変換。
//! 対応外の書き方が1つでもあれば None を返し、従来の変換（TODO と報告）に任せる。
//! Handles only integer/struct fields, so printed values match rustc.

use std::collections::HashMap;

type Structs = HashMap<String, Vec<String>>;

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(|c: char| c.is_ascii_digit())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn strip_comments(src: &str) -> String {
    let mut out = String::new();
    for line in src.lines() {
        let (mut in_str, mut prev, mut end) = (false, ' ', line.len());
        for (i, c) in line.char_indices() {
            if c == '"' && prev != '\\' {
                in_str = !in_str;
            } else if !in_str && c == '/' && line[i + 1..].starts_with('/') {
                end = i;
                break;
            }
            prev = c;
        }
        if !line.trim_start().starts_with("#[derive") {
            out.push_str(&line[..end]);
            out.push('\n');
        }
    }
    out
}

/// Byte index of the bracket closing the one at `open`, skipping string literals.
fn closing(s: &str, open: usize) -> Option<usize> {
    let (mut depth, mut in_str, mut prev) = (0i32, false, ' ');
    for (i, c) in s.char_indices().skip_while(|(i, _)| *i < open) {
        if c == '"' && prev != '\\' {
            in_str = !in_str;
        } else if !in_str && "({[".contains(c) {
            depth += 1;
        } else if !in_str && ")}]".contains(c) {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        prev = c;
    }
    None
}

/// Split at top-level `sep`, dropping empty pieces.
fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut depth, mut in_str, mut prev, mut start) = (0i32, false, ' ', 0);
    let mut v = Vec::new();
    for (i, c) in s.char_indices() {
        if c == '"' && prev != '\\' {
            in_str = !in_str;
        } else if !in_str && "({[".contains(c) {
            depth += 1;
        } else if !in_str && ")}]".contains(c) {
            depth -= 1;
        } else if !in_str && depth == 0 && c == sep {
            v.push(s[start..i].trim());
            start = i + 1;
        }
        prev = c;
    }
    v.push(s[start..].trim());
    v.retain(|p| !p.is_empty());
    v
}

fn ty(t: &str, st: &Structs) -> Option<String> {
    let t = t.trim().trim_start_matches('&').trim();
    match t {
        "i64" | "i32" => Some("Int".into()),
        _ if st.contains_key(t) => Some(t.into()),
        _ => None,
    }
}

/// Plain expression: names, integers, field access, calls, + - *, shared borrows.
fn plain(s: &str) -> Option<String> {
    let ok = s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "_ .,()+-*&".contains(c));
    let keyword = s
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|w| matches!(w, "as" | "if" | "match" | "mut" | "return" | "let"));
    if !ok || keyword || s.contains("&&") {
        return None;
    }
    Some(s.replace('&', ""))
}

/// Expression, with struct literals rewritten to positional constructors.
fn expr(s: &str, st: &Structs) -> Option<String> {
    let s = s.trim();
    let Some(open) = s.find('{') else {
        return plain(s);
    };
    let close = closing(s, open)?;
    let head = s[..open].trim_end();
    let at = head
        .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .map_or(0, |i| i + 1);
    let name = &head[at..];
    let fields = st.get(name)?;
    let mut given = Vec::new();
    for part in split_top(&s[open + 1..close], ',') {
        let (f, e) = part.split_once(':').unwrap_or((part, part));
        given.push((f.trim(), expr(e, st)?));
    }
    let same_order = given
        .iter()
        .map(|g| g.0)
        .eq(fields.iter().map(|f| f.as_str()));
    // Reordering calls could change side effects.
    if given.len() != fields.len() || (!same_order && given.iter().any(|g| g.1.contains('('))) {
        return None;
    }
    let mut args = Vec::new();
    for f in fields {
        args.push(given.iter().find(|g| g.0 == f)?.1.clone());
    }
    let rest = if close + 1 < s.len() {
        expr(&s[close + 1..], st)?
    } else {
        String::new()
    };
    Some(format!(
        "{}{}({}){}",
        plain(&head[..at])?,
        name,
        args.join(", "),
        rest
    ))
}

fn statement(s: &str, st: &Structs) -> Option<String> {
    if let Some(inner) = s
        .strip_prefix("println!(")
        .and_then(|r| r.strip_suffix(')'))
    {
        let parts = split_top(inner, ',');
        let fmt = parts.first()?;
        let holes = fmt.matches("{}").count();
        let braces = fmt.matches(['{', '}']).count();
        if !fmt.starts_with('"') || braces != holes * 2 || holes != parts.len() - 1 {
            return None;
        }
        if holes == 0 {
            return Some(format!("print({fmt})"));
        }
        let args: Option<Vec<_>> = parts[1..].iter().map(|a| expr(a, st)).collect();
        return Some(format!("print({fmt}.format({}))", args?.join(", ")));
    }
    if let Some(r) = s.strip_prefix("let ") {
        let (lhs, rhs) = r.split_once('=')?;
        let lhs = lhs.trim();
        let lhs = lhs.strip_prefix("mut ").unwrap_or(lhs);
        let (name, t) = match lhs.split_once(':') {
            Some((n, t)) => (n.trim(), format!(": {}", ty(t, st)?)),
            None => (lhs, String::new()),
        };
        return is_ident(name)
            .then_some(())
            .and_then(|_| Some(format!("var {name}{t} = {}", expr(rhs, st)?)));
    }
    if let Some(r) = s.strip_prefix("return ") {
        return Some(format!("return {}", expr(r, st)?));
    }
    if let Some((lhs, rhs)) = s.split_once('=') {
        let (lhs, op) = match lhs.trim_end() {
            l if l.ends_with(['+', '-', '*']) => (&l[..l.len() - 1], &l[l.len() - 1..]),
            l => (l, ""),
        };
        let lhs = lhs.trim();
        if !lhs.split('.').all(is_ident) {
            return None;
        }
        return Some(format!("{lhs} {op}= {}", expr(rhs, st)?));
    }
    // A bare call.
    s.ends_with(')').then(|| expr(s, st)).flatten()
}

fn function(head: &str, body: &str, st: &Structs) -> Option<String> {
    let open = head.find('(')?;
    let close = closing(head, open)?;
    let name = head[..open].trim();
    let mut params = Vec::new();
    for p in split_top(&head[open + 1..close], ',') {
        let (n, t) = p.split_once(':')?;
        if !is_ident(n.trim()) || t.contains("mut ") {
            return None;
        }
        params.push(format!("{}: {}", n.trim(), ty(t, st)?));
    }
    let tail = head[close + 1..].trim();
    let ret = match tail.strip_prefix("->") {
        Some(t) => Some(ty(t, st)?),
        None if tail.is_empty() => None,
        None => return None,
    };
    let arrow = ret.as_ref().map_or(String::new(), |r| format!(" -> {r}"));
    let mut out = format!("def {name}({}) raises{arrow}:\n", params.join(", "));
    let stmts = split_top(body, ';');
    let has_tail = ret.is_some() && !body.trim_end().ends_with(';');
    for (i, s) in stmts.iter().enumerate() {
        let line = if has_tail && i + 1 == stmts.len() && !s.starts_with("return ") {
            format!("return {}", expr(s, st)?)
        } else {
            statement(s, st)?
        };
        out.push_str(&format!("    {line}\n"));
    }
    if stmts.is_empty() {
        out.push_str("    pass\n");
    }
    Some(out)
}

pub(crate) fn convert(src: &str) -> Option<String> {
    let src = strip_comments(src);
    let mut rest = src.trim();
    let mut st = Structs::new();
    let mut structs = String::new();
    let mut funcs = Vec::new();
    while !rest.is_empty() {
        let item = rest.strip_prefix("pub ").unwrap_or(rest);
        let open = item.find('{')?;
        let close = closing(item, open)?;
        let (head, body) = (item[..open].trim(), &item[open + 1..close]);
        if let Some(name) = head.strip_prefix("struct ") {
            let name = name.trim();
            if !is_ident(name) {
                return None;
            }
            structs.push_str(&format!(
                "@fieldwise_init\nstruct {name}(ImplicitlyCopyable, Movable):\n"
            ));
            let mut fields = Vec::new();
            for f in split_top(body, ',') {
                let (n, t) = f.strip_prefix("pub ").unwrap_or(f).split_once(':')?;
                if t.contains('&') {
                    return None;
                }
                structs.push_str(&format!("    var {}: {}\n", n.trim(), ty(t, &st)?));
                fields.push(n.trim().to_string());
            }
            if fields.is_empty() {
                return None;
            }
            structs.push('\n');
            st.insert(name.to_string(), fields);
        } else {
            funcs.push((head.strip_prefix("fn ")?, body));
        }
        rest = item[close + 1..].trim_start();
    }
    if st.is_empty() {
        return None;
    }
    let funcs: Option<Vec<_>> = funcs.iter().map(|(h, b)| function(h, b, &st)).collect();
    Some(format!("{structs}{}", funcs?.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn struct_program() {
        let out = convert(
            "struct P { x: i64, y: i64 }\nfn main() {\n    let p = P { y: 2, x: 1 };\n    println!(\"{}\", p.x);\n}\n",
        )
        .unwrap();
        assert!(out.contains("var p = P(1, 2)"));
        assert!(out.contains("print(\"{}\".format(p.x))"));
    }

    #[test]
    fn unsupported_falls_back() {
        assert!(convert("struct P { x: f64 }\nfn main() {}\n").is_none());
        assert!(convert("fn main() {}\n").is_none());
    }
}
