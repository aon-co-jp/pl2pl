#[cfg(pl2pl_rmojo)]
use crate::portable::Syntax;

// Read only literal Syntax rows. Never execute the input Rust file.
fn read_grammar(src: &str) -> Result<Vec<[String; 7]>, String> {
    let body = src
        .split_once("const LANGS:&[Syntax]=&[")
        .and_then(|(_, s)| s.split_once("\n];"))
        .ok_or("missing LANGS table")?
        .0;
    let raw = regex::Regex::new("r#\"(.*?)\"#").unwrap();
    let mut table = vec![];
    for line in body.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let line = line.strip_suffix(',').ok_or("invalid Syntax row")?;
        let data = raw.replace_all(line, |c: &regex::Captures| {
            serde_json::to_string(&c[1]).unwrap()
        });
        let row: [String; 7] = serde_json::from_str(&data).map_err(|e| e.to_string())?;
        if row[0].is_empty()
            || !row[0]
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            || table.iter().any(|r: &[String; 7]| r[0] == row[0])
            || row[3..6].iter().any(|s| s.matches('#').count() != 1)
        {
            return Err("invalid language or operand".into());
        }
        table.push(row);
    }
    if table.is_empty() {
        return Err("empty grammar".into());
    }
    Ok(table)
}
fn generate(table: &[[String; 7]]) -> String {
    let mut rows = String::new();
    for syntax in table {
        rows.push_str(&format!(
            "    if name == \"{}\":\n        return {}\n",
            syntax[0],
            serde_json::to_string(syntax).unwrap()
        ));
    }
    let plan = include_str!("test_mode.rs");
    let choices = |key: &str| plan.split_once(key).unwrap().1.split_once(" {").unwrap().0;
    include_str!("../studio/convert.rmojo")
        .trim_start_matches('\u{feff}')
        .replace("    # GRAMMAR", &rows)
        .replace("# SOURCES", choices("for lang in "))
        .replace("# TARGETS", choices("for target in "))
}
pub(crate) fn application() -> String {
    generate(&read_grammar(include_str!("portable.rs")).expect("pl2pl grammar"))
}
#[test]
fn exported_grammar_matches_native() {
    let rows = read_grammar(include_str!("portable.rs")).unwrap();
    assert_eq!(rows, crate::portable::LANGS);
    assert!(read_grammar("fn main() {}").is_err());
    assert!(!application().contains("# GRAMMAR"));
}
#[cfg(pl2pl_rmojo)]
pub fn targets() -> Result<Vec<String>, String> {
    let list = call("targets", &[])?;
    Ok(list.lines().map(str::to_owned).collect())
}
#[cfg(pl2pl_rmojo)]
pub fn test_plan() -> Result<Vec<(String, String)>, String> {
    call("test_plan", &[])?
        .lines()
        .map(|s| {
            s.split_once(':')
                .map(|(a, b)| (a.into(), b.into()))
                .ok_or_else(|| "invalid RMojo test plan".into())
        })
        .collect()
}
#[cfg(all(test, pl2pl_rmojo))]
#[test]
fn native_application() {
    assert!(dashboard("<a>&", 2, 1, 0)
        .unwrap()
        .contains("&lt;a&gt;&amp;"));
    assert_eq!(targets().unwrap().len(), 5);
    assert_eq!(test_plan().unwrap().len(), 35);
}
pub(crate) fn export(input: &str, output: &str) -> Result<(), String> {
    use std::io::Write;
    let src = std::fs::read_to_string(input).map_err(|e| e.to_string())?;
    let output_code = generate(&read_grammar(&src)?);
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)
        .map_err(|e| e.to_string())?;
    f.write_all(output_code.as_bytes())
        .map_err(|e| e.to_string())
}

#[cfg(pl2pl_rmojo)]
extern crate rmojo;
#[cfg(pl2pl_rmojo)]
use self::rmojo::Value;
#[cfg(pl2pl_rmojo)]
fn call(name: &str, args: &[Value]) -> Result<String, String> {
    thread_local! {
        static VM:Result<rmojo::CompiledProgram,String>=rmojo::compile_source(&application());
    }
    VM.with(|vm| {
        let limits = rmojo::Limits {
            max_steps: 2_000_000,
            max_ms: Some(5000),
        };
        match vm
            .as_ref()
            .map_err(Clone::clone)?
            .call_limited(name, args, &limits)?
        {
            Value::Str(s) => Ok(s),
            _ => Err("Unexpected RMojo result".into()),
        }
    })
}
#[cfg(pl2pl_rmojo)]
pub fn convert(
    from: &Syntax,
    to: &Syntax,
    lines: impl Iterator<Item = (usize, impl AsRef<str>)>,
) -> Result<String, String> {
    use std::fmt::Write;
    let mut body = String::new();
    for (i, line) in lines {
        writeln!(body, "{i}:{}", line.as_ref()).unwrap();
    }
    let s = call(
        "convert_body",
        &[
            Value::Str(from[0].into()),
            Value::Str(to[0].into()),
            Value::Str(body),
            Value::Str(to.join("\x1f")),
        ],
    )?;
    if let Some(e) = s.strip_prefix("ERR:") {
        return Err(e.to_owned());
    }
    s.strip_prefix("OK:")
        .map(str::to_owned)
        .ok_or_else(|| "Invalid RMojo result".into())
}
#[cfg(pl2pl_rmojo)]
pub fn dashboard(
    title: &str,
    total: i64,
    generated: i64,
    fragments: i64,
) -> Result<String, String> {
    call(
        "dashboard",
        &[
            Value::Str(title.into()),
            Value::Int(total),
            Value::Int(generated),
            Value::Int(fragments),
        ],
    )
}
#[cfg(pl2pl_rmojo)]
pub fn guard(target: &str, name: &str, expr: &str) -> Result<String, String> {
    call(
        "emit_guard",
        &[
            Value::Str(target.into()),
            Value::Str(name.into()),
            Value::Str(expr.into()),
        ],
    )
}
// Parse entire data-only modules, never evaluate user-supplied JS.
#[cfg(pl2pl_rmojo)]
pub fn data_module(src: &str, target: &str) -> Option<Result<String, String>> {
    use regex::Regex;
    use std::sync::LazyLock;
    static WRAP: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?x)\A\s*(?:export\s+)?const\s+([a-zA-Z_]\w*)\s*=\s*\(\s*([a-zA-Z_]\w*)\s*(?::\s*string)?\s*\)\s*=>\s*\{\s*return[\x20\t]+\{\s*([a-zA-Z_]\w*)\s*:\s*([a-zA-Z_]\w*)\s*,?\s*\}\s*;?\s*\}\s*;?\s*export\s+default\s+([a-zA-Z_]\w*)\s*;?\s*\z").unwrap()
    });
    static TABLE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?s)\A\s*(?:export\s+)?const\s+([a-zA-Z_]\w*)\s*=\s*\[(.*)\]\s*;\s*export\s+default\s+([a-zA-Z_]\w*)\s*;?\s*\z").unwrap()
    });
    static ROW: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\s*\{([^{}]+)\}\s*(,|$)").unwrap());
    static FIELD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^\s*([a-zA-Z_]\w*)\s*:\s*"([^"\\\p{C}{}]*)"\s*(,|$)"#).unwrap()
    });
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    if let Some(data) = bindings(src) {
        return Some(call(
            "emit_bindings",
            &[Value::Str(target.into()), Value::Str(data)],
        ));
    }
    let (name, key, records) = if let Some(c) = WRAP.captures(src) {
        if c[1] != c[5] || c[2] != c[4] || &c[3] == "__proto__" {
            return None;
        }
        (c[1].to_owned(), c[3].to_owned(), String::new())
    } else {
        let c = TABLE.captures(src)?;
        if c[1] != c[3] {
            return None;
        }
        let mut rest = c[2].trim();
        let mut rows = vec![];
        while !rest.is_empty() {
            let row = ROW.captures(rest)?;
            let mut fields = row[1].trim();
            let mut unique = std::collections::HashSet::new();
            let mut entries = vec![];
            while !fields.is_empty() {
                let field = FIELD.captures(fields)?;
                if &field[1] == "__proto__"
                    || !unique.insert(field[1].to_owned())
                    || unique.len() > 10
                {
                    return None;
                }
                entries.push(format!("\"{}\"\x1f\"{}\"", &field[1], &field[2]));
                fields = fields[field[0].len()..].trim();
            }
            if entries.is_empty() || rows.len() >= 128 {
                return None;
            }
            rows.push(entries.join("\x1e"));
            rest = rest[row[0].len()..].trim();
        }
        if rows.is_empty() {
            return None;
        }
        (c[1].to_owned(), String::new(), rows.join("\x1d"))
    };
    Some(call(
        "emit_module",
        &[
            Value::Str(target.to_owned()),
            Value::Str(name),
            Value::Str(key),
            Value::Str(records),
        ],
    ))
}
#[cfg(all(test, pl2pl_rmojo))]
#[test]
fn static_modules_are_atomic() {
    let wrap = "const box = (s: string) => {return { value:s };}; export default box;";
    let rows = r##"export const options = [{name:"Blue",rgb:"#abc",},]; export default options;"##;
    for t in targets().unwrap() {
        for s in [wrap, rows] {
            let code = data_module(s, &t).unwrap().unwrap();
            assert!(code.contains("value") || code.contains("#abc"));
            assert!(data_module(&format!("{s} sideEffect()"), &t).is_none());
        }
    }
    for invalid in [
        wrap.replace("value:s", "value:t"),
        wrap.replace("return ", "return\n"),
        rows.replace("default options", "default other"),
        rows.replace("rgb:", "name:"),
        rows.replace("rgb:", "__proto__:"),
        rows.replace("\"Blue\"", "fetch()"),
    ] {
        assert!(data_module(&invalid, "axum").is_none());
    }
}

// Consume only the declaration grammar. In particular, a comment marker
// inside a quoted string is data, and a trailing statement rejects the module.
#[cfg(pl2pl_rmojo)]
fn bindings(src: &str) -> Option<String> {
    struct Lexer<'a>(&'a str);
    impl<'a> Lexer<'a> {
        fn take(&mut self, token: &str) -> bool {
            if let Some(tail) = self.0.strip_prefix(token) {
                self.0 = tail;
                true
            } else {
                false
            }
        }
        fn next(&mut self) -> Option<char> {
            let c = self.0.chars().next()?;
            self.0 = &self.0[c.len_utf8()..];
            Some(c)
        }
        fn skip(&mut self) -> Option<bool> {
            let mut newline = false;
            loop {
                let before = self.0;
                self.0 = self
                    .0
                    .trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
                if self.take("//") {
                    self.0 = self.0.trim_start_matches(|c| {
                        !matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
                    });
                } else if self.take("/*") {
                    self.0 = self.0.split_once("*/")?.1;
                }
                if before.len() == self.0.len() {
                    return Some(newline);
                }
                newline |= before[..before.len() - self.0.len()]
                    .contains(['\r', '\n', '\u{2028}', '\u{2029}']);
            }
        }
        fn word(&mut self) -> Option<&'a str> {
            self.skip()?;
            let start = self.0;
            let first = self.next()?;
            if !first.is_alphabetic() && !matches!(first, '_' | '$') {
                return None;
            }
            self.0 = self
                .0
                .trim_start_matches(|c: char| c.is_alphanumeric() || matches!(c, '_' | '$'));
            Some(&start[..start.len() - self.0.len()])
        }
        fn hex(&mut self, n: usize) -> Option<u32> {
            let mut value = 0;
            for _ in 0..n {
                value = value * 16 + self.next()?.to_digit(16)?;
            }
            Some(value)
        }
        fn text(&mut self) -> Option<String> {
            self.skip()?;
            let quote = self.next()?;
            if !matches!(quote, '\'' | '"') {
                return None;
            }
            let mut s = String::new();
            loop {
                let c = self.next()?;
                if c == quote {
                    return Some(s);
                }
                let ch = match c {
                    '\r' | '\n' | '\u{2028}' | '\u{2029}' => return None,
                    '\\' => match self.next()? {
                        'n' => '\n',
                        'r' => '\r',
                        't' => '\t',
                        x @ ('"' | '\'' | '\\' | '/') => x,
                        'x' => char::from_u32(self.hex(2)?)?,
                        'u' => {
                            let mut n = self.hex(4)?;
                            if (0xd800..=0xdbff).contains(&n) {
                                if !self.take("\\u") {
                                    return None;
                                }
                                let lo = self.hex(4)?;
                                if !(0xdc00..=0xdfff).contains(&lo) {
                                    return None;
                                }
                                n = 0x10000 + ((n - 0xd800) << 10) + (lo - 0xdc00);
                            }
                            char::from_u32(n)?
                        }
                        _ => return None,
                    },
                    x => x,
                };
                if ch.is_control() && !matches!(ch, '\r' | '\n' | '\t') {
                    return None;
                }
                s.push(ch);
            }
        }
        fn finish(&mut self) -> Option<()> {
            let newline = self.skip()?;
            (self.take(";") || self.0.is_empty() || newline).then_some(())
        }
    }
    let mut lexer = Lexer(src);
    let mut entries = vec![];
    let mut seen = std::collections::HashSet::new();
    loop {
        lexer.skip()?;
        if lexer.0.is_empty() {
            break;
        }
        if entries.is_empty() && lexer.0.starts_with(['\'', '"']) {
            if lexer.text()? != "use strict" {
                return None;
            }
            lexer.finish()?;
            continue;
        }
        if lexer.word()? != "export" || !matches!(lexer.word()?, "let" | "const") {
            return None;
        }
        loop {
            let name = lexer.word()?;
            let reserved="arguments await break case catch class const continue debugger default delete do else enum eval export extends false finally for function if implements import in instanceof interface let new null package private protected public return static super switch this throw true try typeof var void while with yield";
            if entries.len() >= 128
                || !seen.insert(name)
                || reserved.split_whitespace().any(|k| k == name)
            {
                return None;
            }
            lexer.skip()?;
            if lexer.take(":") && lexer.word()? != "string" {
                return None;
            }
            lexer.skip()?;
            if !lexer.take("=") {
                return None;
            }
            let value = lexer.text()?;
            entries.push(format!(
                "\"{}\"\x1f{}",
                name,
                serde_json::to_string(&value).ok()?
            ));
            let newline = lexer.skip()?;
            if lexer.take(",") {
                continue;
            }
            if !lexer.take(";") && !lexer.0.is_empty() && !newline {
                return None;
            }
            break;
        }
    }
    (!entries.is_empty()).then(|| entries.join("\x1e"))
}
#[cfg(all(test, pl2pl_rmojo))]
#[test]
fn binding_lexer_preserves_text() {
    let src = r#"/* banner */ 'use strict'
export /* note */ const 日本語 = 'https://site/a/*b*/', $b = "a\"b"
export let face: string = '\uD83D\uDE00' // comment
export const letter = '\x41\u3042'"#;
    for target in targets().unwrap() {
        let out = data_module(src, &target).unwrap().unwrap();
        for expected in ["日本語", "https://site/a/*b*/", "a\\\"b", "😀", "Aあ", "$b"] {
            assert!(out.contains(expected), "{target}: {expected}");
        }
    }
    for bad in [
        r#"export let x = '\uD800';"#,
        "export const x = 'abc' + f();",
        "export let x='a' export let y='b';",
        "export const if='bad';",
        "export let x='a';/*",
    ] {
        assert!(bindings(bad).is_none());
    }
}
#[cfg(all(test, pl2pl_rmojo))]
#[test]
fn named_string_bindings() {
    let s="/* banner */\r\n'use strict';\nexport let A = 'a'; // note\nexport const B: string = \"https://example.org/\";";
    for t in targets().unwrap() {
        let out = data_module(s, &t).unwrap().unwrap();
        assert!(
            out.contains("\"A\"") && out.contains("\"a\"") && out.contains("https://example.org/")
        );
    }
    for suffix in [
        "\nA = 'z';",
        "\nexport const A = 'other';",
        "\nexport let C = read();",
        "\n/*",
        "\n// comment\u{2028}run()",
    ] {
        assert!(data_module(&format!("{s}{suffix}"), "axum").is_none());
    }
}
