//! `pl2pl basic2rust`: 行番号つきの古い BASIC(N88-BASIC・MSX-BASIC などに共通する基本部分)を Rust へ書き換える最初の一歩。
//! 対応: 行番号、`:` で区切った複数文、REM / `'`、LET と代入、PRINT(`;` `,` と文字列・数式)、IF 条件 THEN 行番号|文 [ELSE 行番号|文]、
//! GOTO、GOSUB / RETURN、FOR / TO / STEP / NEXT、END / STOP、数値変数(倍精度)と文字列変数(`A$`)、
//! 関数 INT・ABS・SQR・SGN と MOD、`^`。
//! 未対応の文は黙って捨てず `// TODO(basic2rust): 元の文` として残し、レポートに載せる。
//! 数値の PRINT は N88 系に合わせる(正の数は前に空白 1 個、数の後ろにも空白 1 個、整数値は小数点なし)。
use std::collections::BTreeSet;

thread_local! {
    /// 機種(方言): n88 / fbasic / msx。機種固有の命令を報告に書き分ける。
    static DIALECT: std::cell::RefCell<String> = std::cell::RefCell::new("n88".into());
    /// DEF FN の定義: 名前 → (引数名, 本体のトークン)。使う所で引数をトークンごと差し込む。
    static DEFS: std::cell::RefCell<std::collections::HashMap<String, (Vec<String>, Vec<Tok>)>> = Default::default();
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(String),
    Str(String),
    Id(String),
    Op(String),
}

fn lex(s: &str) -> Vec<Tok> {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut v) = (0, vec![]);
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '"' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                j += 1;
            }
            v.push(Tok::Str(c[i + 1..j.min(c.len())].iter().collect()));
            i = j + 1;
        } else if ch.is_ascii_digit() || (ch == '.' && i + 1 < c.len() && c[i + 1].is_ascii_digit())
        {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_digit() || c[j] == '.') {
                j += 1;
            }
            v.push(Tok::Num(c[i..j].iter().collect()));
            i = j;
        } else if ch.is_ascii_alphabetic() {
            let mut j = i;
            while j < c.len() && (c[j].is_ascii_alphanumeric()) {
                j += 1;
            }
            if j < c.len() && (c[j] == '$' || c[j] == '%' || c[j] == '!' || c[j] == '#') {
                j += 1;
            }
            v.push(Tok::Id(
                c[i..j].iter().collect::<String>().to_ascii_uppercase(),
            ));
            i = j;
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if ["<>", "<=", ">="].contains(&two.as_str()) {
                v.push(Tok::Op(two));
                i += 2;
            } else {
                v.push(Tok::Op(ch.to_string()));
                i += 1;
            }
        }
    }
    v
}

fn var(name: &str, vars: &mut BTreeSet<String>) -> String {
    let base = name.trim_end_matches(['%', '!', '#']);
    let r = if let Some(b) = base.strip_suffix('$') {
        format!("s_{}", b.to_ascii_lowercase())
    } else {
        format!("v_{}", base.to_ascii_lowercase())
    };
    vars.insert(r.clone());
    r
}

/// 添字: 1 次元は i、2 次元は i * (2 次元目の大きさ) + j。3 次元以上は未対応。
fn index(a: &str, ixs: &[(String, bool, bool)]) -> Option<String> {
    match ixs {
        [i] => Some(format!("({}) as usize", tn(i))),
        [i, j] => Some(format!(
            "({}) as usize * d_{a} + ({}) as usize",
            tn(i),
            tn(j)
        )),
        _ => None,
    }
}

/// トークン列を括弧の外の `,` で分ける。
fn split_toks(t: &[Tok]) -> Vec<Vec<Tok>> {
    let (mut v, mut cur, mut d) = (vec![], vec![], 0);
    for tk in t {
        match tk {
            Tok::Op(o) if o == "(" => d += 1,
            Tok::Op(o) if o == ")" => d -= 1,
            Tok::Op(o) if o == "," && d == 0 => {
                v.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(tk.clone());
    }
    v.push(cur);
    v
}

fn arr(name: &str, vars: &mut BTreeSet<String>) -> String {
    let base = name.trim_end_matches(['%', '!', '#']);
    let r = if let Some(b) = base.strip_suffix('$') {
        format!("as_{}", b.to_ascii_lowercase())
    } else {
        format!("a_{}", base.to_ascii_lowercase())
    };
    vars.insert(r.clone());
    r
}

/// 式を Rust の式へ。戻り値は (Rust 式, 文字列型か)。比較は 1.0/0.0 ではなく bool のまま使う所(IF)向けに cond で切り替える。
struct P<'a> {
    t: &'a [Tok],
    i: usize,
    vars: &'a mut BTreeSet<String>,
}

impl<'a> P<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }
    fn op(&self, s: &str) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if o == s)
            || matches!(self.peek(), Some(Tok::Id(o)) if o == s)
    }
    // 結果は (式, is_str, is_bool)
    fn or(&mut self) -> Option<(String, bool, bool)> {
        let mut l = self.and()?;
        while self.op("OR") {
            self.i += 1;
            let r = self.and()?;
            l = (format!("({} || {})", tb(&l), tb(&r)), false, true);
        }
        Some(l)
    }
    fn and(&mut self) -> Option<(String, bool, bool)> {
        let mut l = self.cmp()?;
        while self.op("AND") {
            self.i += 1;
            let r = self.cmp()?;
            l = (format!("({} && {})", tb(&l), tb(&r)), false, true);
        }
        Some(l)
    }
    fn cmp(&mut self) -> Option<(String, bool, bool)> {
        let l = self.add()?;
        for (b, r) in [
            ("=", "=="),
            ("<>", "!="),
            ("<=", "<="),
            (">=", ">="),
            ("<", "<"),
            (">", ">"),
        ] {
            if self.op(b) {
                self.i += 1;
                let rr = self.add()?;
                return Some((format!("({} {} {})", l.0, r, rr.0), false, true));
            }
        }
        Some(l)
    }
    fn add(&mut self) -> Option<(String, bool, bool)> {
        let mut l = self.mul()?;
        while self.op("+") || self.op("-") {
            let o = if self.op("+") { "+" } else { "-" };
            self.i += 1;
            let r = self.mul()?;
            l = if l.1 {
                (
                    format!("format!(\"{{}}{{}}\", {}, {})", l.0, r.0),
                    true,
                    false,
                )
            } else {
                (format!("({} {} {})", tn(&l), o, tn(&r)), false, false)
            };
        }
        Some(l)
    }
    fn mul(&mut self) -> Option<(String, bool, bool)> {
        let mut l = self.pow()?;
        loop {
            let o = if self.op("*") {
                "*"
            } else if self.op("/") {
                "/"
            } else if self.op("MOD") {
                "%"
            } else if self.op("\\") {
                "\\"
            } else {
                break;
            };
            self.i += 1;
            let r = self.pow()?;
            l = match o {
                "%" => (
                    format!("(({}).trunc() % ({}).trunc())", tn(&l), tn(&r)),
                    false,
                    false,
                ),
                "\\" => (
                    format!("(({}).trunc() / ({}).trunc()).trunc()", tn(&l), tn(&r)),
                    false,
                    false,
                ),
                _ => (format!("({} {} {})", tn(&l), o, tn(&r)), false, false),
            };
        }
        Some(l)
    }
    fn pow(&mut self) -> Option<(String, bool, bool)> {
        let l = self.unary()?;
        if self.op("^") {
            self.i += 1;
            let r = self.pow()?;
            return Some((format!("({}).powf({})", tn(&l), tn(&r)), false, false));
        }
        Some(l)
    }
    fn unary(&mut self) -> Option<(String, bool, bool)> {
        if self.op("-") {
            self.i += 1;
            let r = self.unary()?;
            return Some((format!("(-{})", tn(&r)), false, false));
        }
        if self.op("NOT") {
            self.i += 1;
            let r = self.cmp()?;
            return Some((format!("(!{})", tb(&r)), false, true));
        }
        self.atom()
    }
    fn atom(&mut self) -> Option<(String, bool, bool)> {
        let t = self.peek()?.clone();
        self.i += 1;
        match t {
            Tok::Num(n) => Some((
                if n.contains('.') {
                    format!(
                        "{}f64",
                        if n.starts_with('.') {
                            format!("0{n}")
                        } else {
                            n
                        }
                    )
                } else {
                    format!("{n}.0f64")
                },
                false,
                false,
            )),
            Tok::Str(s) => Some((format!("String::from({:?})", s), true, false)),
            Tok::Op(o) if o == "(" => {
                let e = self.or()?;
                if !self.op(")") {
                    return None;
                }
                self.i += 1;
                Some((format!("({})", e.0), e.1, e.2))
            }
            Tok::Id(f)
                if [
                    "INT", "ABS", "SQR", "SGN", "FIX", "LEN", "STR$", "VAL", "CHR$", "ASC",
                ]
                .contains(&f.as_str()) =>
            {
                if !self.op("(") {
                    return None;
                }
                self.i += 1;
                let a = self.or()?;
                if !self.op(")") {
                    return None;
                }
                self.i += 1;
                let x = tn(&a);
                Some(match f.as_str() {
                    "INT" => (format!("({x}).floor()"), false, false),
                    "FIX" => (format!("({x}).trunc()"), false, false),
                    "ABS" => (format!("({x}).abs()"), false, false),
                    "SQR" => (format!("({x}).sqrt()"), false, false),
                    "SGN" => (format!("sgn({x})"), false, false),
                    "LEN" => (format!("({}.chars().count() as f64)", a.0), false, false),
                    "STR$" => (format!("str_num({x})"), true, false),
                    "VAL" => (
                        format!("({}.trim().parse::<f64>().unwrap_or(0.0))", a.0),
                        false,
                        false,
                    ),
                    "CHR$" => (
                        format!("(char::from_u32({x} as u32).unwrap_or(' ').to_string())"),
                        true,
                        false,
                    ),
                    _ => (
                        format!(
                            "({}.chars().next().map(|c| c as u32 as f64).unwrap_or(0.0))",
                            a.0
                        ),
                        false,
                        false,
                    ),
                })
            }
            Tok::Id(f) if f.starts_with("FN") && DEFS.with(|d| d.borrow().contains_key(&f)) => {
                let (params, body) = DEFS.with(|d| d.borrow()[&f].clone());
                let mut args: Vec<Vec<Tok>> = vec![];
                if self.op("(") {
                    self.i += 1;
                    let (mut cur, mut d) = (vec![], 0);
                    loop {
                        let t = self.peek()?.clone();
                        self.i += 1;
                        match &t {
                            Tok::Op(o) if o == "(" => d += 1,
                            Tok::Op(o) if o == ")" && d == 0 => {
                                args.push(std::mem::take(&mut cur));
                                break;
                            }
                            Tok::Op(o) if o == ")" => d -= 1,
                            Tok::Op(o) if o == "," && d == 0 => {
                                args.push(std::mem::take(&mut cur));
                                continue;
                            }
                            _ => {}
                        }
                        cur.push(t);
                    }
                }
                let mut t2 = vec![Tok::Op("(".into())];
                for tk in &body {
                    match tk {
                        Tok::Id(n) if params.contains(n) => {
                            let k = params.iter().position(|x| x == n).unwrap();
                            t2.push(Tok::Op("(".into()));
                            t2.extend(args.get(k).cloned().unwrap_or_default());
                            t2.push(Tok::Op(")".into()));
                        }
                        _ => t2.push(tk.clone()),
                    }
                }
                t2.push(Tok::Op(")".into()));
                let mut p = P {
                    t: &t2,
                    i: 0,
                    vars: self.vars,
                };
                p.or()
            }
            Tok::Id(v)
                if self.op("(")
                    && !["THEN", "ELSE", "TO", "STEP", "AND", "OR", "MOD", "NOT"]
                        .contains(&v.as_str()) =>
            {
                self.i += 1;
                let mut ixs = vec![self.or()?];
                while self.op(",") {
                    self.i += 1;
                    ixs.push(self.or()?);
                }
                if !self.op(")") {
                    return None;
                }
                self.i += 1;
                let st = v.contains('$');
                let a = arr(&v, self.vars);
                Some((
                    format!(
                        "{a}[{}]{}",
                        index(&a, &ixs)?,
                        if st { ".clone()" } else { "" }
                    ),
                    st,
                    false,
                ))
            }
            Tok::Id(v)
                if !["THEN", "ELSE", "TO", "STEP", "AND", "OR", "MOD", "NOT"]
                    .contains(&v.as_str()) =>
            {
                let s = v.contains('$');
                Some((
                    format!("{}.clone()", var(&v, self.vars))
                        .replace(".clone()", if s { ".clone()" } else { "" }),
                    s,
                    false,
                ))
            }
            _ => None,
        }
    }
}

fn tn(e: &(String, bool, bool)) -> String {
    if e.2 {
        format!("(if {} {{ -1.0 }} else {{ 0.0 }})", e.0)
    } else {
        e.0.clone()
    }
}
fn tb(e: &(String, bool, bool)) -> String {
    if e.2 {
        e.0.clone()
    } else {
        format!("({} != 0.0)", e.0)
    }
}

/// 式を全部読めたときだけ Some。
fn expr(t: &[Tok], vars: &mut BTreeSet<String>) -> Option<(String, bool, bool)> {
    let mut p = P { t, i: 0, vars };
    let e = p.or()?;
    if p.i == t.len() {
        Some(e)
    } else {
        None
    }
}

/// `:` で文を分ける(文字列の中は分けない)。
fn split_stmts(s: &str) -> Vec<String> {
    let (mut v, mut q, mut cur) = (vec![], false, String::new());
    for ch in s.chars() {
        if ch == '"' {
            q = !q;
        }
        if ch == ':' && !q {
            v.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    v.push(cur);
    v.into_iter()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// 括弧と文字列の外の `,` で分ける。
fn split_top(s: &str) -> Vec<String> {
    let (mut v, mut d, mut q, mut cur) = (vec![], 0i32, false, String::new());
    for ch in s.chars() {
        match ch {
            '"' => q = !q,
            '(' if !q => d += 1,
            ')' if !q => d -= 1,
            ',' if !q && d == 0 => {
                v.push(std::mem::take(&mut cur).trim().to_string());
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

struct Ctx<'a> {
    lines: &'a [(u32, usize)],
    next_line: usize,
    vars: BTreeSet<String>,
    rep: &'a mut Vec<String>,
    name: &'a str,
    ln: u32,
    pos: usize,
}

impl Ctx<'_> {
    fn target(&mut self, n: &str) -> Option<String> {
        let n: u32 = n.trim().parse().ok()?;
        match self.lines.iter().find(|x| x.0 == n).map(|x| x.1) {
            Some(p) => Some(format!("{{ pc = {p}; continue; }}")),
            None => {
                self.rep.push(format!(
                    "{}: {} 行: 存在しない行番号 {} / no such line",
                    self.name, self.ln, n
                ));
                Some("{ break; }".into())
            }
        }
    }
    fn todo(&mut self, s: &str) -> String {
        let kw = s
            .to_ascii_uppercase()
            .split(|c: char| !c.is_ascii_alphabetic())
            .next()
            .unwrap_or("")
            .to_string();
        let d = DIALECT.with(|d| d.borrow().clone());
        let kw2: String = s
            .to_ascii_uppercase()
            .split_whitespace()
            .take(2)
            .collect::<Vec<_>>()
            .join(" ");
        if model_specific(&d, &kw) || model_specific(&d, &kw2) {
            self.rep.push(format!(
                "{}: {} 行: 機種固有({d}) / model-specific ({d}): `{}`",
                self.name, self.ln, s
            ));
            return format!("// TODO(basic2rust, {d}): {s}");
        }
        self.rep.push(format!(
            "{}: {} 行: 未対応 / unsupported: `{}`",
            self.name, self.ln, s
        ));
        format!("// TODO(basic2rust): {s}")
    }
    fn stmt(&mut self, s: &str) -> String {
        let up = s.to_ascii_uppercase();
        let kw = up
            .split(|c: char| !c.is_ascii_alphabetic())
            .next()
            .unwrap_or("")
            .to_string();
        if kw == "REM" || s.starts_with('\'') {
            return format!("// {s}");
        }
        if kw == "END" || kw == "STOP" {
            return "break;".into();
        }
        if kw == "RETURN" {
            return "{ pc = match gosub.pop() { Some(r) => r, None => break }; continue; }".into();
        }
        if kw == "DATA" {
            return "// DATA".into();
        }
        if kw == "RESTORE" {
            return "dp = 0;".into();
        }
        if kw == "DEF" {
            // DEF FNA(X)=X*X
            let up2 = up.replacen("DEF", "", 1);
            let eq = up2.find('=');
            if let Some(eq) = eq {
                let head: Vec<Tok> = lex(&up2[..eq]);
                if let Some(Tok::Id(n)) = head.first() {
                    let params: Vec<String> = head
                        .iter()
                        .skip(1)
                        .filter_map(|t| {
                            if let Tok::Id(x) = t {
                                Some(x.clone())
                            } else {
                                None
                            }
                        })
                        .collect();
                    let body = lex(&s[3 + eq + 1..]);
                    DEFS.with(|d| d.borrow_mut().insert(n.clone(), (params, body)));
                    return format!("// {s}");
                }
            }
            return self.todo(s);
        }
        if kw == "DIM" {
            return self.dim(&s[3..]).unwrap_or_else(|| self.todo(s));
        }
        if kw == "INPUT" && !up.starts_with("INPUT$") && !up.starts_with("INPUT WAIT") {
            return self.input(&s[5..]).unwrap_or_else(|| self.todo(s));
        }
        if kw == "READ" {
            return self.read(&s[4..]).unwrap_or_else(|| self.todo(s));
        }
        if kw == "CLS" {
            return "{ print!(\"{}[2J[H\", out); out.clear(); }".into();
        }
        if kw == "LOCATE" {
            let a: Vec<String> = split_top(&s[6..]);
            if a.len() >= 2 {
                if let (Some(x), Some(y)) = (
                    expr(&lex(&a[0]), &mut self.vars),
                    expr(&lex(&a[1]), &mut self.vars),
                ) {
                    // BASIC は 0 始まり、ANSI は 1 始まり。
                    return format!("{{ print!(\"{{}}[{{}};{{}}H\", out, ({}) as i64 + 1, ({}) as i64 + 1); out.clear(); }}", tn(&y), tn(&x));
                }
            }
            return self.todo(s);
        }
        if kw == "SWAP" {
            // F-BASIC・N88 共通: SWAP A, B
            let a: Vec<&str> = s[4..].split(',').map(|x| x.trim()).collect();
            if a.len() == 2 {
                let (x, y) = (
                    var(&a[0].to_ascii_uppercase(), &mut self.vars),
                    var(&a[1].to_ascii_uppercase(), &mut self.vars),
                );
                return format!("std::mem::swap(&mut {x}, &mut {y});");
            }
        }
        if kw == "BEEP" {
            // 音は出さない(試験で音を鳴らさない決まり)。報告だけ残す。
            self.rep.push(format!(
                "{}: {} 行: BEEP は無視 / BEEP ignored",
                self.name, self.ln
            ));
            return "// BEEP".into();
        }
        if kw == "GOTO" {
            return self.target(&s[4..]).unwrap_or_else(|| self.todo(s));
        }
        if kw == "GOSUB" {
            let next = self.pos + 1;
            return match self.target(&s[5..]) {
                Some(t) => format!("gosub.push({next}); {t}"),
                None => self.todo(s),
            };
        }
        if kw == "PRINT" || s.starts_with('?') {
            let rest = s.strip_prefix('?').unwrap_or_else(|| &s[5..]);
            return self.print(rest).unwrap_or_else(|| self.todo(s));
        }
        if kw == "IF" {
            return self.ifs(s).unwrap_or_else(|| self.todo(s));
        }
        if kw == "FOR" {
            return self.fors(s).unwrap_or_else(|| self.todo(s));
        }
        if kw == "NEXT" {
            return "{ let f = match fors.last() { Some(f) => *f, None => break }; let v = __NEXTMATCH__; if (f.2 >= 0.0 && v <= f.1) || (f.2 < 0.0 && v >= f.1) { pc = f.3; continue; } fors.pop(); }".into();
        }
        let body = if kw == "LET" { s[3..].trim() } else { s };
        if let Some(eq) = body.find('=') {
            let (l, r) = (body[..eq].trim(), body[eq + 1..].trim());
            if let Some((name, st)) = self.lvalue(l) {
                if let Some(e) = expr(&lex(r), &mut self.vars) {
                    return if st {
                        format!("{name} = {};", e.0)
                    } else {
                        format!("{name} = {};", tn(&e))
                    };
                }
            }
        }
        self.todo(s)
    }
    /// 代入先(変数か配列要素)。戻り値は (Rust の左辺, 文字列か)。
    fn lvalue(&mut self, l: &str) -> Option<(String, bool)> {
        let t = lex(l);
        match t.as_slice() {
            [Tok::Id(v)] => Some((var(v, &mut self.vars), v.contains('$'))),
            [Tok::Id(v), Tok::Op(o), rest @ ..]
                if o == "(" && matches!(rest.last(), Some(Tok::Op(c)) if c == ")") =>
            {
                let mut ixs = vec![];
                for part in split_toks(&rest[..rest.len() - 1]) {
                    ixs.push(expr(&part, &mut self.vars)?);
                }
                let a = arr(v, &mut self.vars);
                Some((format!("{a}[{}]", index(&a, &ixs)?), v.contains('$')))
            }
            _ => None,
        }
    }
    /// INPUT ["文言";|,] 変数, ... : `;` なら文言の後に "? "、`,` なら付けない(N88 系)。1 行を `,` で分けて順に入れる。
    fn input(&mut self, rest: &str) -> Option<String> {
        let rest = rest.trim();
        let (prompt, vars) = if let Some(q) = rest.strip_prefix('"') {
            let e = q.find('"')? + 1;
            let p = &rest[1..e];
            let after = rest[e + 1..].trim_start();
            let q = if after.starts_with(';') { "? " } else { "" };
            (format!("{p}{q}"), after.get(1..)?.to_string())
        } else {
            ("? ".to_string(), rest.to_string())
        };
        let mut o = format!("{{ out.push_str({prompt:?}); print!(\"{{}}\", out); out.clear(); let _ = std::io::Write::flush(&mut std::io::stdout()); let mut line = String::new(); let _ = std::io::stdin().read_line(&mut line); let mut it = line.trim_end().split(','); ");
        for v in split_top(&vars) {
            let (lhs, st) = self.lvalue(&v)?;
            o += &if st {
                format!("{lhs} = it.next().unwrap_or(\"\").trim().trim_matches('\"').to_string(); ")
            } else {
                format!("{lhs} = it.next().unwrap_or(\"\").trim().parse().unwrap_or(0.0); ")
            };
        }
        o += "}";
        Some(o)
    }
    fn dim(&mut self, rest: &str) -> Option<String> {
        let mut o = String::new();
        for it in split_top(rest) {
            let t = lex(&it);
            match t.as_slice() {
                [Tok::Id(v), Tok::Op(l), r @ ..]
                    if l == "(" && matches!(r.last(), Some(Tok::Op(c)) if c == ")") =>
                {
                    let mut ns = vec![];
                    for part in split_toks(&r[..r.len() - 1]) {
                        ns.push(tn(&expr(&part, &mut self.vars)?));
                    }
                    let a = arr(v, &mut self.vars);
                    let init = if v.contains('$') {
                        "String::new()"
                    } else {
                        "0.0"
                    };
                    match ns.as_slice() {
                        [n] => o += &format!("{a} = vec![{init}; ({n}) as usize + 1]; "),
                        [n, m] => o += &format!("{a} = vec![{init}; (({n}) as usize + 1) * (({m}) as usize + 1)]; d_{a} = ({m}) as usize + 1; "),
                        _ => return None,
                    }
                }
                _ => return None,
            }
        }
        Some(o)
    }
    fn read(&mut self, rest: &str) -> Option<String> {
        let mut o = String::new();
        for it in split_top(rest) {
            let (lhs, st) = self.lvalue(&it)?;
            o += &if st {
                format!("{lhs} = data_s(&mut dp); ")
            } else {
                format!("{lhs} = data_n(&mut dp); ")
            };
        }
        Some(o)
    }
    fn print(&mut self, rest: &str) -> Option<String> {
        let t = lex(rest);
        let (mut parts, mut cur, mut newline) = (vec![], vec![], true);
        let mut d = 0;
        for tk in &t {
            match tk {
                Tok::Op(o) if o == "(" => d += 1,
                Tok::Op(o) if o == ")" => d -= 1,
                _ => {}
            }
            if d == 0 && matches!(tk, Tok::Op(o) if o == ";" || o == ",") {
                parts.push((std::mem::take(&mut cur), tk.clone()));
            } else {
                cur.push(tk.clone());
            }
        }
        if !cur.is_empty() {
            parts.push((cur, Tok::Op("".into())));
        } else if !parts.is_empty() {
            newline = false;
        }
        let mut out = String::from("{ ");
        for (p, sep) in parts {
            if !p.is_empty() {
                let e = expr(&p, &mut self.vars)?;
                if e.1 {
                    out += &format!("out.push_str(&{}); ", e.0)
                } else {
                    out += &format!("out.push_str(&prn_num({})); ", tn(&e))
                }
            }
            if sep == Tok::Op(",".into()) {
                out += "tab14(&mut out); ";
            }
        }
        if newline {
            out += "println!(\"{}\", out); out.clear(); ";
        } else {
            out += "";
        }
        out += "}";
        Some(out)
    }
    fn branch(&mut self, s: &str) -> Option<String> {
        let s = s.trim();
        if s.chars().all(|c| c.is_ascii_digit()) {
            return self.target(s);
        }
        let v: Vec<String> = split_stmts(s).iter().map(|x| self.stmt(x)).collect();
        Some(format!("{{ {} }}", v.join(" ")))
    }
    fn ifs(&mut self, s: &str) -> Option<String> {
        let up = s.to_ascii_uppercase();
        let th = up.find(" THEN").or_else(|| up.find("THEN"))?;
        let cond = expr(&lex(&s[2..th]), &mut self.vars)?;
        let after = &s[th + up[th..].find("THEN")? + 4..];
        let upa = after.to_ascii_uppercase();
        let (t, e) = match upa.find("ELSE") {
            Some(p) => (&after[..p], Some(&after[p + 4..])),
            None => (after, None),
        };
        let tb_ = self.branch(t)?;
        Some(match e {
            Some(e) => format!("if {} {} else {}", tb(&cond), tb_, self.branch(e)?),
            None => format!(
                "if {} {} else {{ pc = {}; continue; }}",
                tb(&cond),
                tb_,
                self.next_line
            ),
        })
    }
    fn fors(&mut self, s: &str) -> Option<String> {
        let up = s.to_ascii_uppercase();
        let eq = s.find('=')?;
        let to = up.find(" TO ")?;
        let v = s[3..eq].trim().to_ascii_uppercase();
        if v.contains('$') {
            return None;
        }
        let name = var(&v, &mut self.vars);
        let (lim, step) = match up.find(" STEP ") {
            Some(p) => (&s[to + 4..p], &s[p + 6..]),
            None => (&s[to + 4..], "1"),
        };
        let st = tn(&expr(&lex(&s[eq + 1..to]), &mut self.vars)?);
        let li = tn(&expr(&lex(lim), &mut self.vars)?);
        let sp = tn(&expr(&lex(step), &mut self.vars)?);
        // 文ごとに pc を振るので、FOR の本体は次の文から(同じ行の続きでもよい)。
        Some(format!(
            "{name} = {st}; fors.push((\"{name}\", {li}, {sp}, {}));",
            self.pos + 1
        ))
    }
}

/// 機種固有の命令(画面・音・入出力・機械語)。変換はせず「機種固有」と報告する。
/// 一覧は記憶と検索結果からの目安で、各マニュアルとの突き合わせは未確認。
fn model_specific(d: &str, kw: &str) -> bool {
    let common = [
        "SCREEN", "COLOR", "LINE", "PSET", "PRESET", "CIRCLE", "PAINT", "WIDTH", "CONSOLE", "PEEK",
        "POKE", "EXEC", "CALL", "OUT", "INP", "PLAY", "SOUND", "OPEN", "CLOSE", "LOAD", "SAVE",
        "DEFUSR", "USR", "KEY", "GET", "PUT",
    ];
    let own: &[&str] = match d {
        "fbasic" => &["SYMBOL", "CONNECT", "TERM", "MON", "INTERVAL", "MERGE"],
        // 日立 ベーシックマスター レベル3(MB-6890)の解説書(archive.org、一部のみ読了)で見た機種寄りの命令。
        // INPUT WAIT(時間制限つき入力)・TERM(端末モード)・PEN(ライトペン)・DSKINI(ディスク初期化)など。
        "hitachi" => &[
            "TERM",
            "MON",
            "EXEC",
            "PEN",
            "DSKINI",
            "FILES",
            "FIELD",
            "LSET",
            "RSET",
            "NAME",
            "DRAW",
            "INPUT WAIT",
        ],
        "msx" => &[
            "VPOKE", "VPEEK", "SPRITE", "BASE", "VDP", "STRIG", "STICK", "BSAVE", "BLOAD",
        ],
        _ => &[
            "DEF SEG", "MOUSE", "ROLL", "VIEW", "WINDOW", "BSAVE", "BLOAD",
        ],
    };
    common.contains(&kw) || own.contains(&kw)
}

pub fn convert_dialect(
    src: &str,
    name: &str,
    rep: &mut Vec<String>,
    dialect: &str,
) -> Vec<(String, String)> {
    DIALECT.with(|d| *d.borrow_mut() = dialect.to_ascii_lowercase());
    DEFS.with(|d| d.borrow_mut().clear());
    let mut lines: Vec<(u32, String)> = vec![];
    for l in src.lines() {
        let l = l.trim_end_matches('\r').trim();
        if l.is_empty() {
            continue;
        }
        let d: String = l.chars().take_while(|c| c.is_ascii_digit()).collect();
        match d.parse::<u32>() {
            Ok(n) => lines.push((n, spacify(l[d.len()..].trim()))),
            Err(_) => rep.push(format!(
                "{name}: 行番号がない行 / line without a number: `{l}`"
            )),
        }
    }
    lines.sort_by_key(|x| x.0);
    // 文ごとに pc を振る。IF の後ろは同じ行の残り全部が IF に属する(偽なら次の行へ)。
    let mut flat: Vec<(u32, String)> = vec![];
    let mut map: Vec<(u32, usize)> = vec![];
    for (n, body) in &lines {
        map.push((*n, flat.len()));
        let st = split_stmts(body);
        let mut k = 0;
        while k < st.len() {
            if st[k].to_ascii_uppercase().starts_with("IF") {
                flat.push((*n, st[k..].join(":")));
                break;
            }
            flat.push((*n, st[k].clone()));
            k += 1;
        }
        if st.is_empty() {
            flat.push((*n, "REM".into()));
        }
    }
    let mut data: Vec<String> = vec![];
    for (_, st) in &flat {
        if st.to_ascii_uppercase().starts_with("DATA") {
            for it in split_top(&st[4..]) {
                data.push(it.trim_matches('"').to_string());
            }
        }
    }
    let mut cx = Ctx {
        lines: &map,
        next_line: 0,
        vars: BTreeSet::new(),
        rep,
        name,
        ln: 0,
        pos: 0,
    };
    let mut arms = String::new();
    for (i, (n, stx)) in flat.iter().enumerate() {
        cx.ln = *n;
        cx.pos = i;
        cx.next_line = map
            .iter()
            .find(|x| x.0 > *n)
            .map(|x| x.1)
            .unwrap_or(flat.len());
        let st = cx.stmt(stx);
        arms += &format!(
            "            {i} => {{ // {n}
                {}
                pc = {};
            }}
",
            st,
            i + 1
        );
    }
    let nums_v: Vec<&String> = cx.vars.iter().filter(|v| v.starts_with("v_")).collect();
    let strs_v: Vec<&String> = cx.vars.iter().filter(|v| v.starts_with("s_")).collect();
    // 変数は loop の外で宣言するので、GOTO で行をまたいでも値は残る。NEXT は FOR の変数名で match して増やす。
    let mut decl = String::new();
    for v in &nums_v {
        decl += &format!("    let mut {v}: f64 = 0.0;\n");
    }
    for v in &strs_v {
        decl += &format!("    let mut {v}: String = String::new();\n");
    }
    // 配列は DIM が無くても添字 10 まで使える(BASIC の既定)。
    for v in cx.vars.iter().filter(|v| v.starts_with("a_")) {
        decl += &format!(
            "    let mut {v}: Vec<f64> = vec![0.0; 121];\n    let mut d_{v}: usize = 11;\n"
        );
    }
    for v in cx.vars.iter().filter(|v| v.starts_with("as_")) {
        decl += &format!("    let mut {v}: Vec<String> = vec![String::new(); 121];\n    let mut d_{v}: usize = 11;\n");
    }
    decl += "    let mut dp: usize = 0;\n";
    let data_lit: Vec<String> = data.iter().map(|d| format!("{d:?}")).collect();
    let mut nm = String::from("match f.0 { ");
    for v in &nums_v {
        nm += &format!("\"{v}\" => {{ {v} += f.2; {v} }} ");
    }
    nm += "_ => 0.0 }";
    let arms = arms.replace("__NEXTMATCH__", &nm);
    let code = format!(
        r#"// pl2pl basic2rust で変換。TODO(basic2rust) の行は手で直してください。
#![allow(unused_mut, unused_variables, unused_assignments, unused_parens, unused_macros, unreachable_code, dead_code, unused_braces)]

const DATA: &[&str] = &[{data}];

fn data_s(dp: &mut usize) -> String {{
    let v = DATA.get(*dp).copied().unwrap_or("");
    *dp += 1;
    v.to_string()
}}

fn data_n(dp: &mut usize) -> f64 {{
    data_s(dp).trim().parse().unwrap_or(0.0)
}}

fn str_num(x: f64) -> String {{
    if x == x.trunc() && x.abs() < 1e15 {{ format!("{{}}", x as i64) }} else {{ format!("{{}}", x) }}
}}

/// N88 系の PRINT: 正の数は前に空白、後ろにも空白。
fn prn_num(x: f64) -> String {{
    let s = str_num(x);
    if x >= 0.0 {{ format!(" {{}} ", s) }} else {{ format!("{{}} ", s) }}
}}

fn sgn(x: f64) -> f64 {{
    if x > 0.0 {{ 1.0 }} else if x < 0.0 {{ -1.0 }} else {{ 0.0 }}
}}

/// `,` は 14 桁ごとの区切りへ進める。
fn tab14(out: &mut String) {{
    let n = out.chars().count();
    let next = (n / 14 + 1) * 14;
    while out.chars().count() < next {{
        out.push(' ');
    }}
}}

fn main() {{
{decl}    let mut gosub: Vec<usize> = Vec::new();
    let mut fors: Vec<(&str, f64, f64, usize)> = Vec::new();
    let mut out = String::new();
    let mut pc: usize = 0;
    loop {{
        match pc {{
{arms}            _ => break,
        }}
    }}
    if !out.is_empty() {{
        println!("{{}}", out);
    }}
}}
"#,
        data = data_lit.join(", ")
    );
    let _ = (&nums_v, &strs_v);
    let stem = std::path::Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "out".into());
    vec![(format!("{stem}.rs"), code)]
}

/// 空白なしの書き方(`FORI=1TO3`)を、本物の BASIC と同じく予約語を左から最長一致で切り出して空白を入れる。
/// 文字列の中と REM・`'` の後ろは変えない。
fn spacify(s: &str) -> String {
    const KW: &[&str] = &[
        "RESTORE",
        "RETURN",
        "LOCATE",
        "SCREEN",
        "CIRCLE",
        "PRESET",
        "STRING$",
        "RIGHT$",
        "INKEY$",
        "PRINT",
        "GOSUB",
        "INPUT",
        "COLOR",
        "PAINT",
        "WIDTH",
        "LEFT$",
        "SOUND",
        "CLOSE",
        "WHILE",
        "RANDOMIZE",
        "GOTO",
        "THEN",
        "ELSE",
        "NEXT",
        "STEP",
        "STOP",
        "DATA",
        "READ",
        "SWAP",
        "BEEP",
        "MID$",
        "STR$",
        "CHR$",
        "LINE",
        "PSET",
        "PEEK",
        "POKE",
        "OPEN",
        "WEND",
        "FOR",
        "END",
        "LET",
        "DIM",
        "REM",
        "AND",
        "NOT",
        "MOD",
        "DEF",
        "INT",
        "FIX",
        "ABS",
        "SQR",
        "SGN",
        "LEN",
        "VAL",
        "ASC",
        "RND",
        "SIN",
        "COS",
        "TAN",
        "ATN",
        "EXP",
        "LOG",
        "TAB",
        "SPC",
        "CLS",
        "XOR",
        "INTERVAL",
        "CONNECT",
        "CONSOLE",
        "DEFUSR",
        "DSKINI",
        "SPRITE",
        "SYMBOL",
        "WINDOW",
        "VPOKE",
        "VPEEK",
        "BSAVE",
        "BLOAD",
        "STRIG",
        "STICK",
        "FIELD",
        "FILES",
        "MERGE",
        "MOUSE",
        "LSET",
        "RSET",
        "DRAW",
        "ROLL",
        "VIEW",
        "EXEC",
        "CALL",
        "PLAY",
        "LOAD",
        "SAVE",
        "TERM",
        "WAIT",
        "NAME",
        "BASE",
        "KEY",
        "GET",
        "PUT",
        "OUT",
        "INP",
        "USR",
        "MON",
        "PEN",
        "VDP",
        "SEG",
        "IF",
        "TO",
        "OR",
        "FN",
        "ON",
    ];
    let u: Vec<char> = s.chars().collect();
    let up: Vec<char> = s.to_ascii_uppercase().chars().collect();
    let (mut o, mut i, mut in_str) = (String::new(), 0usize, false);
    while i < u.len() {
        let c = u[i];
        if in_str {
            o.push(c);
            if c == '"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_str = true;
            o.push(c);
            i += 1;
            continue;
        }
        if c == '\'' {
            o.extend(&u[i..]);
            break;
        }
        let prev_ident =
            i > 0 && (up[i - 1].is_ascii_alphanumeric() || up[i - 1] == '$') && !o.ends_with(' ');
        let _ = prev_ident;
        if let Some(k) = KW
            .iter()
            .filter(|k| up[i..].starts_with(&k.chars().collect::<Vec<_>>()))
            .max_by_key(|k| k.len())
        {
            let n = k.chars().count();
            if !o.is_empty() && !o.ends_with(' ') && !o.ends_with('(') && !o.ends_with(',') {
                o.push(' ');
            }
            o.extend(&u[i..i + n]);
            i += n;
            if *k == "REM" {
                o.extend(&u[i..]);
                break;
            }
            if *k == "FN" {
                // FN の直後の関数名は 1 語として残す(FNSQ を FN SQ にしない)
                while i < u.len() && (u[i].is_ascii_alphanumeric() || u[i] == '$') {
                    o.push(u[i]);
                    i += 1;
                }
                continue;
            }
            if i < u.len() && u[i] != ' ' && u[i] != '(' && u[i] != '$' {
                o.push(' ');
            }
            continue;
        }
        o.push(c);
        i += 1;
    }
    o
}
