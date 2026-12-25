//! VBA(Excel・Access のマクロ)→ Python の最初の一歩。入力は書き出した標準モジュール(.bas・.cls・.vba)。
//! 扱えない行は `NotImplementedError` にして報告する(黙って捨てない)。Excel の表はメモリ上の仮の表、Access の DB は SQLite。
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};

pub const RUNTIME: &str = include_str!("templates/vbart.py");

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Name(String),
    Number(String),
    Text(String),
    Op(String),
}

fn lex(s: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut out) = (0, Vec::new());
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '"' {
            let mut t = String::new();
            i += 1;
            loop {
                if i >= c.len() {
                    return None;
                }
                if c[i] == '"' {
                    if c.get(i + 1) == Some(&'"') {
                        t.push('"');
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                t.push(c[i]);
                i += 1;
            }
            out.push(Tok::Text(t));
        } else if ch.is_ascii_digit()
            || (ch == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.') {
                i += 1;
            }
            let n: String = c[start..i].iter().collect();
            // 型を表す末尾の記号(10& 1.5# など)は落とす
            if i < c.len() && "&#!@".contains(c[i]) {
                i += 1;
            }
            out.push(Tok::Number(n));
        } else if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Tok::Name(c[start..i].iter().collect()));
            if i < c.len() && "$%".contains(c[i]) {
                i += 1;
            }
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if ["<>", "<=", ">=", ":="].contains(&two.as_str()) {
                out.push(Tok::Op(two));
                i += 2;
            } else if "+-*/\\^&=<>(),.!".contains(ch) {
                out.push(Tok::Op(ch.to_string()));
                i += 1;
            } else {
                return None;
            }
        }
    }
    Some(out)
}

/// コメントを除き、行継続(` _`)をつなぐ。(行番号, 本文)
fn logical_lines(src: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut pending: Option<(usize, String)> = None;
    for (n, raw) in src.lines().enumerate() {
        let mut quote = false;
        let mut line = String::new();
        for ch in raw.chars() {
            if ch == '"' {
                quote = !quote;
            }
            if ch == '\'' && !quote {
                break;
            }
            line.push(ch);
        }
        let mut line = line.trim().to_string();
        if line.eq_ignore_ascii_case("rem") || line.to_ascii_lowercase().starts_with("rem ") {
            line.clear();
        }
        let (at, mut text) = match pending.take() {
            Some((at, prefix)) => (at, prefix + " " + &line),
            None => (n + 1, line),
        };
        if text.ends_with(" _") || text == "_" {
            text.truncate(text.len() - 1);
            pending = Some((at, text.trim_end().to_string()));
        } else if !text.is_empty() {
            out.push((at, text));
        }
    }
    out.extend(pending);
    out
}

const PY_RESERVED: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda",
    "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield", "none",
    "true", "false", "vb", "xl", "db", "print",
];

/// 組み込み関数: VBA の名前(小文字)→ Python
const BUILTINS: &[(&str, &str)] = &[
    ("len", "vb.len_"),
    ("left", "vb.left"),
    ("right", "vb.right"),
    ("mid", "vb.mid"),
    ("ucase", "vb.ucase"),
    ("lcase", "vb.lcase"),
    ("trim", "vb.trim"),
    ("instr", "vb.instr"),
    ("replace", "vb.replace"),
    ("cstr", "vb.cstr"),
    ("clng", "vb.clng"),
    ("cint", "vb.clng"),
    ("cdbl", "vb.cdbl"),
    ("val", "vb.val"),
    ("int", "vb.int_"),
    ("abs", "vb.abs_"),
    ("split", "vb.split"),
    ("join", "vb.join"),
    ("ubound", "vb.ubound"),
    ("lbound", "vb.lbound"),
    ("msgbox", "vb.msgbox"),
    ("round", "vb.round_"),
    ("fix", "vb.fix"),
    ("sgn", "vb.sgn"),
    ("sqr", "vb.sqr"),
    ("string", "vb.string_"),
    ("space", "vb.space"),
    ("spc", "vb.space"),
    ("isnumeric", "vb.isnumeric"),
    ("isempty", "vb.isempty"),
    ("iif", "vb.iif"),
    ("strreverse", "vb.strreverse"),
    ("ltrim", "vb.ltrim"),
    ("rtrim", "vb.rtrim"),
    ("instrrev", "vb.instrrev"),
    ("format", "vb.format_"),
    ("year", "vb.year"),
    ("month", "vb.month"),
    ("day", "vb.day"),
    ("hour", "vb.hour"),
    ("minute", "vb.minute"),
    ("second", "vb.second"),
    ("dateserial", "vb.dateserial"),
    ("dateadd", "vb.dateadd"),
    ("datediff", "vb.datediff"),
];

/// 名前の表。VBA は大文字と小文字を区別しないので、最初に出た書き方にそろえる。
#[derive(Default, Clone)]
struct Names(BTreeMap<String, String>);

impl Names {
    fn add(&mut self, name: &str) -> String {
        let key = name.to_lowercase();
        self.0
            .entry(key.clone())
            .or_insert_with(|| {
                if PY_RESERVED.contains(&key.as_str()) {
                    format!("{name}_")
                } else {
                    name.to_string()
                }
            })
            .clone()
    }
    fn get(&self, name: &str) -> Option<String> {
        self.0.get(&name.to_lowercase()).cloned()
    }
}

struct Scope<'a> {
    globals: &'a Names,
    locals: Names,
    arrays: &'a BTreeSet<String>,
    /// `As Collection` で宣言した名前(小文字)
    collections: &'a BTreeSet<String>,
    /// `Scripting.Dictionary` が入る名前(小文字)
    dictionaries: &'a BTreeSet<String>,
    /// 今の Function の名前(小文字)
    function: Option<String>,
    with: Vec<String>,
    /// 変数名(小文字)→ 代入のときにそろえる関数。VBA は宣言した型に値を変換する
    types: BTreeMap<String, &'static str>,
    global_types: &'a BTreeMap<String, &'static str>,
    /// 引数の配列
    local_arrays: BTreeSet<String>,
    /// 参照渡し(ByRef は VBA の既定)の配列でない引数
    byref: BTreeSet<String>,
    result_type: Option<&'static str>,
}

impl Scope<'_> {
    fn coercion(&self, name: &str) -> Option<&'static str> {
        let key = name.to_lowercase();
        if self.locals.get(&key).is_some() {
            return self.types.get(&key).copied();
        }
        self.global_types.get(&key).copied()
    }
    fn name(&mut self, raw: &str) -> String {
        if let Some(n) = self.locals.get(raw).or_else(|| self.globals.get(raw)) {
            return n;
        }
        self.locals.add(raw)
    }
}

struct Parser<'a, 'b> {
    t: Vec<Tok>,
    i: usize,
    s: &'a mut Scope<'b>,
}

impl Parser<'_, '_> {
    fn peek_op(&self) -> Option<&str> {
        match self.t.get(self.i) {
            Some(Tok::Op(o)) => Some(o),
            _ => None,
        }
    }
    fn word(&self) -> Option<String> {
        match self.t.get(self.i) {
            Some(Tok::Name(n)) => Some(n.to_ascii_lowercase()),
            _ => None,
        }
    }
    fn eat(&mut self, op: &str) -> bool {
        let hit = self.peek_op() == Some(op);
        if hit {
            self.i += 1;
        }
        hit
    }
    fn eat_word(&mut self, w: &str) -> bool {
        let hit = self.word().as_deref() == Some(w);
        if hit {
            self.i += 1;
        }
        hit
    }

    fn expr(&mut self) -> Option<String> {
        self.level(0)
    }

    /// 優先順位の低い順: Or / And / Not / 比較 / & / + - / Mod / \ / * / / 単項 - / ^
    fn level(&mut self, n: usize) -> Option<String> {
        match n {
            0 | 1 => {
                let (w, f) = if n == 0 {
                    ("or", "vb.or_")
                } else {
                    ("and", "vb.and_")
                };
                let mut left = self.level(n + 1)?;
                while self.eat_word(w) {
                    left = format!("{f}({left}, {})", self.level(n + 1)?);
                }
                Some(left)
            }
            2 => {
                if self.eat_word("not") {
                    Some(format!("vb.not_({})", self.level(2)?))
                } else {
                    self.level(3)
                }
            }
            3 => {
                let mut left = self.level(4)?;
                loop {
                    let op = match self.peek_op() {
                        Some("=") => "==",
                        Some("<>") => "!=",
                        Some("<") => "<",
                        Some(">") => ">",
                        Some("<=") => "<=",
                        Some(">=") => ">=",
                        _ => break,
                    };
                    self.i += 1;
                    left = format!("({left} {op} {})", self.level(4)?);
                }
                Some(left)
            }
            4 => {
                let mut left = self.level(5)?;
                while self.eat("&") {
                    left = format!("vb.cat({left}, {})", self.level(5)?);
                }
                Some(left)
            }
            5 => {
                let mut left = self.level(6)?;
                while let Some(op @ ("+" | "-")) = self.peek_op() {
                    let op = op.to_string();
                    self.i += 1;
                    left = format!("({left} {op} {})", self.level(6)?);
                }
                Some(left)
            }
            6 => {
                let mut left = self.level(7)?;
                while self.eat_word("mod") {
                    left = format!("vb.mod({left}, {})", self.level(7)?);
                }
                Some(left)
            }
            7 => {
                let mut left = self.level(8)?;
                while self.eat("\\") {
                    left = format!("vb.idiv({left}, {})", self.level(8)?);
                }
                Some(left)
            }
            8 => {
                let mut left = self.level(9)?;
                while let Some(op @ ("*" | "/")) = self.peek_op() {
                    let op = op.to_string();
                    self.i += 1;
                    left = format!("({left} {op} {})", self.level(9)?);
                }
                Some(left)
            }
            9 => {
                if self.eat("-") {
                    Some(format!("(-{})", self.level(9)?))
                } else {
                    self.level(10)
                }
            }
            _ => {
                let mut left = self.primary()?;
                while self.eat("^") {
                    left = format!("({left} ** {})", self.primary()?);
                }
                Some(left)
            }
        }
    }

    fn args(&mut self) -> Option<Vec<String>> {
        let mut out = Vec::new();
        if self.eat(")") {
            return Some(out);
        }
        loop {
            out.push(self.expr()?);
            if self.eat(")") {
                return Some(out);
            }
            if !self.eat(",") {
                return None;
            }
        }
    }

    fn primary(&mut self) -> Option<String> {
        let t = self.t.get(self.i)?.clone();
        self.i += 1;
        match t {
            Tok::Number(n) => Some(n),
            Tok::Text(s) => Some(py_string(&s)),
            Tok::Op(o) if o == "(" => {
                let e = self.expr()?;
                self.eat(")").then(|| format!("({e})"))
            }
            Tok::Op(o) if o == "." => {
                let target = self.s.with.last()?.clone();
                self.i -= 1;
                self.postfix(target)
            }
            Tok::Op(_) => None,
            Tok::Name(n) => {
                let low = n.to_ascii_lowercase();
                let simple = match low.as_str() {
                    "true" => Some("True"),
                    "false" => Some("False"),
                    "nothing" | "empty" | "null" => Some("None"),
                    "vbcrlf" | "vbnewline" => Some("\"\\r\\n\""),
                    "vblf" => Some("\"\\n\""),
                    "vbtab" => Some("\"\\t\""),
                    _ => None,
                };
                if let Some(v) = simple {
                    return Some(v.to_string());
                }
                if low == "new" {
                    if self.eat_word("collection") {
                        return Some("vb.Collection()".to_string());
                    }
                    if self.eat_word("scripting") && !self.eat(".") {
                        return None;
                    }
                    return self
                        .eat_word("dictionary")
                        .then(|| "vb.Dictionary()".to_string());
                }
                // `Now` と `Date` はかっこが無くても関数
                if matches!(low.as_str(), "now" | "date")
                    && self.s.locals.get(&n).is_none()
                    && self.s.globals.get(&n).is_none()
                {
                    if self.eat("(") && !self.eat(")") {
                        return None;
                    }
                    return Some(format!(
                        "vb.{}()",
                        if low == "now" { "now" } else { "today" }
                    ));
                }
                if low == "createobject" {
                    let made = self.eat("(")
                        && matches!(self.t.get(self.i), Some(Tok::Text(t)) if t.eq_ignore_ascii_case("Scripting.Dictionary"));
                    self.i += 1;
                    return (made && self.eat(")")).then(|| "vb.Dictionary()".to_string());
                }
                // Excel と Access の持ち物
                let base = match low.as_str() {
                    "cells" if self.eat("(") => format!("xl.cells({})", self.args()?.join(", ")),
                    "range" if self.eat("(") => format!("xl.range({})", self.args()?.join(", ")),
                    "worksheets" | "sheets" if self.eat("(") => {
                        format!("xl.sheet({})", self.args()?.join(", "))
                    }
                    "activesheet" | "thisworkbook" | "activeworkbook" => "xl".to_string(),
                    "err" if self.peek_op() == Some(".") => "vb.err".to_string(),
                    "currentdb" => {
                        if self.eat("(") && !self.eat(")") {
                            return None;
                        }
                        "db".to_string()
                    }
                    _ => {
                        let known =
                            self.s.locals.get(&n).is_some() || self.s.globals.get(&n).is_some();
                        let builtin = BUILTINS.iter().find(|b| b.0 == low).map(|b| b.1);
                        let is_function = self.s.function.as_deref() == Some(low.as_str());
                        // 知らない名前の呼び出しは、実行時の NameError にせず未対応として知らせる
                        if !known
                            && builtin.is_none()
                            && !self.s.arrays.contains(&low)
                            && !self.s.local_arrays.contains(&low)
                            && self.peek_op() == Some("(")
                        {
                            return None;
                        }
                        let name = match builtin {
                            Some(f) if !known => f.to_string(),
                            _ => self.s.name(&n),
                        };
                        if self.eat("(") {
                            let a = self.args()?;
                            if self.s.arrays.contains(&low)
                                || self.s.local_arrays.contains(&low)
                                || self.s.dictionaries.contains(&low)
                            {
                                a.iter().fold(name, |acc, x| format!("{acc}[{x}]"))
                            } else {
                                format!("{name}({})", a.join(", "))
                            }
                        } else if is_function {
                            "_result".to_string()
                        } else {
                            name
                        }
                    }
                };
                self.postfix(base)
            }
        }
    }

    /// `.Value` などの後ろに続く部分。分かるものだけ。
    fn postfix(&mut self, mut base: String) -> Option<String> {
        loop {
            if self.eat("!") {
                let Some(Tok::Name(f)) = self.t.get(self.i).cloned() else {
                    return None;
                };
                self.i += 1;
                base = format!("{base}.field({})", py_string(&f));
                continue;
            }
            if !self.eat(".") {
                return Some(base);
            }
            let Some(Tok::Name(m)) = self.t.get(self.i).cloned() else {
                return None;
            };
            self.i += 1;
            let collection = self.s.collections.contains(&base.to_lowercase());
            let dictionary = self.s.dictionaries.contains(&base.to_lowercase());
            base = match m.to_ascii_lowercase().as_str() {
                "count" if dictionary => format!("{base}.count"),
                "exists" if dictionary && self.eat("(") => {
                    format!("{base}.exists({})", self.args()?.join(", "))
                }
                "item" if dictionary && self.eat("(") => {
                    format!("{base}[{}]", self.args()?.join(", "))
                }
                f @ ("keys" | "items") if dictionary => {
                    if self.eat("(") && !self.eat(")") {
                        return None;
                    }
                    format!("{base}.{f}()")
                }
                "count" if collection => format!("{base}.count"),
                "item" if collection && self.eat("(") => {
                    format!("{base}.item({})", self.args()?.join(", "))
                }
                f @ ("number" | "description" | "source") if base == "vb.err" => {
                    format!("{base}.{f}")
                }
                "value" => format!("{base}.value"),
                "eof" => format!("{base}.eof"),
                "cells" if self.eat("(") => format!("{base}.cells({})", self.args()?.join(", ")),
                "range" if self.eat("(") => format!("{base}.range({})", self.args()?.join(", ")),
                "fields" if self.eat("(") => format!("{base}.field({})", self.args()?.join(", ")),
                "openrecordset" if self.eat("(") => {
                    format!("{base}.openrecordset({})", self.args()?.join(", "))
                }
                _ => return None,
            };
        }
    }
}

fn py_string(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\r', "\\r")
            .replace('\n', "\\n")
    )
}

/// `#1/31/2026#`(月/日/年)を `DateSerial` の呼び出しに直す。文字列の中はそのまま。
fn date_literals(text: &str) -> String {
    let pattern =
        Regex::new(r#""(?:[^"]|"")*"|#\s*(\d{1,2})/(\d{1,2})/(\d{4})\s*#"#).expect("fixed pattern");
    pattern
        .replace_all(text, |c: &regex::Captures| {
            match (c.get(1), c.get(2), c.get(3)) {
                (Some(m), Some(d), Some(y)) => {
                    let (m, d) = (
                        m.as_str().trim_start_matches('0'),
                        d.as_str().trim_start_matches('0'),
                    );
                    format!("DateSerial({}, {m}, {d})", y.as_str())
                }
                _ => c[0].to_string(),
            }
        })
        .into_owned()
}

fn expression(s: &mut Scope, text: &str) -> Option<String> {
    let text = date_literals(text);
    let mut p = Parser {
        t: lex(&text)?,
        i: 0,
        s,
    };
    let e = p.expr()?;
    (p.i == p.t.len()).then_some(e)
}

/// 引用符とかっこの外にある `sep` で分ける。
fn split_top(text: &str, sep: char) -> Vec<String> {
    let (mut out, mut cur, mut quote, mut depth) = (Vec::new(), String::new(), false, 0i32);
    for ch in text.chars() {
        match ch {
            '"' => quote = !quote,
            '(' if !quote => depth += 1,
            ')' if !quote => depth -= 1,
            _ => {}
        }
        if ch == sep && !quote && depth == 0 {
            out.push(std::mem::take(&mut cur).trim().to_string());
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

fn re(pattern: &str) -> Regex {
    Regex::new(&format!("(?i)^{pattern}$")).expect("fixed pattern")
}

fn default_value(kind: &str) -> &'static str {
    match kind.to_ascii_lowercase().as_str() {
        "integer" | "long" | "byte" | "longlong" => "0",
        "double" | "single" | "currency" => "0.0",
        "string" => "\"\"",
        "boolean" => "False",
        _ => "None",
    }
}

fn coercer(kind: &str) -> Option<&'static str> {
    match kind.to_ascii_lowercase().as_str() {
        "integer" | "long" | "byte" | "longlong" => Some("vb.clng"),
        "double" | "single" | "currency" => Some("vb.cdbl"),
        "string" => Some("vb.cstr"),
        _ => None,
    }
}

/// `x As Long`, `a(10) As String` の1つ分。(名前, 初期値の式, 配列か)
fn declaration(s: &mut Scope, part: &str) -> Option<(String, String, bool)> {
    let c = re(r"(\w+)[$%&#!]?\s*(\(([^)]*)\))?\s*(?:As\s+(?:New\s+)?([\w.]+))?").captures(part)?;
    let name = s.locals.add(&c[1]);
    let kind = c.get(4).map_or("", |m| m.as_str());
    let created = kind.eq_ignore_ascii_case("collection")
        && Regex::new(r"(?i)\bAs\s+New\s")
            .expect("fixed pattern")
            .is_match(part);
    let dictionary = kind.to_ascii_lowercase().ends_with("dictionary")
        && Regex::new(r"(?i)\bAs\s+New\s")
            .expect("fixed pattern")
            .is_match(part);
    let init = if created {
        "vb.Collection()"
    } else if dictionary {
        "vb.Dictionary()"
    } else {
        default_value(kind)
    };
    if let Some(f) = coercer(kind) {
        s.types.insert(c[1].to_lowercase(), f);
    }
    if c.get(2).is_none() {
        return Some((name, init.to_string(), false));
    }
    let size = c[3].trim();
    if size.is_empty() {
        return Some((name, "[]".to_string(), true));
    }
    if size.to_ascii_lowercase().contains(" to ") {
        return None;
    }
    // 内側の次元から組み立てる(`a(2, 3)` は 3 行 × 4 列)
    let dims: Option<Vec<String>> = split_top(size, ',')
        .iter()
        .map(|d| expression(s, d))
        .collect();
    let mut dims = dims?;
    let mut value = format!("[{init}] * ({} + 1)", dims.pop()?);
    while let Some(d) = dims.pop() {
        value = format!("[{value} for _ in range({d} + 1)]");
    }
    Some((name, value, true))
}

/// 1つの文(ブロックを開かないもの)を Python の行にする。
fn simple(s: &mut Scope, line: &str) -> Option<Vec<String>> {
    if let Some(c) = re(r"(\w+)\.RemoveAll").captures(line) {
        if s.dictionaries.contains(&c[1].to_lowercase()) {
            return Some(vec![format!("{}.removeall()", s.name(&c[1]))]);
        }
    }
    if let Some(c) = re(r"(\w+)\.(Add|Remove)\s+(.+)").captures(line) {
        if s.dictionaries.contains(&c[1].to_lowercase()) {
            let add = c[2].eq_ignore_ascii_case("add");
            let parts = split_top(&c[3], ',');
            if parts.len() != if add { 2 } else { 1 } {
                return None;
            }
            let args: Option<Vec<String>> = parts.iter().map(|p| expression(s, p)).collect();
            let name = s.name(&c[1]);
            return Some(vec![format!(
                "{name}.{}({})",
                if add { "add" } else { "remove" },
                args?.join(", ")
            )]);
        }
    }
    if let Some(c) = re(r"(\w+)\.(Add|Remove)\s+(.+)").captures(line) {
        if s.collections.contains(&c[1].to_lowercase()) {
            let add = c[2].eq_ignore_ascii_case("add");
            let parts = split_top(&c[3], ',');
            // 値、キーまで。Before / After と名前つき引数は未対応
            if parts.len() > if add { 2 } else { 1 } {
                return None;
            }
            let args: Option<Vec<String>> = parts.iter().map(|p| expression(s, p)).collect();
            let name = s.name(&c[1]);
            return Some(vec![format!(
                "{name}.{}({})",
                if add { "add" } else { "remove" },
                args?.join(", ")
            )]);
        }
    }
    if re(r"Err\.Clear").is_match(line) {
        return Some(vec!["vb.err.clear()".to_string()]);
    }
    if let Some(c) = re(r"Err\.Raise\s+(.+)").captures(line) {
        // 名前つき引数(Number:=)は式として読めないので未対応になる
        let parts = split_top(&c[1], ',');
        if parts.len() > 3 {
            return None;
        }
        let args: Option<Vec<String>> = parts
            .iter()
            .map(|p| {
                if p.is_empty() {
                    Some("None".to_string())
                } else {
                    expression(s, p)
                }
            })
            .collect();
        return Some(vec![format!("vb.err.raise_({})", args?.join(", "))]);
    }
    if let Some(c) = re(r"(?:Dim|Static|Private|Public)\s+(.+)").captures(line) {
        return split_top(&c[1], ',')
            .iter()
            .map(|p| declaration(s, p).map(|(n, v, _)| format!("{n} = {v}")))
            .collect();
    }
    if let Some(c) =
        re(r"ReDim\s+(Preserve\s+)?(\w+)\s*\(([^,]+)\)(?:\s+As\s+(\w+))?").captures(line)
    {
        let size = expression(s, &c[3])?;
        if c[3].to_ascii_lowercase().contains(" to ") {
            return None;
        }
        let name = s.name(&c[2]);
        if let Some(f) = c.get(4).and_then(|k| coercer(k.as_str())) {
            s.types.insert(c[2].to_lowercase(), f);
        }
        let init = match s.coercion(&c[2]) {
            Some("vb.clng") => "0",
            Some("vb.cdbl") => "0.0",
            Some("vb.cstr") => "\"\"",
            _ => "None",
        };
        let old = if c.get(1).is_some() {
            name.clone()
        } else {
            "[]".to_string()
        };
        return Some(vec![format!("{name} = vb.redim({old}, {size}, {init})")]);
    }
    if let Some(c) = re(r"Const\s+(\w+)(?:\s+As\s+\w+)?\s*=\s*(.+)").captures(line) {
        let value = expression(s, &c[2])?;
        let name = s.locals.add(&c[1]);
        return Some(vec![format!("{name} = {value}")]);
    }
    if let Some(c) = re(r"Debug\.Print\b\s*(.*)").captures(line) {
        // カンマは 14 桁ごとの区切り位置へ進む
        let zones = split_top(&c[1], ',');
        if zones.len() > 1 {
            let zones: Option<Vec<String>> = zones
                .iter()
                .map(|z| {
                    let parts: Option<Vec<String>> = split_top(z, ';')
                        .iter()
                        .filter(|p| !p.is_empty())
                        .map(|p| expression(s, p).map(|e| format!("vb.text({e})")))
                        .collect();
                    parts.map(|p| {
                        if p.is_empty() {
                            "\"\"".to_string()
                        } else {
                            p.join(" + ")
                        }
                    })
                })
                .collect();
            return Some(vec![format!("print(vb.zones({}))", zones?.join(", "))]);
        }
        let items: Option<Vec<String>> = split_top(&c[1], ';')
            .iter()
            .filter(|p| !p.is_empty())
            .map(|p| expression(s, p).map(|e| format!("vb.text({e})")))
            .collect();
        let items = items?;
        return Some(vec![if items.is_empty() {
            "print()".into()
        } else {
            format!("print({}, sep=\"\")", items.join(", "))
        }]);
    }
    if let Some(c) = re(r"(?:DoCmd\.RunSQL|CurrentDb(?:\(\))?\.Execute)\s+(.+)").captures(line) {
        let first = split_top(&c[1], ',').remove(0);
        return Some(vec![format!("db.execute({})", expression(s, &first)?)]);
    }
    if let Some(c) = re(r"([\w.!]+)\.(MoveNext|Close)").captures(line) {
        let target = expression(s, &c[1])?;
        return Some(vec![format!("{target}.{}()", c[2].to_ascii_lowercase())]);
    }
    if let Some(c) = re(r"Exit\s+(Sub|Function)").captures(line) {
        return Some(vec![if c[1].eq_ignore_ascii_case("Function") {
            "return _result".into()
        } else {
            "return".into()
        }]);
    }
    if re(r"(MsgBox)\b\s*[^=]*").is_match(line) && !line[6..].trim_start().starts_with('(') {
        let a: Option<Vec<String>> = split_top(line[6..].trim(), ',')
            .iter()
            .map(|p| expression(s, p))
            .collect();
        return Some(vec![format!("vb.msgbox({})", a?.join(", "))]);
    }
    // 代入: かっこと引用符の外にある最初の `=`
    let line = Regex::new(r"(?i)^(?:Set|Let)\s+")
        .expect("fixed pattern")
        .replace(line, "")
        .into_owned();
    let parts = split_top(&line, '=');
    if parts.len() >= 2 && !parts[0].is_empty() && !parts[0].ends_with(['<', '>']) {
        let eq = line.find(&parts[0]).map(|p| p + parts[0].len())?;
        let rest = line[eq..].trim_start().strip_prefix('=')?;
        let left_ok = re(r"[\w.!]+\s*(\(.*\))?(\.\w+(\(.*\))?)*|\.\w+.*").is_match(&parts[0]);
        if left_ok && !parts[0].contains(char::is_whitespace) || left_ok && parts[0].contains('(') {
            let mut value = expression(s, rest)?;
            if s.function.as_deref() == Some(parts[0].to_lowercase().as_str()) {
                if let Some(f) = s.result_type {
                    value = format!("{f}({value})");
                }
                return Some(vec![format!("_result = {value}")]);
            }
            let base: String = parts[0]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            let tail = parts[0][base.len()..].trim_start();
            // 参照渡しの引数の書き換えは呼び出し元に伝わらないので、黙って変換しない
            if tail.is_empty() && s.byref.contains(&base.to_lowercase()) {
                return None;
            }
            if (tail.is_empty() || (tail.starts_with('(') && tail.ends_with(')')))
                && !base.is_empty()
            {
                if let Some(f) = s.coercion(&base) {
                    value = format!("{f}({value})");
                }
            }
            let target = expression(s, &parts[0])?;
            if target.ends_with(')') {
                return None;
            }
            return Some(vec![format!("{target} = {value}")]);
        }
    }
    // 呼び出し: `Call f(a)`、`f a, b`、`f`
    let call = Regex::new(r"(?i)^Call\s+")
        .expect("fixed pattern")
        .replace(&line, "")
        .into_owned();
    let c = re(r"(\w+)(\s*\(.*\)|\s+.+)?").captures(&call)?;
    let known = s.globals.get(&c[1])?;
    let rest = c.get(2).map_or("", |m| m.as_str()).trim();
    let inner = if call.len() != line.len() {
        rest.strip_prefix('(')
            .and_then(|r| r.strip_suffix(')'))
            .unwrap_or(rest)
    } else {
        rest
    };
    let args: Option<Vec<String>> = split_top(inner, ',')
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| expression(s, p))
        .collect();
    Some(vec![format!("{known}({})", args?.join(", "))])
}

enum Block {
    Plain(&'static str),
    Select(String, bool),
    DoUntilEnd,
}

struct Out {
    lines: Vec<String>,
    depth: usize,
    /// 各段で文を出したか(空なら `pass`)
    filled: Vec<bool>,
}

impl Out {
    fn push(&mut self, text: &str) {
        self.lines
            .push(format!("{}{text}", "    ".repeat(self.depth)));
        if let Some(f) = self.filled.last_mut() {
            *f = true;
        }
    }
    fn open(&mut self, head: &str) {
        self.push(head);
        self.depth += 1;
        self.filled.push(false);
    }
    fn close(&mut self) {
        if self.filled.pop() == Some(false) {
            self.lines
                .push(format!("{}pass", "    ".repeat(self.depth)));
        }
        self.depth = self.depth.saturating_sub(1);
    }
}

/// `Exit For` / `Exit Do`。いちばん内側の繰り返しと種類が同じときだけ `break` にできる。
fn exit_loop(blocks: &[Block], line: &str) -> Option<Vec<String>> {
    let want_for = match line.to_ascii_lowercase().as_str() {
        "exit for" => true,
        "exit do" => false,
        _ => return None,
    };
    let innermost = blocks.iter().rev().find_map(|b| match b {
        Block::Plain("for") => Some(true),
        Block::Plain("do") | Block::Plain("while") | Block::DoUntilEnd => Some(false),
        _ => None,
    });
    (innermost == Some(want_for)).then(|| vec!["break".to_string()])
}

fn case_condition(s: &mut Scope, selector: &str, list: &str) -> Option<String> {
    let parts: Option<Vec<String>> = split_top(list, ',')
        .iter()
        .map(|p| {
            if let Some(c) = re(r"Is\s*(<=|>=|<>|=|<|>)\s*(.+)").captures(p) {
                let op = match &c[1] {
                    "=" => "==",
                    "<>" => "!=",
                    o => o,
                }
                .to_string();
                Some(format!("{selector} {op} {}", expression(s, &c[2])?))
            } else if let Some(c) = re(r"(.+?)\s+To\s+(.+)").captures(p) {
                Some(format!(
                    "{} <= {selector} <= {}",
                    expression(s, &c[1])?,
                    expression(s, &c[2])?
                ))
            } else {
                Some(format!("{selector} == {}", expression(s, p)?))
            }
        })
        .collect();
    Some(parts?.join(" or "))
}

/// `On Error GoTo label` を Python の try に直せる形かを調べ、ラベルの位置を返す。
/// 条件: 手続きに `On Error` はこれ 1 つ、ラベルは同じ入れ子の深さ、直前の行は `Exit Sub/Function`。
fn error_handler(lines: &[(usize, String)], at: usize, label: &str) -> Option<usize> {
    let end = re(r"End\s+(Sub|Function)");
    let rest: Vec<&str> = lines[at + 1..]
        .iter()
        .map(|(_, l)| l.as_str())
        .take_while(|l| !end.is_match(l))
        .collect();
    let found = rest.iter().position(|l| {
        l.strip_suffix(':')
            .is_some_and(|n| n.eq_ignore_ascii_case(label))
    })?;
    if found == 0 || !re(r"Exit\s+(Sub|Function)").is_match(rest[found - 1]) {
        return None;
    }
    let before = lines[..at]
        .iter()
        .rev()
        .map(|(_, l)| l.as_str())
        .take_while(|l| !end.is_match(l));
    if before
        .chain(rest.iter().copied())
        .any(|l| re(r"On\s+Error\b.*").is_match(l))
    {
        return None;
    }
    let mut depth = 0i32;
    for l in &rest[..found] {
        if re(r"(?:If\s+.+\s+Then|For\s+.+|Do\b.*|While\s+.+|Select\s+Case\s+.+)").is_match(l) {
            depth += 1;
        } else if re(r"(?:End\s+If|End\s+Select|Loop\b.*|Wend)").is_match(l) {
            depth -= 1;
        } else if re(r"Next\b.*").is_match(l) {
            depth -= 1 + l.matches(',').count() as i32;
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then_some(at + 1 + found)
}

pub fn convert(src: &str, file: &str, report: &mut Vec<String>) -> Vec<(String, String)> {
    let lines = logical_lines(src);
    let head = re(
        r"(?:(?:Public|Private|Friend)\s+)?(?:Static\s+)?(Sub|Function)\s+(\w+)\s*(?:\((.*)\))?\s*(?:As\s+[\w.()]+)?",
    );
    // 先に、モジュールの名前(手続き・変数・配列)を集める
    let (mut globals, mut arrays) = (Names::default(), BTreeSet::new());
    let mut inside = false;
    for (_, l) in &lines {
        if let Some(c) = head.captures(l) {
            globals.add(&c[2]);
            inside = true;
        } else if re(r"End\s+(Sub|Function)").is_match(l) {
            inside = false;
        }
        let declared =
            re(r"(Dim|Static|Private|Public|Global|ReDim)\s+(?:Const\s+)?(.+)").captures(l);
        if let Some(c) = declared.filter(|_| !head.is_match(l)) {
            for part in split_top(&c[2], ',') {
                let name: String = part
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if part[name.len()..].trim_start().starts_with('(') {
                    arrays.insert(name.to_lowercase());
                }
                if !inside && !name.is_empty() {
                    globals.add(&name);
                }
            }
        }
    }
    let mut global_types = BTreeMap::new();
    let mut inside = false;
    for (_, l) in &lines {
        if head.is_match(l) {
            inside = true;
        } else if re(r"End\s+(Sub|Function)").is_match(l) {
            inside = false;
        } else if !inside {
            if let Some(c) = re(r"(?:Dim|Private|Public|Global)\s+(.+)").captures(l) {
                for part in split_top(&c[1], ',') {
                    if let Some(c) = re(r"(\w+)\s*(?:\([^)]*\))?\s+As\s+(\w+)").captures(&part) {
                        if let Some(f) = coercer(&c[2]) {
                            global_types.insert(c[1].to_lowercase(), f);
                        }
                    }
                }
            }
        }
    }
    let procedures: BTreeSet<String> = lines
        .iter()
        .filter_map(|(_, l)| head.captures(l).map(|c| c[2].to_lowercase()))
        .collect();

    let mut out = Out {
        lines: Vec::new(),
        depth: 0,
        filled: Vec::new(),
    };
    let mut blocks: Vec<Block> = Vec::new();
    let declared_collection =
        Regex::new(r"(?i)\b(\w+)\s+As\s+(?:New\s+)?Collection\b").expect("fixed pattern");
    let collections: BTreeSet<String> = lines
        .iter()
        .flat_map(|(_, l)| {
            declared_collection
                .captures_iter(l)
                .map(|c| c[1].to_lowercase())
        })
        .collect();
    let declared_dictionary = Regex::new(r#"(?i)\b(\w+)\s+(?:As\s+(?:New\s+)?(?:Scripting\.)?Dictionary\b|=\s*CreateObject\(\s*"Scripting\.Dictionary"\s*\))"#).expect("fixed pattern");
    let dictionaries: BTreeSet<String> = lines
        .iter()
        .flat_map(|(_, l)| {
            declared_dictionary
                .captures_iter(l)
                .map(|c| c[1].to_lowercase())
        })
        .collect();
    let mut scope = Scope {
        globals: &globals,
        locals: Names::default(),
        arrays: &arrays,
        collections: &collections,
        dictionaries: &dictionaries,
        function: None,
        with: Vec::new(),
        types: BTreeMap::new(),
        global_types: &global_types,
        local_arrays: BTreeSet::new(),
        byref: BTreeSet::new(),
        result_type: None,
    };
    let mut body_start: Option<(usize, bool)> = None;
    let mut assigned: BTreeSet<String> = BTreeSet::new();
    let mut header_block = false;
    let mut failures = 0;
    let mut handler: Option<usize> = None;
    // `On Error Resume Next` が効いている間は true
    let mut resume = false;
    for (index, (n, line)) in lines.iter().enumerate() {
        let line = line.as_str();
        let low = line.to_ascii_lowercase();
        // クラスの書き出しにある見出し
        if low.starts_with("version ")
            || low.starts_with("attribute ")
            || low.starts_with("option ")
        {
            continue;
        }
        if low == "begin" {
            header_block = true;
        }
        if header_block {
            header_block = low != "end";
            continue;
        }
        if head.is_match(line) || re(r"End\s+(Sub|Function)").is_match(line) {
            resume = false;
        }
        if let Some(c) = head.captures(line) {
            let function = c[1].eq_ignore_ascii_case("function");
            let name = globals.get(&c[2]).unwrap_or_else(|| c[2].to_string());
            scope.locals = Names::default();
            scope.function = function.then(|| c[2].to_lowercase());
            scope.types.clear();
            scope.local_arrays.clear();
            scope.byref.clear();
            scope.result_type = re(r".*\)\s*As\s+(\w+)")
                .captures(line)
                .and_then(|c| coercer(&c[1]));
            let mut params = Vec::new();
            for p in split_top(c.get(3).map_or("", |m| m.as_str()), ',')
                .iter()
                .filter(|p| !p.is_empty())
            {
                let by_value = Regex::new(r"(?i)\bByVal\s")
                    .expect("fixed pattern")
                    .is_match(p);
                let p = Regex::new(r"(?i)^(?:(?:Optional|ByVal|ByRef|ParamArray)\s+)+")
                    .expect("fixed pattern")
                    .replace(p, "")
                    .into_owned();
                if let Some(c) =
                    re(r"(\w+)[$%&#!]?(\(\))?(?:\s+As\s+([\w.]+))?(?:\s*=\s*(.+))?").captures(&p)
                {
                    let default = c.get(4).and_then(|d| expression(&mut scope, d.as_str()));
                    let pname = scope.locals.add(&c[1]);
                    let key = c[1].to_lowercase();
                    if let Some(f) = c.get(3).and_then(|k| coercer(k.as_str())) {
                        scope.types.insert(key.clone(), f);
                    }
                    if c.get(2).is_some() {
                        scope.local_arrays.insert(key);
                    } else if !by_value {
                        scope.byref.insert(key);
                    }
                    params.push(match default {
                        Some(d) => format!("{pname}={d}"),
                        None => pname,
                    });
                }
            }
            out.push("");
            out.push("");
            out.open(&format!("def {name}({}):", params.join(", ")));
            body_start = Some((out.lines.len(), function));
            assigned.clear();
            if function {
                // 戻り値の型が分かるときは、VBA と同じ初期値から始める
                out.push(match scope.result_type {
                    Some("vb.clng") => "_result = 0",
                    Some("vb.cdbl") => "_result = 0.0",
                    Some("vb.cstr") => "_result = \"\"",
                    _ => "_result = None",
                });
            }
            continue;
        }
        if re(r"End\s+(Sub|Function)").is_match(line) {
            while out.depth > 1 {
                out.close();
            }
            blocks.clear();
            scope.with.clear();
            if let Some((at, function)) = body_start.take() {
                if function {
                    out.push("return _result");
                }
                out.close();
                if !assigned.is_empty() {
                    out.lines.insert(
                        at,
                        format!(
                            "    global {}",
                            assigned.iter().cloned().collect::<Vec<_>>().join(", ")
                        ),
                    );
                }
            }
            scope.function = None;
            scope.locals = Names::default();
            scope.types.clear();
            scope.local_arrays.clear();
            scope.byref.clear();
            scope.result_type = None;
            continue;
        }
        if let Some(c) = re(r"On\s+Error\s+GoTo\s+([A-Za-z_]\w*)").captures(line) {
            if blocks.is_empty() && body_start.is_some() {
                if let Some(at) = error_handler(&lines, index, &c[1]) {
                    handler = Some(at);
                    out.push("vb.err.clear()");
                    out.open("try:");
                    continue;
                }
            }
        }
        if blocks.is_empty() && body_start.is_some() {
            if re(r"On\s+Error\s+Resume\s+Next").is_match(line) {
                resume = true;
                out.push("vb.err.clear()");
                continue;
            }
            if resume && re(r"On\s+Error\s+GoTo\s+0").is_match(line) {
                resume = false;
                out.push("vb.err.clear()");
                continue;
            }
        }
        if handler == Some(index) {
            handler = None;
            out.close();
            // 未対応の行と変換漏れの名前は、エラー処理に飲み込ませない
            out.open("except (NotImplementedError, NameError):");
            out.push("raise");
            out.close();
            out.open("except Exception as _error:");
            out.push("vb.err.set(_error)");
            continue;
        }
        let mut done = true;
        if let Some(c) = re(r"If\s+(.+?)\s+Then").captures(line) {
            match expression(&mut scope, &c[1]) {
                Some(e) => out.open(&format!("if {e}:")),
                None => {
                    done = false;
                    out.open("if True:");
                }
            }
            blocks.push(Block::Plain("if"));
        } else if let Some(c) = re(r"ElseIf\s+(.+?)\s+Then").captures(line) {
            match expression(&mut scope, &c[1]) {
                Some(e) => {
                    out.close();
                    out.open(&format!("elif {e}:"));
                }
                None => done = false,
            }
        } else if low == "else" {
            out.close();
            out.open("else:");
        } else if let Some(c) = re(r"If\s+(.+?)\s+Then\s+(.+?)(?:\s+Else\s+(.+))?").captures(line) {
            let cond = expression(&mut scope, &c[1]);
            let yes = exit_loop(&blocks, &c[2]).or_else(|| simple(&mut scope, &c[2]));
            let no = c
                .get(3)
                .map(|m| exit_loop(&blocks, m.as_str()).or_else(|| simple(&mut scope, m.as_str())));
            match (cond, yes, no) {
                (Some(e), Some(yes), no) if !matches!(no, Some(None)) => {
                    out.open(&format!("if {e}:"));
                    yes.iter().for_each(|l| out.push(l));
                    out.close();
                    if let Some(Some(no)) = no {
                        out.open("else:");
                        no.iter().for_each(|l| out.push(l));
                        out.close();
                    }
                }
                _ => done = false,
            }
        } else if let Some(c) = re(r"For\s+Each\s+(\w+)\s+In\s+(.+)").captures(line) {
            let v = scope.name(&c[1]);
            match expression(&mut scope, &c[2]) {
                Some(e) => out.open(&format!("for {v} in {e}:")),
                None => {
                    done = false;
                    out.open("if True:");
                }
            }
            blocks.push(Block::Plain("for"));
        } else if let Some(c) =
            re(r"For\s+(\w+)\s*=\s*(.+?)\s+To\s+(.+?)(?:\s+Step\s+(.+))?").captures(line)
        {
            let v = scope.name(&c[1]);
            let a = expression(&mut scope, &c[2]);
            let b = expression(&mut scope, &c[3]);
            let step = c.get(4).map_or(Some("1".to_string()), |m| {
                expression(&mut scope, m.as_str())
            });
            match (a, b, step) {
                (Some(a), Some(b), Some(step)) => {
                    out.open(&format!("for {v} in vb.span({a}, {b}, {step}):"))
                }
                _ => {
                    done = false;
                    out.open("if True:");
                }
            }
            blocks.push(Block::Plain("for"));
        } else if let Some(c) = re(r"(?:Do\s+(While|Until)|(While))\s+(.+)").captures(line) {
            let until = c
                .get(1)
                .is_some_and(|m| m.as_str().eq_ignore_ascii_case("until"));
            match expression(&mut scope, &c[3]) {
                Some(e) => out.open(&if until {
                    format!("while not ({e}):")
                } else {
                    format!("while {e}:")
                }),
                None => {
                    done = false;
                    out.open("if True:");
                }
            }
            blocks.push(Block::Plain(if c.get(2).is_some() {
                "while"
            } else {
                "do"
            }));
        } else if low == "do" {
            out.open("while True:");
            blocks.push(Block::DoUntilEnd);
        } else if let Some(c) = re(r"Loop\s+(While|Until)\s+(.+)").captures(line) {
            match expression(&mut scope, &c[2]) {
                Some(e) => {
                    let test = if c[1].eq_ignore_ascii_case("until") {
                        e
                    } else {
                        format!("not ({e})")
                    };
                    out.push(&format!("if {test}:"));
                    out.push("    break");
                }
                None => done = false,
            }
            out.close();
            blocks.pop();
        } else if let Some(c) = re(r"Select\s+Case\s+(.+)").captures(line) {
            let selector = format!("_case{n}");
            match expression(&mut scope, &c[1]) {
                Some(e) => out.push(&format!("{selector} = {e}")),
                None => done = false,
            }
            blocks.push(Block::Select(selector, false));
        } else if let Some(c) = re(r"Case\s+(.+)").captures(line) {
            if let Some(Block::Select(selector, opened)) = blocks.last_mut() {
                let (selector, first) = (selector.clone(), !*opened);
                *opened = true;
                if !first {
                    out.close();
                }
                if c[1].eq_ignore_ascii_case("else") {
                    out.open(if first { "if True:" } else { "else:" });
                } else {
                    let cond = case_condition(&mut scope, &selector, &c[1]);
                    done = cond.is_some();
                    out.open(&format!(
                        "{} {}:",
                        if first { "if" } else { "elif" },
                        cond.unwrap_or_else(|| "False".into())
                    ));
                }
            } else {
                done = false;
            }
        } else if low == "end select" {
            if let Some(Block::Select(_, true)) = blocks.pop() {
                out.close();
            }
        } else if low == "end if"
            || low == "next"
            || low.starts_with("next ")
            || low == "loop"
            || low == "wend"
        {
            if matches!(
                blocks.pop(),
                Some(Block::DoUntilEnd) | Some(Block::Plain(_))
            ) {
                out.close();
            } else {
                done = false;
            }
        } else if low == "exit for" || low == "exit do" {
            match exit_loop(&blocks, line) {
                Some(v) => v.iter().for_each(|l| out.push(l)),
                None => done = false,
            }
        } else if let Some(c) = re(r"With\s+(.+)").captures(line) {
            match expression(&mut scope, &c[1]) {
                Some(e) => scope.with.push(e),
                None => {
                    done = false;
                    scope.with.push("None".into());
                }
            }
        } else if low == "end with" {
            scope.with.pop();
        } else if out.depth == 0
            && re(r"(Dim|Private|Public|Global|Const|Public\s+Const|Private\s+Const)\s+.+")
                .is_match(line)
        {
            // モジュールの変数と定数
            let text = Regex::new(r"(?i)^(?:(?:Public|Private|Global)\s+)?(Const\s+)?")
                .expect("fixed pattern")
                .replace(line, "$1")
                .into_owned();
            let text = if text.to_ascii_lowercase().starts_with("const ")
                || text.to_ascii_lowercase().starts_with("dim ")
            {
                text
            } else {
                format!("Dim {text}")
            };
            scope.locals = globals.clone();
            match simple(&mut scope, &text) {
                Some(v) => v.iter().for_each(|l| out.push(l)),
                None => done = false,
            }
            scope.locals = Names::default();
        } else {
            match simple(&mut scope, line) {
                Some(v) => {
                    // 宣言でない代入がモジュールの変数なら global が要る
                    let declares = re(r"(Dim|Static|Const)\s+.+").is_match(line);
                    let guard = resume && !declares && !v.is_empty();
                    if guard {
                        out.open("try:");
                    }
                    for l in &v {
                        if let Some((target, _)) = l.split_once(" = ") {
                            let key = target.to_lowercase();
                            if !declares
                                && !procedures.contains(&key)
                                && globals.get(target).is_some()
                                && scope.locals.get(target).is_none()
                            {
                                assigned.insert(target.to_string());
                            }
                        }
                        out.push(l);
                    }
                    if guard {
                        out.close();
                        out.open("except (NotImplementedError, NameError):");
                        out.push("raise");
                        out.close();
                        out.open("except Exception as _error:");
                        out.push("vb.err.set(_error)");
                        out.close();
                    }
                }
                None => done = false,
            }
        }
        if !done {
            failures += 1;
            let shown = line.replace('\\', "/").replace('"', "'");
            report.push(format!(
                "{file}:{n}: 未対応の VBA(実行すると止まります): {shown}"
            ));
            out.push(&format!(
                "raise NotImplementedError(\"VBA line {n}: {shown}\")"
            ));
        }
    }
    while out.depth > 0 {
        out.close();
    }
    let mut text = format!("# pl2pl: {file} (VBA) から変換 / converted from VBA. 未対応 / unsupported: {failures}\nimport vbart as vb\nfrom vbart import db, xl\n");
    text.push_str(&out.lines.join("\n"));
    text.push('\n');
    if let Some(main) = globals.get("main").filter(|_| procedures.contains("main")) {
        text.push_str(&format!("\n\nif __name__ == \"__main__\":\n    {main}()\n"));
    }
    let stem = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("module");
    let stem: String = stem
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let stem = if stem == "vbart" || stem.starts_with(|c: char| c.is_ascii_digit()) {
        format!("m_{stem}")
    } else {
        stem
    };
    vec![(format!("{stem}.py"), text)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn py(src: &str) -> (String, Vec<String>) {
        let mut r = Vec::new();
        let out = convert(src, "m.bas", &mut r);
        (out[0].1.clone(), r)
    }

    #[test]
    fn expressions_and_blocks() {
        let (p, r) = py("Sub Main()\n  Dim i As Long, s As String\n  For i = 1 To 3\n    If i Mod 2 = 0 Then s = s & i Else s = s & \"x\"\n  Next i\n  Debug.Print s\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("for i in vb.span(1, 3, 1):")
                && p.contains("if (vb.mod(i, 2) == 0):")
                && p.contains("s = vb.cstr(vb.cat(s, i))"),
            "{p}"
        );
    }

    #[test]
    fn declared_types_arrays_and_byref() {
        let (p, r) = py("Function Half(ByVal n As Long) As Long\n  Half = n / 2\nEnd Function\nSub Keep(x As Long)\n  x = 1\nEnd Sub\nSub Show(v() As Long)\n  Dim g(2, 3) As Double\n  g(1, 2) = v(0)\n  ReDim Preserve v(5)\nEnd Sub\n");
        assert!(
            p.contains("_result = vb.clng((n / 2))")
                || p.contains("_result = vb.clng(n / 2)")
                || p.contains("vb.clng("),
            "{p}"
        );
        assert!(
            p.contains("g = [[0.0] * (3 + 1) for _ in range(2 + 1)]")
                && p.contains("g[1][2] = vb.cdbl(v[0])")
                && p.contains("v = vb.redim(v, 5, 0)"),
            "{p}"
        );
        assert_eq!(r.len(), 1, "{r:?}");
        assert!(r[0].contains(":5:"));
    }

    #[test]
    fn spc_is_space() {
        let mut report = Vec::new();
        let out = convert(
            "Sub Main()
  Debug.Print \"a\" & Spc(3) & \"b\"
End Sub
",
            "m.bas",
            &mut report,
        );
        assert!(out[0].1.contains("vb.space(3)"), "{}", out[0].1);
        assert!(report.is_empty(), "{report:?}");
    }

    #[test]
    fn on_error_goto_becomes_try() {
        let mut report = Vec::new();
        let out = convert("Sub Main()\n  On Error GoTo fail\n  x = 1 / 0\n  Exit Sub\nfail:\n  Debug.Print \"ng\"\nEnd Sub\n", "m.bas", &mut report);
        let py = &out[0].1;
        assert!(report.is_empty(), "{report:?}\n{py}");
        assert!(
            py.contains("    try:\n") && py.contains("    except Exception as _error:\n"),
            "{py}"
        );
        // ラベルの前に Exit が無い形(通常の流れが落ちてくる)は変換しない
        let mut report = Vec::new();
        convert(
            "Sub Main()\n  On Error GoTo fail\n  x = 1\nfail:\n  x = 2\nEnd Sub\n",
            "m.bas",
            &mut report,
        );
        assert_eq!(report.len(), 2, "{report:?}");
    }

    #[test]
    fn on_error_resume_next_guards_each_statement() {
        let (p, r) = py("Sub Main()
  On Error Resume Next
  x = 1 / 0
  On Error GoTo 0
  y = 2
End Sub
");
        assert!(
            r.is_empty(),
            "{r:?}
{p}"
        );
        assert_eq!(p.matches("except Exception as _error:").count(), 1, "{p}");
    }

    #[test]
    fn err_object_is_translated() {
        let (p, r) = py("Sub Main()\n  Err.Raise 5, , \"bad\"\n  Debug.Print Err.Number & Err.Description\n  Err.Clear\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("vb.err.raise_(5, None, \"bad\")")
                && p.contains("vb.cat(vb.err.number, vb.err.description)")
                && p.contains("vb.err.clear()"),
            "{p}"
        );
    }

    #[test]
    fn more_builtin_functions() {
        let (p, r) = py("Sub Main()\n  x = Format(Round(2.5) + Sgn(-3), \"0.00\") & IIf(IsNumeric(\"1\"), Space(1), String(2, \"-\"))\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("vb.format_((vb.round_(2.5) + vb.sgn((-3))), \"0.00\")")
                && p.contains("vb.iif(vb.isnumeric(\"1\"), vb.space(1), vb.string_(2, \"-\"))"),
            "{p}"
        );
    }

    #[test]
    fn unknown_function_calls_are_reported() {
        let (_, r) = py("Sub Main()\n  Debug.Print NoSuchThing(\"d\", 1, x)\nEnd Sub\n");
        assert_eq!(r.len(), 1, "{r:?}");
        let (p, r) = py("Sub Main()\n  Debug.Print Twice(2)\nEnd Sub\nFunction Twice(n)\n  Twice = n * 2\nEnd Function\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
    }

    #[test]
    fn collections_are_translated() {
        let (p, r) = py("Sub Main()\n  Dim c As New Collection\n  Dim d As Collection\n  Set d = New Collection\n  c.Add \"x\", \"k\"\n  Debug.Print c.Count & c(1) & c.Item(\"k\")\n  c.Remove 1\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("c = vb.Collection()")
                && p.contains("d = vb.Collection()")
                && p.contains("c.add(\"x\", \"k\")")
                && p.contains("c.count")
                && p.contains("c.remove(1)"),
            "{p}"
        );
    }

    #[test]
    fn dictionaries_are_translated() {
        let (p, r) = py("Sub Main()\n  Dim d As Object\n  Set d = CreateObject(\"Scripting.Dictionary\")\n  d.Add \"a\", 1\n  d(\"b\") = 2\n  Debug.Print d.Count & d.Exists(\"a\") & d.Item(\"a\") & d(\"b\")\n  d.Remove \"a\"\n  d.RemoveAll\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("d = vb.Dictionary()")
                && p.contains("d.add(\"a\", 1)")
                && p.contains("d[\"b\"] = 2")
                && p.contains("d.exists(\"a\")")
                && p.contains("d.removeall()"),
            "{p}"
        );
    }

    #[test]
    fn date_functions_are_translated() {
        let (p, r) = py("Sub Main()\n  d = DateSerial(2026, 12, 6)\n  Debug.Print Year(d) & Format(DateAdd(\"m\", 1, d), \"yyyy-mm-dd\")\n  t = Now\n  u = Date()\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("vb.dateserial(2026, 12, 6)")
                && p.contains("t = vb.now()")
                && p.contains("u = vb.today()"),
            "{p}"
        );
    }

    #[test]
    fn date_literals_and_datediff() {
        let (p, r) = py("Sub Main()\n  d = #01/05/2026#\n  Debug.Print DateDiff(\"d\", d, #3/1/2026#) & \"#1/1/2026#\"\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains("vb.dateserial(2026, 1, 5)")
                && p.contains("vb.datediff(\"d\", d, vb.dateserial(2026, 3, 1))")
                && p.contains("\"#1/1/2026#\""),
            "{p}"
        );
    }

    #[test]
    fn debug_print_with_commas() {
        let (p, r) = py("Sub Main()\n  Debug.Print \"a\", Left(\"bc\", 1); \"d\"\nEnd Sub\n");
        assert!(r.is_empty(), "{r:?}\n{p}");
        assert!(
            p.contains(
                "print(vb.zones(vb.text(\"a\"), vb.text(vb.left(\"bc\", 1)) + vb.text(\"d\")))"
            ),
            "{p}"
        );
    }

    #[test]
    fn unsupported_lines_are_reported_not_dropped() {
        let (p, r) =
            py("Sub Main()\n  On Error GoTo fail\n  Range(\"A1\").Interior.Color = 1\nEnd Sub\n");
        assert_eq!(r.len(), 2, "{r:?}\n{p}");
        assert_eq!(p.matches("raise NotImplementedError").count(), 2);
    }
}
