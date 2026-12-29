//! Laravel の翻訳ファイル(`lang/en/*.php` の `return [...]`)を「キー → 文」の表にする。

use std::collections::BTreeMap;

struct Scan<'a> {
    s: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn skip(&mut self) {
        loop {
            while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
                self.i += 1;
            }
            let rest = &self.s[self.i..];
            if rest.starts_with(b"//") || rest.starts_with(b"#") {
                while self.i < self.s.len() && self.s[self.i] != b'\n' {
                    self.i += 1;
                }
            } else if rest.starts_with(b"/*") {
                self.i += 2;
                while self.i < self.s.len() && !self.s[self.i..].starts_with(b"*/") {
                    self.i += 1;
                }
                self.i = (self.i + 2).min(self.s.len());
            } else {
                return;
            }
        }
    }

    fn eat(&mut self, t: &str) -> bool {
        self.skip();
        let ok = self.s[self.i..].starts_with(t.as_bytes());
        if ok {
            self.i += t.len();
        }
        ok
    }

    fn string(&mut self) -> Option<String> {
        self.skip();
        let q = *self.s.get(self.i)?;
        if q != b'\'' && q != b'"' {
            return None;
        }
        self.i += 1;
        let mut out = vec![];
        while let Some(&c) = self.s.get(self.i) {
            self.i += 1;
            if c == q {
                return String::from_utf8(out).ok();
            }
            if c != b'\\' {
                out.push(c);
                continue;
            }
            let n = *self.s.get(self.i)?;
            self.i += 1;
            match n {
                b'n' if q == b'"' => out.push(b'\n'),
                b't' if q == b'"' => out.push(b'\t'),
                b'\\' => out.push(b'\\'),
                x if x == q => out.push(x),
                x => out.extend([b'\\', x]),
            }
        }
        None
    }

    /// 文字列でも配列でもない値は、次の `,` か閉じ括弧まで読み飛ばす
    fn skip_value(&mut self) {
        let mut depth = 0;
        while self.i < self.s.len() {
            self.skip();
            match self.s.get(self.i) {
                Some(b'\'' | b'"') => {
                    self.string();
                    continue;
                }
                Some(b'(' | b'[') => depth += 1,
                Some(b')' | b']') if depth > 0 => depth -= 1,
                Some(b')' | b']' | b',') if depth == 0 => return,
                None => return,
                _ => {}
            }
            self.i += 1;
        }
    }

    fn array(&mut self, prefix: &str, close: &str, out: &mut BTreeMap<String, String>, depth: u8) {
        if depth > 8 {
            return;
        }
        while !self.eat(close) && self.i < self.s.len() {
            let Some(k) = self.string() else {
                self.skip_value();
                if !self.eat(",") {
                    return;
                }
                continue;
            };
            if !self.eat("=>") {
                self.eat(",");
                continue;
            }
            let key = format!("{prefix}.{k}");
            if self.eat("[") {
                self.array(&key, "]", out, depth + 1);
            } else if self.eat("array(") {
                self.array(&key, ")", out, depth + 1);
            } else if let Some(mut v) = self.string() {
                while self.eat(".") {
                    match self.string() {
                        Some(x) => v.push_str(&x),
                        None => break,
                    }
                }
                out.insert(key, v);
            }
            self.skip_value();
            self.eat(",");
        }
    }
}

/// `lang/en/common.php` などから `common.save` → `Save` を集める。
pub fn collect(files: &[(String, String)]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (name, src) in files {
        let n = format!("/{name}");
        let Some((_, file)) = n.split_once("/lang/en/") else {
            continue;
        };
        let Some(at) = src.find("return") else {
            continue;
        };
        let mut sc = Scan {
            s: src.as_bytes(),
            i: at + 6,
        };
        let group = file.trim_end_matches(".php");
        if sc.eat("[") {
            sc.array(group, "]", &mut out, 0);
        } else if sc.eat("array(") {
            sc.array(group, ")", &mut out, 0);
        }
    }
    out
}

/// Python の文字列リテラル
pub fn py_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 32 => o.push_str(&format!("\\x{:02x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_nested_arrays() {
        let src = "<?php\n// c\nreturn [\n 'save' => 'Sa\\'ve', /* x */\n 'n' => ['a' => 'A' . ' B', 'b' => trans('x'), 'c' => 'C'],\n];";
        let d = super::collect(&[("lang/en/common.php".into(), src.into())]);
        let got: Vec<_> = d.iter().map(|(k, v)| format!("{k}={v}")).collect();
        assert_eq!(got, ["common.n.a=A B", "common.n.c=C", "common.save=Sa've"]);
    }
}
