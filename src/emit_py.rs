//! `pl2pl c2py` / `rust2py`: `mini` の中間表現 `St` を Python 3 へ書き出す。
//! C / Rust の整数の割り算は 0 方向への切り捨てで Python の `//` と違うため、式を構文解析し、
//! 型を調べて `_idiv` / `_imod` に置き換える。読めないものは `raise NotImplementedError` にする
//! (黙って違う結果にはしない)。整数の桁あふれ(32/64 ビットの回り込み)は再現しない。
use crate::mini::{self, Part, St, Ty};
use std::collections::{BTreeSet, HashMap, HashSet};

// ---------------- 式 ----------------

#[derive(Debug)]
pub(crate) enum Ex {
    Atom(String, Ty),
    Name(String),
    Call(String, Vec<Ex>),
    Index(String, Vec<Ex>),
    Cast(Ty, Box<Ex>),
    Un(&'static str, Box<Ex>),
    Bin(&'static str, Box<Ex>, Box<Ex>),
}

/// C の優先順位(大きいほど強く結び付く)
const BIN: &[(&str, u8)] = &[
    ("||", 1),
    ("&&", 2),
    ("==", 6),
    ("!=", 6),
    ("<=", 7),
    (">=", 7),
    ("<<", 8),
    (">>", 8),
    ("|", 3),
    ("^", 4),
    ("&", 5),
    ("<", 7),
    (">", 7),
    ("+", 9),
    ("-", 9),
    ("*", 10),
    ("/", 10),
    ("%", 10),
];

fn lex(s: &str) -> Option<Vec<String>> {
    let c: Vec<char> = s.chars().collect();
    let (mut v, mut i) = (vec![], 0);
    while i < c.len() {
        let ch = c[i];
        let mut j = i + 1;
        if ch.is_whitespace() {
            i = j;
            continue;
        }
        if ch.is_ascii_alphanumeric() || ch == '_' {
            let num = ch.is_ascii_digit();
            while j < c.len()
                && (c[j].is_ascii_alphanumeric()
                    || c[j] == '_'
                    || (num && c[j] == '.')
                    || (num && "+-".contains(c[j]) && "eE".contains(c[j - 1])))
            {
                j += 1;
            }
        } else if ch == '"' {
            while j < c.len() && c[j] != '"' {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            if j >= c.len() {
                return None;
            }
            j += 1;
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            if ["||", "&&", "==", "!=", "<=", ">=", "<<", ">>", "++", "--"].contains(&two.as_str())
            {
                j = i + 2;
            } else if !"|^&<>+-*/%!~(),[]".contains(ch) {
                return None;
            }
        }
        v.push(c[i..j].iter().collect());
        i = j;
    }
    Some(v)
}

struct Parser {
    t: Vec<String>,
    i: usize,
}

impl Parser {
    fn peek(&self, k: usize) -> &str {
        self.t.get(self.i + k).map(String::as_str).unwrap_or("")
    }
    fn eat(&mut self, s: &str) -> Option<()> {
        (self.peek(0) == s).then(|| self.i += 1)
    }
    fn bin(&mut self, min: u8) -> Option<Ex> {
        let mut l = self.unary()?;
        while let Some(&(op, p)) = BIN.iter().find(|(o, _)| *o == self.peek(0)) {
            if p < min {
                break;
            }
            self.i += 1;
            l = Ex::Bin(op, Box::new(l), Box::new(self.bin(p + 1)?));
        }
        Some(l)
    }
    fn unary(&mut self) -> Option<Ex> {
        for op in ["!", "-", "+", "~"] {
            if self.eat(op).is_some() {
                return Some(Ex::Un(op, Box::new(self.unary()?)));
            }
        }
        if self.peek(0) == "(" {
            let long2 = self.peek(1) == "long" && self.peek(2) == "long";
            let close = if long2 { 3 } else { 2 };
            let ty = match self.peek(1) {
                "int" => Some(Ty::Int),
                "long" => Some(Ty::Long),
                "double" | "float" => Some(Ty::Double),
                _ => None,
            };
            if let Some(ty) = ty.filter(|_| self.peek(close) == ")") {
                self.i += close + 1;
                return Some(Ex::Cast(ty, Box::new(self.unary()?)));
            }
        }
        self.primary()
    }
    fn primary(&mut self) -> Option<Ex> {
        let t = self.t.get(self.i)?.clone();
        self.i += 1;
        let first = t.chars().next()?;
        if t == "(" {
            let e = self.bin(1)?;
            self.eat(")")?;
            Some(e)
        } else if t == "true" || t == "false" {
            Some(Ex::Atom(
                if t == "true" { "True" } else { "False" }.into(),
                Ty::Bool,
            ))
        } else if first == '"' {
            Some(Ex::Atom(t, Ty::Str))
        } else if first.is_ascii_digit() {
            let hex = t.starts_with("0x") || t.starts_with("0X");
            let n = t.trim_end_matches(['l', 'L', 'u', 'U']);
            if !hex && (n.contains('.') || n.contains(['e', 'E'])) {
                n.parse::<f64>().ok()?;
                Some(Ex::Atom(n.into(), Ty::Double))
            } else if !hex && n.len() > 1 && n.starts_with('0') {
                None // C の 8 進数
            } else {
                // `L` `LL` の付いた定数は long(相手の int は昇格する)
                let ty = if t.contains(['l', 'L']) {
                    Ty::Long
                } else {
                    Ty::Int
                };
                Some(Ex::Atom(n.into(), ty))
            }
        } else if first.is_ascii_alphabetic() || first == '_' {
            let mut index = vec![];
            while self.eat("[").is_some() {
                index.push(self.bin(1)?);
                self.eat("]")?;
            }
            if !index.is_empty() {
                return Some(Ex::Index(t, index));
            }
            if self.eat("(").is_none() {
                return Some(Ex::Name(t));
            }
            let mut args = vec![];
            while self.eat(")").is_none() {
                if !args.is_empty() {
                    self.eat(",")?;
                }
                args.push(self.bin(1)?);
            }
            Some(Ex::Call(t, args))
        } else {
            None
        }
    }
}

pub(crate) fn parse(s: &str) -> Option<Ex> {
    let mut p = Parser { t: lex(s)?, i: 0 };
    let e = p.bin(1)?;
    (p.i == p.t.len()).then_some(e)
}

/// Python の予約語や、生成コードで使う名前と重なるものは末尾に `_` を付ける。
fn py_name(n: &str) -> String {
    const R: &[&str] = &[
        "False",
        "None",
        "True",
        "and",
        "as",
        "assert",
        "async",
        "await",
        "class",
        "def",
        "del",
        "elif",
        "except",
        "finally",
        "from",
        "global",
        "import",
        "in",
        "is",
        "lambda",
        "nonlocal",
        "not",
        "or",
        "pass",
        "raise",
        "try",
        "with",
        "yield",
        "print",
        "range",
        "int",
        "float",
        "bool",
        "str",
        "len",
        "sys",
        "next",
        "type",
        "abs",
        "bytes",
        "max",
        "list",
        "format",
        "enumerate",
    ];
    if R.contains(&n) {
        format!("{n}_")
    } else {
        n.to_string()
    }
}

#[path = "rs_ast.rs"]
mod rs_ast;
#[path = "rs_expr.rs"]
mod rs_expr;

#[derive(Default)]
struct Ctx {
    /// 変換元が Rust(暗黙の型変換が無く、予備の式変換を使える)
    rust: bool,
    vars: HashMap<String, Ty>,
    arrays: HashMap<String, Ty>,
    /// 2 次元配列の名前(添字の数の検査に使う)。
    grids: HashSet<String>,
    funcs: HashMap<String, Ty>,
    helpers: BTreeSet<&'static str>,
}

/// (Python の式, 型, Python の優先順位)
type Out = (String, Ty, u8);

const ATOM: u8 = 20;
const CMP: u8 = 5;

fn wrap(o: Out, min: u8) -> String {
    if o.2 < min {
        format!("({})", o.0)
    } else {
        o.0
    }
}

fn render(e: &Ex, c: &mut Ctx) -> Option<Out> {
    Some(match e {
        Ex::Atom(s, t) => (s.clone(), *t, ATOM),
        Ex::Name(n) => (py_name(n), *c.vars.get(n)?, ATOM),
        Ex::Index(n, i) => {
            let t = *c.arrays.get(n)?;
            // 行だけを取り出す書き方は型が合わないので変換しない
            if i.len() != if c.grids.contains(n) { 2 } else { 1 } {
                return None;
            }
            let mut s = py_name(n);
            for x in i {
                s = format!("{s}[{}]", render(x, c)?.0);
            }
            (s, t, ATOM)
        }
        Ex::Call(f, args) => {
            let t = *c.funcs.get(f).unwrap_or(&Ty::Int);
            if !c.funcs.contains_key(f) {
                return None; // ライブラリ関数は対応が分からないので変換しない
            }
            let a = args
                .iter()
                .map(|a| match a {
                    Ex::Name(n) if c.arrays.contains_key(n) => Some(py_name(n)),
                    _ => render(a, c).map(|o| o.0),
                })
                .collect::<Option<Vec<_>>>()?;
            (format!("{}({})", py_name(f), a.join(", ")), t, ATOM)
        }
        Ex::Cast(t, x) => {
            let o = render(x, c)?;
            let f = if *t == Ty::Double { "float" } else { "int" };
            (format!("{f}({})", o.0), *t, ATOM)
        }
        Ex::Un("!", x) => {
            let o = render(x, c)?;
            (format!("not {}", wrap(o, 4)), Ty::Bool, 3)
        }
        Ex::Un(op, x) => {
            let o = render(x, c)?;
            let t = if o.1 == Ty::Bool { Ty::Int } else { o.1 };
            (format!("{op}{}", wrap(o, 12)), t, 12)
        }
        Ex::Bin(op, l, r) => {
            let (l, r) = (render(l, c)?, render(r, c)?);
            let float = l.1 == Ty::Double || r.1 == Ty::Double;
            let num = if float {
                Ty::Double
            } else if l.1 == Ty::Long || r.1 == Ty::Long {
                Ty::Long
            } else {
                Ty::Int
            };
            let (py, p, t) = match *op {
                "||" | "&&" => {
                    let (py, p) = if *op == "||" { ("or", 1) } else { ("and", 2) };
                    let side = |o: Out| {
                        if o.1 == Ty::Bool {
                            wrap(o, p)
                        } else {
                            format!("bool({})", o.0)
                        }
                    };
                    return Some((format!("{} {py} {}", side(l), side(r)), Ty::Bool, p));
                }
                "==" | "!=" | "<" | ">" | "<=" | ">=" => {
                    // Python は比較が連鎖するので、比較の入れ子は必ず括弧で囲む
                    return Some((
                        format!("{} {op} {}", wrap(l, CMP + 1), wrap(r, CMP + 1)),
                        Ty::Bool,
                        CMP,
                    ));
                }
                "/" if !float => {
                    c.helpers.insert("_idiv");
                    return Some((format!("_idiv({}, {})", l.0, r.0), num, ATOM));
                }
                "%" if !float => {
                    c.helpers.insert("_imod");
                    return Some((format!("_imod({}, {})", l.0, r.0), num, ATOM));
                }
                "%" => return None,
                "|" => ("|", 6, num),
                "^" => ("^", 7, num),
                "&" => ("&", 8, num),
                "<<" => ("<<", 9, num),
                ">>" => (">>", 9, num),
                "+" => ("+", 10, num),
                "-" => ("-", 10, num),
                "*" => ("*", 11, num),
                _ => ("/", 11, num),
            };
            (format!("{} {py} {}", wrap(l, p), wrap(r, p + 1)), t, p)
        }
    })
}

fn expr(s: &str, c: &mut Ctx) -> Option<Out> {
    render(&parse(s)?, c)
}

/// 代入先の型に合わせる(C は int への代入で小数を切り捨てる)。
/// 式を直す。Rust では C 向けの変換で失敗したら予備の式変換も試す。
fn value(e: &str, c: &mut Ctx) -> Option<(String, Ty)> {
    if let Some(o) = expr(e, c) {
        return Some((o.0, o.1));
    }
    match c.rust.then(|| rs_expr::translate(e, c))?? {
        (s, rs_expr::Kind::One(t)) => Some((s, t)),
        _ => None,
    }
}

/// `let 名前 = 式;` のうち、基本の解析が扱えないもの(文字列・`vec!` など)。
fn rust_let(line: &str, outer: &[Block], c: &mut Ctx) -> Option<(String, String)> {
    let m = crate::util::rxc(r"^let\s+(?:mut\s+)?([A-Za-z_]\w*)\s*=\s*(.+?);?$")
        .ok()?
        .captures(line.trim())?;
    let name = m[1].to_string();
    // 外側と同じ名前は Python では別の変数にならない
    if outer.iter().any(|b| b.names.contains(&name)) {
        return None;
    }
    let (v, kind) = rs_expr::translate(&m[2], c)?;
    match kind {
        rs_expr::Kind::One(t) => {
            c.arrays.remove(&name);
            c.vars.insert(name.clone(), t);
        }
        rs_expr::Kind::List(t) => {
            c.vars.remove(&name);
            c.arrays.insert(name.clone(), t);
        }
    }
    Some((format!("{} = {v}", py_name(&name)), name))
}

fn fit(o: Out, to: Ty) -> String {
    match (to, o.1) {
        (Ty::Int | Ty::Long, Ty::Double | Ty::Bool) => format!("int({})", o.0),
        (Ty::Double, Ty::Int | Ty::Long | Ty::Bool) => format!("float({})", o.0),
        (Ty::Bool, t) if t != Ty::Bool => format!("bool({})", o.0),
        _ => o.0,
    }
}

// ---------------- 文 ----------------

fn quote(s: &str) -> String {
    format!(
        "\"{}\"",
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\t', "\\t")
            .replace('\r', "\\r")
    )
}

fn print_stmt(parts: &[Part], nl: bool, c: &mut Ctx) -> Option<String> {
    let has_val = parts.iter().any(|p| matches!(p, Part::Val { .. }));
    let (mut f, mut a) = (String::new(), vec![]);
    for p in parts {
        match p {
            Part::Lit(t) => f.push_str(&if has_val {
                t.replace('%', "%%")
            } else {
                t.clone()
            }),
            Part::Val {
                expr: e,
                ty,
                width,
                prec,
                g,
            } => {
                let o = expr(e, c)?;
                let w = width.map(|x| x.to_string()).unwrap_or_default();
                let v = match ty {
                    Ty::Int | Ty::Long => {
                        f.push_str(&format!("%{w}d"));
                        o.0
                    }
                    Ty::Bool => {
                        f.push_str(&format!("%{w}s"));
                        format!("\"true\" if {} else \"false\"", o.0)
                    }
                    Ty::Str => {
                        f.push_str(&format!("%{w}s"));
                        o.0
                    }
                    Ty::Double if *g => {
                        f.push_str(&format!("%{w}g"));
                        o.0
                    }
                    Ty::Double => match prec {
                        Some(p) if is_mojo() => {
                            if !w.is_empty() {
                                return None; // Mojo 版は幅つきの小数を未対応(理由つき TODO になる)
                            }
                            c.helpers.insert("_fmtp");
                            f.push_str("%s");
                            format!("_fmtp({}, {p})", o.0)
                        }
                        Some(p) => {
                            f.push_str(&format!("%{w}.{p}f"));
                            o.0
                        }
                        None => {
                            c.helpers.insert("_f64");
                            f.push_str(&format!("%{w}s"));
                            format!("_f64({})", o.0)
                        }
                    },
                };
                a.push(v);
            }
        }
    }
    let end = match (nl, f.strip_suffix('\n')) {
        (true, _) => "",
        (false, Some(s)) => {
            f = s.to_string();
            ""
        }
        (false, None) => ", end=\"\"",
    };
    if is_mojo() && !a.is_empty() {
        // %d / %s 以外の書式は Mojo 版では未対応。黙って捨てず、理由つきで None を返す
        let m = mojo_format(&f, &a)?;
        return Some(format!("print({m}{end})"));
    }
    Some(if a.is_empty() {
        format!("print({}{end})", quote(&f))
    } else {
        // 1 個でもタプルにする(値がタプルと解釈されない)
        let one = if a.len() == 1 { "," } else { "" };
        format!("print({} % ({}{one}){end})", quote(&f), a.join(", "))
    })
}

/// 開いているブロック。`names` はそのブロックで宣言した名前、`loop_var` は range の変数。
struct Block {
    names: Vec<String>,
    loop_var: Option<String>,
    empty: bool,
    /// ループが最後まで回ったときに足す行。
    after: Option<String>,
}

impl Block {
    fn new(loop_var: Option<String>) -> Self {
        Block {
            names: loop_var.iter().cloned().collect(),
            loop_var,
            empty: true,
            after: None,
        }
    }
}

fn simple(
    s: &St,
    blocks: &[Block],
    in_main: bool,
    last: bool,
    c: &mut Ctx,
) -> Option<Option<String>> {
    Some(match s {
        St::Decl { name, ty, init } => {
            // 外側と同じ名前の宣言は、Python では別の変数にならないので変換しない
            if blocks[..blocks.len() - 1]
                .iter()
                .any(|b| b.names.contains(name))
            {
                return None;
            }
            let mut ty = *ty;
            let v = match init {
                Some(e) => {
                    let (v, t) = value(e, c)?;
                    // Rust は暗黙の型変換をしないので、真偽値と文字列は式の型を保つ
                    if c.rust && matches!(t, Ty::Bool | Ty::Str) {
                        ty = t;
                        v
                    } else {
                        fit((v, t, ATOM), ty)
                    }
                }
                None => match ty {
                    Ty::Double => "0.0",
                    Ty::Bool => "False",
                    Ty::Str => "\"\"",
                    _ => "0",
                }
                .into(),
            };
            c.vars.insert(name.clone(), ty);
            Some(format!("{} = {v}", py_name(name)))
        }
        St::Array {
            name,
            ty,
            len,
            init,
        } => {
            if blocks[..blocks.len() - 1]
                .iter()
                .any(|b| b.names.contains(name))
            {
                return None;
            }
            let zero = if *ty == Ty::Double {
                "0.0"
            } else if *ty == Ty::Bool {
                "False"
            } else {
                "0"
            };
            let mut v = vec![];
            for x in init {
                v.push(fit(expr(x, c)?, *ty));
            }
            let n = py_name(name);
            c.arrays.insert(name.clone(), *ty);
            let rest = len - v.len();
            Some(if v.is_empty() {
                format!("{n} = [{zero}] * {len}")
            } else if rest == 0 {
                format!("{n} = [{}]", v.join(", "))
            } else {
                format!("{n} = [{}] + [{zero}] * {rest}", v.join(", "))
            })
        }
        St::Grid {
            name,
            ty,
            dims,
            rows,
        } => {
            if blocks[..blocks.len() - 1]
                .iter()
                .any(|b| b.names.contains(name))
            {
                return None;
            }
            let zero = if *ty == Ty::Double {
                "0.0"
            } else if *ty == Ty::Bool {
                "False"
            } else {
                "0"
            };
            let mut all = vec![];
            for r in 0..dims.0 {
                let mut v = vec![];
                for k in 0..dims.1 {
                    v.push(match rows.get(r).and_then(|row| row.get(k)) {
                        Some(x) => fit(expr(x, c)?, *ty),
                        None => zero.to_string(),
                    });
                }
                all.push(format!("[{}]", v.join(", ")));
            }
            c.arrays.insert(name.clone(), *ty);
            c.grids.insert(name.clone());
            Some(format!("{} = [{}]", py_name(name), all.join(", ")))
        }
        St::Assign { lhs, op, rhs } if lhs.contains('[') => {
            let target = expr(lhs, c)?;
            // 添字に関数呼び出しがあると 2 回評価されるので変換しない
            if !op.is_empty() && lhs.contains('(') {
                return None;
            }
            let full = if op.is_empty() {
                rhs.clone()
            } else {
                format!("{lhs} {op} ({rhs})")
            };
            Some(format!("{} = {}", target.0, fit(expr(&full, c)?, target.1)))
        }
        St::Assign { lhs, op, rhs } => {
            let ty = *c.vars.get(lhs)?;
            // range の変数を本体で変えると C と回数が変わる
            if blocks
                .iter()
                .any(|b| b.loop_var.as_deref() == Some(lhs.as_str()))
            {
                return None;
            }
            let full = if op.is_empty() {
                rhs.clone()
            } else {
                format!("{lhs} {op} ({rhs})")
            };
            let n = py_name(lhs);
            let v = fit(expr(&full, c)?, ty);
            Some(match v.strip_prefix(&format!("{n} {op} ")) {
                Some(rest) if matches!(op.as_str(), "+" | "-" | "*") => {
                    let rest = rest
                        .strip_prefix('(')
                        .and_then(|x| x.strip_suffix(')'))
                        .filter(|x| !x.contains(['(', ')']))
                        .unwrap_or(rest);
                    format!("{n} {op}= {rest}")
                }
                _ => format!("{n} = {v}"),
            })
        }
        St::Print { parts, nl } => Some(print_stmt(parts, *nl, c)?),
        St::Return(e) => {
            let e = e.trim();
            if !in_main {
                Some(format!("return {}", value(e, c)?.0))
            } else if !(e.is_empty() || e == "0") {
                c.helpers.insert("sys");
                Some(format!("sys.exit({})", expr(e, c)?.0))
            } else if !last {
                Some("return".into())
            } else {
                None
            }
        }
        St::Call(s) => Some(value(s, c)?.0),
        St::Break => Some("break".into()),
        St::Read { vars } => {
            // 宣言済みで型が合う変数だけ(型は読み込み時の変換に使う)
            if vars.iter().any(|(n, t)| c.vars.get(n) != Some(t)) {
                return None;
            }
            c.helpers.insert("sys");
            c.helpers.insert("_scan");
            let names: Vec<String> = vars.iter().map(|v| py_name(&v.0)).collect();
            Some(format!(
                "[{}] = _scan({})",
                names.join(", "),
                names.join(", ")
            ))
        }
        St::Continue => Some("continue".into()),
        _ => return None,
    })
}

fn range(from: &str, to: &str, incl: bool, down: bool, step: &str, c: &mut Ctx) -> Option<String> {
    let (f, mut t, s) = (expr(from, c)?, expr(to, c)?, expr(step, c)?);
    if incl {
        let adj = if down { "-" } else { "+" };
        t = match (t.0.parse::<i64>(), down) {
            (Ok(n), false) => ((n + 1).to_string(), t.1, ATOM),
            (Ok(n), true) => ((n - 1).to_string(), t.1, ATOM),
            _ => (format!("{} {adj} 1", wrap(t, 10)), Ty::Int, 10),
        };
    }
    Some(match (down, s.0.as_str()) {
        (false, "1") if f.0 == "0" => format!("range({})", t.0),
        (false, "1") => format!("range({}, {})", f.0, t.0),
        (false, _) => format!("range({}, {}, {})", f.0, t.0, s.0),
        (true, _) => format!("range({}, {}, -{})", f.0, t.0, wrap(s, 12)),
    })
}

/// `sts[0]` の繰り返しが終わった後で `var` を使うか。
fn used_after(sts: &[St], var: &str) -> bool {
    let mut depth = 0usize;
    let mut end = sts.len();
    for (i, s) in sts.iter().enumerate() {
        match s {
            St::For { .. } | St::While(_) | St::WhileRead { .. } | St::If(_) => depth += 1,
            St::End => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end = i;
                    break;
                }
            }
            _ => {}
        }
    }
    let word = regex::Regex::new(&format!(r"\b{var}\b")).unwrap();
    sts.iter()
        .skip(end + 1)
        .any(|s| word.is_match(&format!("{s:?}")))
}

fn body(
    sts: &[St],
    name: &str,
    tag: &str,
    params: &[(String, Ty)],
    in_main: bool,
    c: &mut Ctx,
    rep: &mut Vec<String>,
) -> String {
    let sts: &[St] = &mini::guard_bounds(sts, tag, rep);
    let mut o = String::new();
    let mut blocks = vec![Block::new(None)];
    blocks[0].names = params.iter().map(|p| p.0.clone()).collect();
    for (i, s) in sts.iter().enumerate() {
        let ind = "    ".repeat(blocks.len());
        let todo = |what: &str, rep: &mut Vec<String>| {
            rep.push(format!("{name}: 未対応({tag}) {what}"));
            format!(
                "raise NotImplementedError({})",
                quote(&format!("TODO({tag}): {what}"))
            )
        };
        let top = blocks.len() - 1;
        match s {
            St::For {
                var,
                from,
                to,
                incl,
                down,
                step,
                outer,
            } => {
                c.vars.insert(var.clone(), Ty::Int);
                let r = range(from, to, *incl, *down, step, c);
                blocks[top].empty = false;
                // C では終了後もループの変数が「条件を外れた値」になる。Python の range はそうならないので補う
                let nested = blocks.iter().any(|b| b.loop_var.is_some());
                let after = r
                    .as_ref()
                    .filter(|_| *outer && (nested || used_after(&sts[i..], var)))
                    .map(|r| {
                        let v = py_name(var);
                        format!("{v} = {r}.start + len({r}) * {r}.step")
                    });
                match r {
                    Some(r) => o.push_str(&format!("{ind}for {} in {r}:\n", py_name(var))),
                    None => {
                        c.helpers.insert("_todo");
                        todo("for の範囲", rep);
                        o.push_str(&format!(
                            "{ind}for _ in _todo(\"TODO({tag}): for range\"):\n"
                        ));
                    }
                }
                let mut b = Block::new(Some(var.clone()));
                b.after = after;
                blocks.push(b);
            }
            St::WhileRead { vars } => {
                blocks[top].empty = false;
                let known = vars.iter().all(|(n, t)| c.vars.get(n) == Some(t));
                if known {
                    c.helpers.insert("sys");
                    c.helpers.insert("_scan");
                    let names = vars
                        .iter()
                        .map(|v| py_name(&v.0))
                        .collect::<Vec<_>>()
                        .join(", ");
                    o.push_str(&format!("{ind}while True:\n{ind}    [{names}], got = _try_scan({names})\n{ind}    if got != {}:\n{ind}        break\n", vars.len()));
                } else {
                    c.helpers.insert("_todo");
                    let t = todo("while (scanf)", rep);
                    o.push_str(&format!("{ind}{t}\n{ind}while False:\n"));
                }
                let mut b = Block::new(None);
                // 読み込みと break を出していれば、本体が空でも pass は要らない
                b.empty = !known;
                blocks.push(b);
            }
            St::While(cond) | St::If(cond) => {
                let kw = if matches!(s, St::While(_)) {
                    "while"
                } else {
                    "if"
                };
                blocks[top].empty = false;
                match value(cond, c) {
                    Some(e) => o.push_str(&format!("{ind}{kw} {}:\n", e.0)),
                    None => {
                        let t = todo(cond, rep);
                        o.push_str(&format!("{ind}{t}\n{ind}{kw} False:\n"));
                    }
                }
                blocks.push(Block::new(None));
            }
            St::ElseIf(_) | St::Else | St::End => {
                if blocks.len() == 1 {
                    continue;
                }
                let done = blocks.pop();
                if done.as_ref().is_some_and(|b| b.empty) {
                    o.push_str(&format!("{ind}pass\n"));
                }
                let ind = "    ".repeat(blocks.len());
                if let Some(after) = done.and_then(|b| b.after) {
                    // `break` で抜けたときは、そのときの値が残る
                    o.push_str(&format!("{ind}else:\n{ind}    {after}\n"));
                }
                match s {
                    St::ElseIf(cond) => {
                        let e = value(cond, c).map(|e| e.0).unwrap_or_else(|| {
                            c.helpers.insert("_todo");
                            todo(cond, rep);
                            format!("_todo({})", quote(&format!("TODO({tag}): {cond}")))
                        });
                        o.push_str(&format!("{ind}elif {e}:\n"));
                        blocks.push(Block::new(None));
                    }
                    St::Else => {
                        o.push_str(&format!("{ind}else:\n"));
                        blocks.push(Block::new(None));
                    }
                    _ => {}
                }
            }
            St::Todo(l) => {
                let done = c.rust.then(|| rust_let(l, &blocks[..top], c)).flatten();
                let t = match done {
                    Some((line, name)) => {
                        blocks[top].names.push(name);
                        line
                    }
                    None => todo(l, rep),
                };
                o.push_str(&format!("{ind}{t}\n"));
                blocks[top].empty = false;
            }
            _ => {
                let line = match simple(s, &blocks, in_main, i + 1 == sts.len(), c) {
                    Some(l) => l,
                    None => Some(todo(&format!("{s:?}"), rep)),
                };
                if let St::Decl { name, .. } | St::Array { name, .. } | St::Grid { name, .. } = s {
                    blocks[top].names.push(name.clone());
                }
                if let Some(l) = line {
                    o.push_str(&format!("{ind}{l}\n"));
                    blocks[top].empty = false;
                }
            }
        }
    }
    while let Some(b) = blocks.pop() {
        if b.empty {
            o.push_str(&format!("{}pass\n", "    ".repeat(blocks.len() + 1)));
        }
    }
    o
}

const TODO: &str = "def _todo(message):\n    raise NotImplementedError(message)\n";
const SCAN: &str = "# split on ASCII white space only, like C scanf, and keep raw bytes intact\nsys.stdout.reconfigure(errors=\"surrogateescape\")\n_tokens = (w.decode(\"utf-8\", \"surrogateescape\") for line in sys.stdin.buffer for w in line.split())\n\n\ndef _scan(*old):\n    return _try_scan(*old)[0]\n\n\ndef _try_scan(*old):\n    \"\"\"C の scanf と同じく空白区切りで読み、(値, 読めた個数) を返す。読めない所は元の値。\"\"\"\n    new = list(old)\n    got = 0\n    for i, v in enumerate(old):\n        try:\n            new[i] = type(v)(next(_tokens))\n            got += 1\n        except (StopIteration, ValueError):\n            break\n    return new, got\n";
/// `mini::lower_args` が使う補助関数: (名前, 戻り値の型, 定義)
const ARGS: [(&str, Ty, &str); 24] = [
    ("pl_skip", Ty::Int, "def pl_skip():\n    \"\"\"Skip ASCII white space; 1 if input remains.\"\"\"\n    while True:\n        b = sys.stdin.buffer.peek(1)[:1]\n        if not b:\n            return 0\n        if not b.isspace():\n            return 1\n        sys.stdin.buffer.read(1)\n"),
    ("pl_word", Ty::Str, "# keep raw bytes intact when they are written back\nsys.stdout.reconfigure(errors=\"surrogateescape\")\n\n\ndef pl_word(n):\n    \"\"\"Up to n bytes of the next word, like C scanf %Ns after skipping space.\"\"\"\n    s = bytearray()\n    while len(s) < n:\n        b = sys.stdin.buffer.peek(1)[:1]\n        if not b or b.isspace():\n            break\n        s += sys.stdin.buffer.read(1)\n    return s.decode(\"utf-8\", \"surrogateescape\")\n"),
    ("pl_more", Ty::Int, "def pl_more():\n    \"\"\"1 while stdin has more input.\"\"\"\n    return 1 if sys.stdin.buffer.peek(1) else 0\n"),
    ("pl_fgets", Ty::Str, "# keep raw bytes intact when they are written back\nsys.stdout.reconfigure(errors=\"surrogateescape\")\n\n\ndef pl_fgets(n):\n    \"\"\"One line like C fgets with a buffer of n bytes.\"\"\"\n    return sys.stdin.buffer.readline(n - 1).decode(\"utf-8\", \"surrogateescape\")\n"),
    ("pl_chomp", Ty::Str, "def pl_chomp(s):\n    \"\"\"Cut at the first newline.\"\"\"\n    return s.split(\"\\n\", 1)[0]\n"),
    ("pl_stoi", Ty::Int, "def pl_stoi(s):\n    \"\"\"Leading integer like C atoi, 0 if there is none.\"\"\"\n    s = s.lstrip()\n    n = 0\n    while n < len(s) and (s[n] in \"0123456789\" or (n == 0 and s[n] in \"+-\")):\n        n += 1\n    try:\n        return int(s[:n])\n    except ValueError:\n        return 0\n"),
    ("pl_getchar", Ty::Int, "# keep raw bytes intact when they are written back one at a time\nsys.stdout.reconfigure(errors=\"surrogateescape\")\n\n\ndef pl_getchar():\n    \"\"\"One byte from stdin like C getchar, -1 at end of input.\"\"\"\n    b = sys.stdin.buffer.read(1)\n    return b[0] if b else -1\n"),
    ("pl_char", Ty::Int, "def pl_char(n):\n    \"\"\"Wrap like assigning to a C signed char.\"\"\"\n    return ((int(n) + 128) & 0xFF) - 128\n"),
    ("pl_fmtx", Ty::Str, "def pl_fmtx(f, n):\n    \"\"\"Like C %x: a negative int shows as 32-bit two's complement.\"\"\"\n    return f % (n & 0xFFFFFFFF)\n"),
    ("pl_fmtlx", Ty::Str, "def pl_fmtlx(f, n):\n    \"\"\"Like C %lx: a negative long shows as 64-bit two's complement.\"\"\"\n    return f % (n & 0xFFFFFFFFFFFFFFFF)\n"),
    ("pl_chr", Ty::Str, "def pl_chr(n):\n    \"\"\"Like C %c: one byte.\"\"\"\n    return bytes([n & 0xFF]).decode(\"utf-8\", \"surrogateescape\")\n"),
    ("pl_fmtd", Ty::Str, "def pl_fmtd(f, n):\n    \"\"\"Like C %d with flags and width.\"\"\"\n    return f % n\n"),
    ("pl_fmtl", Ty::Str, "def pl_fmtl(f, n):\n    \"\"\"Like C %ld with flags and width.\"\"\"\n    return f % n\n"),
    ("pl_fmtf", Ty::Str, "def pl_fmtf(f, x):\n    \"\"\"Like C %f with flags, width and precision.\"\"\"\n    return f % x\n"),
    ("pl_pad", Ty::Str, "def pl_pad(s, w):\n    \"\"\"Pad to w bytes like C %s; a negative w pads on the right.\"\"\"\n    fill = \" \" * max(abs(w) - len(s.encode(\"utf-8\", \"surrogateescape\")), 0)\n    return s + fill if w < 0 else fill + s\n"),
    ("pl_itoa", Ty::Str, "def pl_itoa(n):\n    \"\"\"Like C %d.\"\"\"\n    return \"%d\" % n\n"),
    ("pl_trunc", Ty::Str, "def pl_trunc(s, n):\n    \"\"\"Keep at most n - 1 bytes, like C snprintf.\"\"\"\n    b = s.encode(\"utf-8\", \"surrogateescape\")[: n - 1]\n    return b.decode(\"utf-8\", \"surrogateescape\")\n"),
    ("pl_cat", Ty::Str, "def pl_cat(a, b):\n    return a + b\n"),
        ("pl_same", Ty::Str, "def pl_same(s):\n    \"\"\"Marks a strcmp operand; returns it unchanged.\"\"\"\n    return s\n"),
        ("pl_len", Ty::Int, "def pl_len(s):\n    \"\"\"Byte length, like C strlen.\"\"\"\n    return len(s.encode(\"utf-8\", \"surrogateescape\"))\n"),
    ("pl_arg", Ty::Str, "def pl_arg(i):\n    return sys.argv[i]\n"),
    ("pl_argc", Ty::Int, "def pl_argc():\n    return len(sys.argv)\n"),
    ("pl_atoi", Ty::Int, "def pl_atoi(i):\n    \"\"\"Leading integer like C atoi, 0 if there is none.\"\"\"\n    s = sys.argv[i].lstrip()\n    n = 0\n    while n < len(s) and (s[n] in \"0123456789\" or (n == 0 and s[n] in \"+-\")):\n        n += 1\n    try:\n        return int(s[:n])\n    except ValueError:\n        return 0\n"),
    ("pl_atof", Ty::Double, "def pl_atof(i):\n    \"\"\"Longest leading number like C atof, 0.0 if there is none.\"\"\"\n    s = sys.argv[i].lstrip()\n    for n in range(len(s), 0, -1):\n        try:\n            return float(s[:n])\n        except ValueError:\n            pass\n    return 0.0\n"),
];
const MOJO_IDIV: &str = "def _idiv(a: Int, b: Int) -> Int:\n    var q = abs(a) // abs(b)\n    if (a < 0) == (b < 0):\n        return q\n    return -q\n";
const MOJO_IMOD: &str = "def _imod(a: Int, b: Int) -> Int:\n    var r = abs(a) % abs(b)\n    if a >= 0:\n        return r\n    return -r\n";
const MOJO_F64: &str = "def _f64(x: Float64) -> String:\n    var s = String(x)\n    if s.endswith(\".0\"):\n        return String(s.removesuffix(\".0\"))\n    return s\n";
// 限界: 丸めは偶数丸め。10 進で丁度中間になる値(0.05 を小数 1 桁など)は Rust と 1 桁ずれることがある。
const MOJO_FMTP: &str = "def _fmtp(x: Float64, p: Int) -> String:\n    var neg = x < 0\n    var a = x\n    if neg:\n        a = -x\n    var scale = 1\n    for _ in range(p):\n        scale *= 10\n    var n = Int(round(a * Float64(scale)))\n    var r = String(n // scale)\n    if p > 0:\n        var fs = String(n % scale)\n        var pad = String(\"\")\n        for _ in range(p - fs.byte_length()):\n            pad += \"0\"\n        r = r + \".\" + pad + fs\n    if neg:\n        return \"-\" + r\n    return r\n";
const IDIV: &str = "def _idiv(a, b):\n    \"\"\"Integer division that truncates toward zero, as in C and Rust.\"\"\"\n    q = abs(a) // abs(b)\n    return q if (a < 0) == (b < 0) else -q\n";
const IMOD: &str = "def _imod(a, b):\n    \"\"\"Remainder that takes the sign of the dividend, as in C and Rust.\"\"\"\n    r = abs(a) % abs(b)\n    return r if a >= 0 else -r\n";
const F64: &str = "def _f64(x):\n    \"\"\"Shortest round-trip form without an exponent, like Rust's `{}`.\"\"\"\n    s = format(Decimal(repr(float(x))), \"f\")\n    return s[:-2] if s.endswith(\".0\") else s\n";

thread_local! { static MOJO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

fn is_mojo() -> bool {
    MOJO.with(|m| m.get())
}

fn mojo_ty(t: Ty) -> &'static str {
    match t {
        Ty::Int | Ty::Long => "Int",
        Ty::Double => "Float64",
        Ty::Bool => "Bool",
        Ty::Str => "String",
    }
}

/// `"a=%d b=%s" % (x, y)` を Mojo の `"a={} b={}".format(x, y)` に直す(%d と %s と %% だけ。他は None)。
fn mojo_format(f: &str, args: &[String]) -> Option<String> {
    let mut out = String::new();
    let mut it = f.chars().peekable();
    while let Some(ch) = it.next() {
        if ch != '%' {
            out.push(if ch == '{' || ch == '}' {
                return None;
            } else {
                ch
            });
            continue;
        }
        match it.next()? {
            '%' => out.push('%'),
            'd' | 's' => out.push_str("{}"),
            _ => return None,
        }
    }
    Some(format!("{}.format({})", quote(&out), args.join(", ")))
}

/// Mojo は最初の代入に `var` を要求する。関数ごとに、まだ宣言されていない名前への単純代入(`x = ...`)へ `var ` を付ける。
/// 限界: ブロックの中で宣言した名前を外で使うコードは Mojo のスコープで失敗する(その場合は手で直す)。
fn mojo_declare(body: &str, params: &[(String, Ty)]) -> String {
    let mut seen: std::collections::HashSet<String> =
        params.iter().map(|p| py_name(&p.0)).collect();
    let mut out = String::new();
    for line in body.lines() {
        let t = line.trim_start();
        let indent = &line[..line.len() - t.len()];
        let mut done = false;
        if let Some((lhs, _)) = t.split_once(" = ") {
            if !lhs.is_empty()
                && lhs.chars().all(|c| c.is_alphanumeric() || c == '_')
                && !lhs.starts_with(|c: char| c.is_ascii_digit())
                && seen.insert(lhs.to_string())
            {
                out.push_str(&format!("{indent}var {t}\n"));
                done = true;
            }
        } else if let Some(rest) = t.strip_prefix("for ") {
            if let Some((v, _)) = rest.split_once(" in ") {
                seen.insert(v.to_string());
            }
        }
        if !done {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

// A UTF-8 continuation byte cannot start a Rust str slice boundary.
fn mojo_line_counter(params: &[(String, Ty)], body: &[St]) -> Option<&'static str> {
    let [(s, _), (i, _)] = params else {
        return None;
    };
    let [St::Return(expr)] = body else {
        return None;
    };
    let expected = format!(r"{s}[..{i}.min({s}.len())].matches('\n').count()+1");
    if expr.split_whitespace().collect::<String>() != expected {
        return None;
    }
    Some(
        r#"(src: String, byte: Int) raises -> Int:
    if byte < 0:
        raise Error("negative byte offset")
    var pos = 0
    var line = 1
    for ch in src.as_bytes():
        var b = Int(ch)
        if pos == byte:
            if b >= 128 and b < 192:
                raise Error("invalid UTF-8 boundary")
            return line
        if b == 10:
            line += 1
        pos += 1
    return line
"#,
    )
}

fn emit(
    units: Vec<mini::Unit>,
    consts: &[(String, i64)],
    name: &str,
    tag: &str,
    rep: &mut Vec<String>,
) -> Vec<(String, String)> {
    let mut c = Ctx {
        rust: tag.starts_with("rust"),
        ..Ctx::default()
    };
    for (n, _, r, _) in &units {
        c.funcs.insert(n.clone(), r.unwrap_or(Ty::Int));
    }
    for (n, t, _) in ARGS {
        c.funcs.insert(n.to_string(), t);
    }
    let mut funcs = String::new();
    for (n, params, _, sts) in units {
        if is_mojo() {
            if let Some(signature) = mojo_line_counter(&params, &sts) {
                funcs.push_str(&format!("\n\ndef {}{signature}", py_name(&n)));
                continue;
            }
        }
        mini::summary(rep, name, &sts, tag);
        c.vars.clear();
        c.arrays.clear();
        c.grids.clear();
        c.vars.extend(consts.iter().map(|k| (k.0.clone(), Ty::Int)));
        let mut plain = vec![];
        for (p, t) in &params {
            // 配列はリストのまま渡す(C と同じく呼び出し先の変更が見える)
            match p.strip_suffix("[]") {
                Some(base) => {
                    c.arrays.insert(base.to_string(), *t);
                    plain.push((base.to_string(), *t));
                }
                None => {
                    c.vars.insert(p.clone(), *t);
                    plain.push((p.clone(), *t));
                }
            }
        }
        let params = plain;
        let ps = params
            .iter()
            .map(|p| py_name(&p.0))
            .collect::<Vec<_>>()
            .join(", ");
        let b = body(&sts, name, tag, &params, n == "main", &mut c, rep);
        if is_mojo() {
            let tps = params
                .iter()
                .map(|p| {
                    format!(
                        "{}: {}",
                        py_name(&p.0),
                        mojo_ty(if c.arrays.contains_key(&p.0) {
                            Ty::Int
                        } else {
                            *c.vars.get(&p.0).unwrap_or(&p.1)
                        })
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            let b = mojo_declare(&b, &params).replace("raise NotImplementedError(", "raise Error(");
            // Python の型変換関数は Mojo では型名(大文字)
            let b = crate::util::rxc(r"\bint\(")
                .unwrap()
                .replace_all(&b, "Int(")
                .to_string();
            let b = crate::util::rxc(r"\bfloat\(")
                .unwrap()
                .replace_all(&b, "Float64(")
                .to_string();
            let raises = if b.contains("raise ") || b.contains("_todo(") {
                " raises"
            } else {
                ""
            };
            let ret = if n == "main" {
                raises.to_string()
            } else {
                format!(
                    "{raises} -> {}",
                    mojo_ty(*c.funcs.get(&n).unwrap_or(&Ty::Int))
                )
            };
            funcs.push_str(&format!("\n\ndef {}({tps}){ret}:\n{b}", py_name(&n)));
        } else {
            funcs.push_str(&format!("\n\ndef {}({ps}):\n{b}", py_name(&n)));
        }
    }
    let used: Vec<&str> = ARGS
        .iter()
        .filter(|a| funcs.contains(&format!("{}(", a.0)))
        .map(|a| a.2)
        .collect();
    if !used.is_empty() {
        c.helpers.insert("sys");
    }
    let mut o = format!("# {}\n", crate::i18n::cm("hdr", &[("tool", tag)]));
    if c.helpers.contains("sys") {
        o.push_str("import sys\n");
    }
    if c.helpers.contains("_f64") && !is_mojo() {
        o.push_str("from decimal import Decimal\n");
    }
    let (idiv, imod) = if is_mojo() {
        (MOJO_IDIV, MOJO_IMOD)
    } else {
        (IDIV, IMOD)
    };
    let f64h = if is_mojo() { MOJO_F64 } else { F64 };
    for (h, src) in [
        ("_todo", TODO),
        ("_idiv", idiv),
        ("_imod", imod),
        ("_f64", f64h),
        ("_fmtp", MOJO_FMTP),
        ("_scan", SCAN),
    ] {
        if c.helpers.contains(h) {
            o.push_str("\n\n");
            o.push_str(src);
        }
    }
    for src in used {
        o.push_str("\n\n");
        o.push_str(src);
    }
    if !consts.is_empty() {
        o.push_str("\n\n# enum\n");
        for (n, v) in consts {
            o.push_str(&format!("{} = {v}\n", py_name(n)));
        }
    }
    o.push_str(&funcs);
    if is_mojo() {
        // Mojo は最上位に if を置けない。`def main()` が入口になる
        return vec![(format!("{}.mojo", mini::base(name)), o)];
    }
    o.push_str("\n\nif __name__ == \"__main__\":\n    main()\n");
    vec![(format!("{}.py", mini::base(name)), o)]
}

pub fn c2py(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    emit(
        mini::c_program(&mini::lower_args(src), name, rep),
        &mini::enum_constants(src),
        name,
        "c2py",
        rep,
    )
}

/// 値を持たない `enum` を整数の定数にする(`E::V` → `E_V`)。`{:?}` で表示するプログラムは出力が変わるので変えない。
fn lower_unit_enums(src: &str) -> (String, Vec<(String, i64)>) {
    if src.contains(":?}") {
        return (src.to_string(), vec![]);
    }
    let def = crate::util::rxc(
        r"(?m)^(?:[ \t]*#\[[^\n]*\]\r?\n)*[ \t]*(?:pub(?:\([a-z]+\))?[ \t]+)?enum[ \t]+(\w+)\s*\{([^{}()=]*)\}[ \t]*\r?$",
    )
    .unwrap();
    let skip = crate::util::rxc(r"//[^\n]*|#\[[^\]]*\]").unwrap();
    let mut consts = vec![];
    let mut enums: Vec<(String, Vec<String>)> = vec![];
    let mut out = def
        .replace_all(src, |c: &regex::Captures| {
            let body = skip.replace_all(&c[2], "");
            let variants = body
                .split(',')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect();
            enums.push((c[1].to_string(), variants));
            String::new()
        })
        .into_owned();
    for (e, variants) in &enums {
        for (i, v) in variants.iter().enumerate() {
            let path = crate::util::rxc(&format!(r"\b{e}::{v}\b")).unwrap();
            out = path.replace_all(&out, format!("{e}_{v}").as_str()).into_owned();
            consts.push((format!("{e}_{v}"), i as i64));
        }
        let ty = crate::util::rxc(&format!(r"(:\s*|->\s*){e}\b")).unwrap();
        out = ty.replace_all(&out, "${1}i64").into_owned();
    }
    (out, consts)
}

pub fn rust2py(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    // 行単位の変換で全部直せるものはそのまま。直せない文があるときは構文木の変換と比べる。
    let mut line_rep = vec![];
    let lines = rust2py_lines(src, name, &mut line_rep);
    // 構文木で TODO なしに直せるなら必ずそちら。行単位は1行に詰めた文を黙って落とすことがある。
    let ast = rs_ast::convert(src);
    if let Some(a) = &ast {
        let dense = src
            .lines()
            .any(|l| l.matches('{').count() >= 2 && l.matches(';').count() >= 1);
        // 行単位の変換が main の中身を丸ごと落としたら、TODO があっても構文木の結果を使う(黙って消さない)。
        let dropped = lines.iter().any(|(_, c)| c.contains("def main():\n    pass\n\n\nif __name__"));
        if (dense && a.todos.is_empty()) || a.todos.len() < line_rep.len() || (dropped && !a.todos.is_empty()) {
            {
                let stem = lines.first().map_or_else(|| "main.py".to_string(), |x| x.0.clone());
                rep.extend(a.todos.iter().map(|t| format!("{name} {t}")));
                return vec![(stem, a.code.clone())];
            }
        }
    }
    rep.extend(line_rep);
    lines
}

fn rust2py_lines(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let (src, consts) = lower_unit_enums(src);
    emit(
        mini::rust_program(&src, name, rep),
        &consts,
        name,
        "rust2py",
        rep,
    )
}

/// Rust を Mojo に直す最初の一歩(型つき `def`、`.format()`、最上位の `if` なし)。対応は整数・文字列の `println!` まで。
// RMojo cannot parse Mojo file contexts yet. Only enable native IO explicitly.
const RMOJO_FILE_READ: &str = r#"
def read(p: String) raises -> String:
    return read_utf8_or_ascii(p)
"#;

const MOJO_FILE_READ: &str = r#"
def read(p: String) -> String:
    try:
        with open(p, "r") as f:
            var data = f.read_bytes()
            try:
                return String(from_utf8=data)
            except:
                # Rust falls back for the entire buffer, not only invalid sequences.
                for i in range(len(data)):
                    if data[i] >= 128:
                        data[i] = 63
                return String(from_utf8=data)
    except:
        return ""
"#;

const MOJO_FILE_WRITE: &str = r#"
def write(base: String, rel: String, content: String) raises:
    var p = Path(base) / rel
    var parent = os.path.dirname(String(p))
    if parent != "":
        os.makedirs(parent, exist_ok=True)
    with open(String(p), "w") as f:
        f.write(content.replace("\r\n", "\n"))
"#;

const RMOJO_FILE_WRITE: &str = r#"
def write(base: String, rel: String, content: String) raises:
    write_text_file(base, rel, content.replace("\r\n", "\n"))
"#;

// This Result<()> signature is outside the scalar subset of mini::rust_units.
// Match the full implementation, including error propagation and newline policy.
fn native_writer(src: &str) -> bool {
    let mut lines = src.lines().map(str::trim).filter(|s| !s.is_empty());
    let Some(sig) = lines.find(|s| s.starts_with("pub fn write(")) else {
        return false;
    };
    sig == "pub fn write(out: &Path, rel: &Path, content: &str) -> std::io::Result<()> {"
        && lines.by_ref().take(6).eq([
            "let p = out.join(rel);",
            "if let Some(d) = p.parent() {",
            "fs::create_dir_all(d)?;",
            "}",
            r#"fs::write(p, content.replace("\r\n", "\n"))"#,
            "}",
        ])
        && !lines.any(|s| s.starts_with("pub fn write("))
}

const MOJO_WRITE_REPORT: &str = r##"
def write_report(base: String, cmd: String, rep: List[String]) raises:
    var text = String("# pl2pl レポート / report (") + cmd + ")\n\n項目数 / items: " + String(len(rep)) + "\n\n"
    for i in range(len(rep)):
        text += "- " + rep[i] + "\n"
    write(base, "PL2PL-REPORT.md", text)
"##;

fn native_report(src: &str) -> bool {
    // Keep the filename, summary and bullet formatting tied to this exact body.
    let expected = r##"pub fn write_report(out: &Path, cmd: &str, rep: &[String]) -> std::io::Result<()> {
    let mut s = format!("# pl2pl レポート / report ({cmd})\n\n項目数 / items: {}\n\n", rep.len());
    for r in rep {
        s.push_str(&format!("- {r}\n"));
    }
    write(out, Path::new("PL2PL-REPORT.md"), &s)
}"##;
    let mut lines = src.lines().map(str::trim).filter(|s| !s.is_empty());
    let mut body = expected.lines().map(str::trim);
    let sig = body.next().unwrap();
    lines.find(|s| s.starts_with("pub fn write_report(")) == Some(sig)
        && body.all(|s| lines.next() == Some(s))
        && !lines.any(|s| s.starts_with("pub fn write_report("))
}

const MOJO_FILES: &str = r#"

def _collect_files(directory: String, prefix: String, exts: List[String], mut result: List[Tuple[String, String]]) raises:
    var excluded: List[String] = ["target", ".git", "node_modules", "build", "__pycache__", "venv", ".venv", "site-packages"]
    if String(Path(directory).name()) in excluded:
        return
    try:
        var entries = os.listdir(directory)
        sort(entries)
        for name in entries:
            var path = String(Path(directory) / name)
            var relative = prefix + name
            if os.path.islink(path):
                continue
            if Path(path).is_dir():
                _collect_files(path, relative + "/", exts, result)
            elif Path(path).is_file():
                var ext = String(Path(path).suffix()).strip(".").lower()
                if ext in exts:
                    result.append((path, relative))
    except:
        return

def files(input: String, exts: List[String]) raises -> List[Tuple[String, String]]:
    var result = List[Tuple[String, String]]()
    if Path(input).is_file():
        result.append((input, String(Path(input).name())))
    else:
        _collect_files(input, "", exts, result)
    return result^
"#;

fn native_files(src: &str) -> bool {
    let expected = r#"pub fn files(input: &Path, exts: &[&str]) -> Vec<(PathBuf, PathBuf)> {
    // (実ファイル, 出力側の相対パス)
    let mut v = vec![];
    if input.is_file() {
        v.push((input.to_path_buf(), PathBuf::from(input.file_name().unwrap())));
        return v;
    }
    let w = walkdir::WalkDir::new(input).into_iter().filter_entry(|e| {
        let n = e.file_name().to_string_lossy();
        !(e.file_type().is_dir() && matches!(n.as_ref(), "target" | ".git" | "node_modules" | "build" | "__pycache__" | "venv" | ".venv" | "site-packages"))
    });
    for e in w.filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
        let ext = e.path().extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        if exts.iter().any(|x| *x == ext) {
            let rel = e.path().strip_prefix(input).unwrap().to_path_buf();
            v.push((e.path().to_path_buf(), rel));
        }
    }
    // 並びはファイルシステムで変わるので、出力が同じになるようにそろえる
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v
}"#;
    let mut lines = src.lines().map(str::trim).filter(|s| !s.is_empty());
    let mut body = expected.lines().map(str::trim);
    let sig = body.next().unwrap();
    lines.find(|s| s.starts_with("pub fn files(")) == Some(sig)
        && body.all(|s| lines.next() == Some(s))
        && !lines.any(|s| s.starts_with("pub fn files("))
}

fn native_reader(src: &str) -> bool {
    let units = mini::rust_units(src);
    let mut readers = units.iter().filter(|u| u.0 == "read");
    let Some((_, _, _, lines)) = readers.next() else {
        return false;
    };
    if readers.next().is_some()
        || !src
            .lines()
            .any(|l| l.trim() == "pub fn read(p: &Path) -> String {")
    {
        return false;
    }
    lines.iter().map(String::as_str).filter(|s| !s.is_empty()).eq([
        "let b = fs::read(p).unwrap_or_default();",
        "String::from_utf8(b.clone()).unwrap_or_else(|_| b.iter().map(|c| if c.is_ascii() { *c as char } else { '?' }).collect())",
    ])
}

pub fn rust2mojo(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    rust2mojo_io(
        src,
        name,
        rep,
        std::env::var("PL2PL_MOJO_NATIVE_IO")
            .as_deref()
            .unwrap_or(""),
    )
}

fn rust2mojo_io(src: &str, name: &str, rep: &mut Vec<String>, mode: &str) -> Vec<(String, String)> {
    if let Some(out) = crate::mojo_struct::convert(src) {
        return vec![(format!("{}.mojo", mini::base(name)), out)];
    }
    MOJO.with(|m| m.set(true));
    let io = matches!(mode, "1" | "rmojo");
    let reader = io && native_reader(src);
    let writer = io && native_writer(src);
    let report = writer && native_report(src);
    let file_list = mode == "1" && native_files(src);
    let units = mini::rust_program_except(
        src,
        name,
        rep,
        if reader {
            Some("read")
        } else {
            writer.then_some("write")
        },
    );
    // The small parser skips signatures such as Result<()> and Vec<T>.
    // Report obvious top-level omissions even when there are no TODO statements.
    let sig = crate::util::rxc(r"^(?:pub(?:\([^)]*\))?\s+)?fn\s+(\w+)\s*[<(]").unwrap();
    for (i, line) in src.lines().enumerate() {
        if let Some(c) = sig.captures(line) {
            let function = &c[1];
            if (reader && function == "read")
                || (writer && function == "write")
                || (file_list && function == "files")
                || (report && function == "write_report")
            {
                continue;
            }
            if !units.iter().any(|u| u.0 == function) {
                rep.push(format!(
                    "{name}:{}: rust2mojo 未変換の関数 / omitted function: {function}",
                    i + 1
                ));
            }
        }
    }
    let mut r = emit(units, &[], name, "rust2mojo", rep);
    if reader {
        r[0].1.push_str(if mode == "rmojo" {
            RMOJO_FILE_READ
        } else {
            MOJO_FILE_READ
        });
    }
    if writer {
        if mode == "rmojo" {
            r[0].1.push_str(RMOJO_FILE_WRITE);
        } else {
            r[0].1
                .insert_str(0, "from std import os\nfrom std.pathlib import Path\n");
            r[0].1.push_str(MOJO_FILE_WRITE);
        }
    }
    if report {
        r[0].1.push_str(MOJO_WRITE_REPORT);
    }
    if file_list {
        if !writer {
            r[0].1
                .insert_str(0, "from std import os\nfrom std.pathlib import Path\n");
        }
        r[0].1.push_str(MOJO_FILES);
    }
    MOJO.with(|m| m.set(false));
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(pl2pl_rmojo)]
    #[test]
    fn embedded_util_io() {
        let generated = rust2mojo_io(include_str!("util.rs"), "util.rs", &mut vec![], "rmojo");
        let program = generated[0].1.clone() + r#"
def main() raises:
    var text = read("input.txt")
    var items = List[String]()
    items.append(String(line_of(text, 5)))
    items.append(text)
    write_report("out", "util", items)
"#;
        let source = rmojo::mojo_syntax::to_python(&program).unwrap();
        let inputs = || std::collections::HashMap::from([
            ("input.txt".to_owned(), "東\r\n京".as_bytes().to_vec()),
        ]);
        let denied = rmojo::run_source(&source).unwrap_err();
        assert!(denied.contains("PermissionError"), "{denied}");
        let denied = rmojo::run_source_with_files(&source, inputs()).unwrap_err();
        assert!(denied.contains("PermissionError"), "{denied}");
        let output = std::cell::RefCell::new(Vec::new());
        let writer = |base: &str, rel: &str, text: &str| {
            assert_eq!((base, rel), ("out", "PL2PL-REPORT.md"));
            output.borrow_mut().push(text.to_owned());
            Ok(())
        };
        rmojo::run_source_with_io(&source, inputs(), Some(&writer)).unwrap();
        let fail = |_: &str, _: &str, _: &str| Err("output denied by host".to_owned());
        let err = rmojo::run_source_with_io(&source, inputs(), Some(&fail)).unwrap_err();
        assert!(err.contains("output denied by host"), "{err}");
        let invalid = std::collections::HashMap::from([
            ("input.txt".to_owned(), vec![0xc3, 0xa9, 0xff, b'\n', b'A']),
        ]);
        rmojo::run_source_with_io(&source, invalid, Some(&writer)).unwrap();
        assert_eq!(output.into_inner(), [
            "# pl2pl レポート / report (util)\n\n項目数 / items: 2\n\n- 2\n- 東\n京\n",
            "# pl2pl レポート / report (util)\n\n項目数 / items: 2\n\n- 2\n- ???\nA\n",
        ]);
    }

    #[test]
    fn files_requires_exact_body_and_native_mode() {
        let src = include_str!("util.rs");
        let changed = src.replace("v.sort_by", "v.reverse(); v.sort_by");
        let duplicate = format!("{src}\n{src}");
        for (input, mode) in [
            (src, ""),
            (src, "rmojo"),
            (&changed, "1"),
            (&duplicate, "1"),
        ] {
            let mut rep = vec![];
            let out = rust2mojo_io(input, "util.rs", &mut rep, mode);
            assert!(!out[0].1.contains("def files("));
            assert!(rep.iter().any(|s| s.ends_with("omitted function: files")));
        }
    }

    #[test]
    fn native_file_reader_is_opt_in_and_checks_the_body() {
        let src = include_str!("util.rs");
        let mut rep = vec![];
        let out = rust2mojo_io(src, "util.rs", &mut rep, "1");
        assert!(out[0].1.contains(MOJO_FILE_READ));
        assert!(out[0].1.contains("def line_of("));
        assert!(!rep.iter().any(|s| s.contains("fs::read")));
        assert_eq!(out[0].1.matches("def files(").count(), 1);
        assert_eq!(rep.len(), 1, "{rep:?}");
        assert!(rep[0].ends_with("omitted function: rxc"));
        assert!(!native_reader(&src.replace("'?'", "'!'")));
        assert!(rust2mojo_io(src, "util.rs", &mut vec![], "rmojo")[0]
            .1
            .contains(RMOJO_FILE_READ));
        assert!(!rust2mojo_io(src, "util.rs", &mut vec![], "")[0]
            .1
            .contains("read_bytes()"));
    }

    #[test]
    fn file_writer_preserves_opt_in_and_rejects_changed_bodies() {
        let src = include_str!("util.rs");
        assert!(!native_writer(&src.replace("create_dir_all", "create_dir")));
        for (mode, expected) in [("1", MOJO_FILE_WRITE), ("rmojo", RMOJO_FILE_WRITE)] {
            let result = rust2mojo_io(src, "util.rs", &mut vec![], mode);
            assert!(result[0].1.contains(expected));
        }
        let default = rust2mojo_io(src, "util.rs", &mut vec![], "");
        assert!(!default[0].1.contains("def write("));
    }

    #[test]
    fn report_requires_the_original_writer_and_layout() {
        let src = include_str!("util.rs");
        for mode in ["1", "rmojo"] {
            let mut rep = vec![];
            let out = rust2mojo_io(src, "util.rs", &mut rep, mode);
            assert!(out[0].1.contains(MOJO_WRITE_REPORT));
            for changed in [
                src.replace("create_dir_all", "create_dir"),
                src.replace("PL2PL-REPORT.md", "other.md"),
                src.replace("項目数", "件数"),
            ] {
                rep.clear();
                let out = rust2mojo_io(&changed, "util.rs", &mut rep, mode);
                assert!(!out[0].1.contains(MOJO_WRITE_REPORT));
                assert!(rep
                    .iter()
                    .any(|s| s.ends_with("omitted function: write_report")));
            }
        }
        let out = rust2mojo_io(src, "util.rs", &mut vec![], "");
        assert!(!out[0].1.contains(MOJO_WRITE_REPORT));
    }

    #[test]
    fn c_integer_division_and_casts() {
        let src = "#include <stdio.h>\nint main(void) {\n    int a = -7;\n    int q = a / 2;\n    int r = a % 2;\n    double d = (double)a / 2.0;\n    q += 1;\n    printf(\"%d %d %.1f\\n\", q, r, d);\n    return 0;\n}\n";
        let mut rep = vec![];
        let t = &c2py(src, "a.c", &mut rep)[0].1;
        for w in [
            "q = _idiv(a, 2)",
            "r = _imod(a, 2)",
            "d = float(a) / 2.0",
            "q += 1",
            "print(\"%d %d %.1f\" % (q, r, d))",
        ] {
            assert!(t.contains(w), "missing {w}\n{t}");
        }
    }
    #[test]
    fn unsupported_expression_fails_loudly() {
        let mut rep = vec![];
        let src = "int main(void) {\n    int a = rand();\n    return 0;\n}\n";
        let t = &c2py(src, "a.c", &mut rep)[0].1;
        assert!(
            t.contains("raise NotImplementedError") && !rep.is_empty(),
            "{t}"
        );
    }
    #[test]
    fn unsupported_elif_raises_when_reached() {
        let mut rep = vec![];
        let src = "int main(void) {\n    int a = 1;\n    if (a == 0) {\n        a = 2;\n    } else if (rand()) {\n        a = 3;\n    }\n    return 0;\n}\n";
        let t = &c2py(src, "a.c", &mut rep)[0].1;
        assert!(
            t.contains("elif _todo(") && t.contains("def _todo(") && !rep.is_empty(),
            "{t}"
        );
    }
    #[test]
    fn loop_changing_its_bound_is_flagged() {
        let mut rep = vec![];
        let src = "int main(void) {\n    int n = 5;\n    for (int i = 0; i < n; i++) {\n        n -= 1;\n    }\n    return 0;\n}\n";
        let t = &c2py(src, "a.c", &mut rep)[0].1;
        assert!(
            t.contains("raise NotImplementedError") && !rep.is_empty(),
            "{t}"
        );
        let mut other = vec![];
        let sts = mini::c_program(src, "a.c", &mut other).remove(0).3;
        assert_eq!(
            mini::guard_bounds(&sts, "c2go", &mut other).len(),
            sts.len()
        );
    }
    #[test]
    fn fixed_arrays() {
        let mut rep = vec![];
        let src = "int main(void) {\n    int a[4] = {7, 8};\n    for (int i = 0; i < 4; i++) {\n        a[i] /= 2;\n    }\n    return 0;\n}\n";
        let t = &c2py(src, "a.c", &mut rep)[0].1;
        assert!(
            t.contains("a = [7, 8] + [0] * 2")
                && t.contains("a[i] = _idiv(a[i], 2)")
                && rep.is_empty(),
            "{t}\n{rep:?}"
        );
    }
    #[test]
    fn comparison_nesting_keeps_parentheses() {
        let mut c = Ctx::default();
        c.vars.insert("a".into(), Ty::Int);
        assert_eq!(
            expr("(a < 2) == (a > 0)", &mut c).unwrap().0,
            "(a < 2) == (a > 0)"
        );
        assert_eq!(expr("(a == 1) & 1", &mut c).unwrap().0, "(a == 1) & 1");
        assert_eq!(
            expr("a - (a - 1) * 2", &mut c).unwrap().0,
            "a - (a - 1) * 2"
        );
    }
}

#[cfg(test)]
mod unit_enum_tests {
    #[test]
    fn unit_enum_becomes_constants() {
        let src = "#[derive(PartialEq)]\nenum V {\n    A,\n    B,\n}\nfn pick(n: i64) -> V {\n    if n > 0 {\n        return V::B;\n    }\n    V::A\n}\nfn main() {\n    if pick(1) == V::B {\n        println!(\"ok\");\n    }\n}\n";
        let out = super::rust2py(src, "t.rs", &mut vec![]).remove(0).1;
        assert!(out.contains("V_B = 1"), "{out}");
        assert!(out.contains("return V_B"), "{out}");
        assert!(!out.contains("NotImplementedError"), "{out}");
    }
}
