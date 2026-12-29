//! rust2py の予備の式変換: 文字列・配列・よく使うメソッドだけを、意味が変わらないと分かる場合に直す。
//! Fallback expression translator for rust2py: strings, lists and common methods, only when the
//! meaning is certain. Anything else returns None and stays a TODO.

use super::{py_name, quote, Ctx};
use crate::mini::Ty;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    One(Ty),
    List(Ty),
}

const ATOM: u8 = 20;
const INT: Kind = Kind::One(Ty::Int);
const STR: Kind = Kind::One(Ty::Str);
const BOOL: Kind = Kind::One(Ty::Bool);

fn lex(s: &str) -> Option<Vec<String>> {
    let re = crate::util::rxc(
        r#"^(\s+|"(?:[^"\\]|\\["\\nrt])*"|\d+\.\d+|\d+|[A-Za-z_]\w*!?|::|&&|\|\||==|!=|<=|>=|[-+*<>!&.,()\[\]])"#,
    )
    .ok()?;
    let (mut out, mut rest) = (vec![], s);
    while !rest.is_empty() {
        let token = re.find(rest)?.as_str();
        if !token.trim().is_empty() {
            out.push(token.to_string());
        }
        rest = &rest[token.len()..];
    }
    Some(out)
}

struct P<'a> {
    t: Vec<String>,
    i: usize,
    c: &'a Ctx,
}

type Val = (String, Kind, u8);

impl P<'_> {
    fn peek(&self) -> &str {
        self.t.get(self.i).map(String::as_str).unwrap_or("")
    }
    fn eat(&mut self, s: &str) -> bool {
        let hit = self.peek() == s;
        if hit {
            self.i += 1;
        }
        hit
    }
    fn wrap(v: &Val, min: u8) -> String {
        if v.2 < min {
            format!("({})", v.0)
        } else {
            v.0.clone()
        }
    }
    fn binary(&mut self, level: usize) -> Option<Val> {
        const LEVELS: [&[&str]; 5] = [
            &["||"],
            &["&&"],
            &["==", "!=", "<", ">", "<=", ">="],
            &["+", "-"],
            &["*"],
        ];
        if level == LEVELS.len() {
            return self.unary();
        }
        let mut l = self.binary(level + 1)?;
        while LEVELS[level].contains(&self.peek()) {
            let op = self.peek().to_string();
            self.i += 1;
            let r = self.binary(level + 1)?;
            let number = |k: Kind| matches!(k, Kind::One(Ty::Int | Ty::Long | Ty::Double));
            let same = l.1 == r.1 || (number(l.1) && number(r.1));
            let (py, p, kind) = match op.as_str() {
                "||" | "&&" if l.1 == BOOL && r.1 == BOOL => {
                    let (py, p) = if op == "||" { ("or", 1) } else { ("and", 2) };
                    (py.to_string(), p, BOOL)
                }
                "==" | "!=" if same => (op.clone(), 5, BOOL),
                "<" | ">" | "<=" | ">=" if same && l.1 != BOOL => (op.clone(), 5, BOOL),
                "+" if number(l.1) && number(r.1) || l.1 == STR && r.1 == STR => {
                    (op.clone(), 10, l.1)
                }
                "-" if number(l.1) && number(r.1) => (op.clone(), 10, l.1),
                "*" if number(l.1) && number(r.1) => (op.clone(), 11, l.1),
                _ => return None,
            };
            // Python は比較が連鎖するので、比較の入れ子は括弧で囲む
            let left = Self::wrap(&l, if p == 5 { p + 1 } else { p });
            l = (format!("{left} {py} {}", Self::wrap(&r, p + 1)), kind, p);
        }
        Some(l)
    }
    fn unary(&mut self) -> Option<Val> {
        if self.eat("&") {
            return self.unary();
        }
        if self.eat("!") {
            let v = self.unary()?;
            return (v.1 == BOOL).then(|| (format!("not {}", Self::wrap(&v, 4)), BOOL, 3));
        }
        if self.eat("-") {
            let v = self.unary()?;
            return matches!(v.1, Kind::One(Ty::Int | Ty::Long | Ty::Double))
                .then(|| (format!("-{}", Self::wrap(&v, 12)), v.1, 12));
        }
        let mut v = self.primary()?;
        while self.eat(".") {
            v = self.method(v)?;
        }
        Some(v)
    }
    fn items(&mut self, close: &str) -> Option<Vec<Val>> {
        let mut out = vec![];
        while !self.eat(close) {
            out.push(self.binary(0)?);
            if !self.eat(",") && self.peek() != close {
                return None;
            }
        }
        Some(out)
    }
    fn primary(&mut self) -> Option<Val> {
        let t = self.peek().to_string();
        self.i += 1;
        let first = t.chars().next()?;
        if first == '"' {
            return Some((t, STR, ATOM));
        }
        if first.is_ascii_digit() {
            let ty = if t.contains('.') { Ty::Double } else { Ty::Int };
            return Some((t, Kind::One(ty), ATOM));
        }
        match t.as_str() {
            "true" => return Some(("True".into(), BOOL, ATOM)),
            "false" => return Some(("False".into(), BOOL, ATOM)),
            "(" => {
                let v = self.binary(0)?;
                return self.eat(")").then_some((format!("({})", v.0), v.1, ATOM));
            }
            "vec!" => {
                if !self.eat("[") {
                    return None;
                }
                let items = self.items("]")?;
                let Kind::One(ty) = items.first()?.1 else {
                    return None;
                };
                if items.iter().any(|x| x.1 != Kind::One(ty)) {
                    return None;
                }
                let all: Vec<&str> = items.iter().map(|x| x.0.as_str()).collect();
                return Some((format!("[{}]", all.join(", ")), Kind::List(ty), ATOM));
            }
            "String" if self.eat("::") => {
                if self.eat("new") {
                    return (self.eat("(") && self.eat(")")).then(|| (quote(""), STR, ATOM));
                }
                if !(self.eat("from") && self.eat("(")) {
                    return None;
                }
                let v = self.binary(0)?;
                return (v.1 == STR && self.eat(")")).then_some(v);
            }
            _ => {}
        }
        if !(first.is_alphabetic() || first == '_') || t.ends_with('!') {
            return None;
        }
        if self.eat("(") {
            let ty = *self.c.funcs.get(&t)?;
            let args: Vec<String> = self.items(")")?.into_iter().map(|a| a.0).collect();
            return Some((
                format!("{}({})", py_name(&t), args.join(", ")),
                Kind::One(ty),
                ATOM,
            ));
        }
        if let Some(ty) = self.c.arrays.get(&t) {
            return (!self.c.grids.contains(&t)).then(|| (py_name(&t), Kind::List(*ty), ATOM));
        }
        let ty = *self.c.vars.get(&t)?;
        Some((py_name(&t), Kind::One(ty), ATOM))
    }
    fn method(&mut self, v: Val) -> Option<Val> {
        let name = self.peek().to_string();
        self.i += 1;
        if !self.eat("(") {
            return None;
        }
        let args = self.items(")")?;
        let x = Self::wrap(&v, ATOM);
        let list = matches!(v.1, Kind::List(_));
        Some(match (name.as_str(), v.1, args.as_slice()) {
            ("to_string" | "to_owned", STR, []) | ("clone", _, []) => v,
            ("to_string", INT, []) => (format!("str({})", v.0), STR, ATOM),
            // Rust の String::len はバイト数
            ("len", STR, []) => (format!("len({x}.encode())"), INT, ATOM),
            ("len", _, []) if list => (format!("len({x})"), INT, ATOM),
            ("chars", STR, []) if self.eat(".") => {
                (self.eat("count") && self.eat("(") && self.eat(")"))
                    .then(|| (format!("len({x})"), INT, ATOM))?
            }
            ("is_empty", STR, []) => (format!("{x} == \"\""), BOOL, 5),
            ("is_empty", _, []) if list => (format!("len({x}) == 0"), BOOL, 5),
            ("starts_with", STR, [a]) if a.1 == STR => {
                (format!("{x}.startswith({})", a.0), BOOL, ATOM)
            }
            ("ends_with", STR, [a]) if a.1 == STR => {
                (format!("{x}.endswith({})", a.0), BOOL, ATOM)
            }
            ("contains", STR, [a]) if a.1 == STR => {
                (format!("{} in {x}", Self::wrap(a, 6)), BOOL, 5)
            }
            ("contains", Kind::List(ty), [a]) if a.1 == Kind::One(ty) => {
                (format!("{} in {x}", Self::wrap(a, 6)), BOOL, 5)
            }
            ("to_lowercase", STR, []) => (format!("{x}.lower()"), STR, ATOM),
            ("to_uppercase", STR, []) => (format!("{x}.upper()"), STR, ATOM),
            ("replace", STR, [a, b]) if a.1 == STR && b.1 == STR => {
                (format!("{x}.replace({}, {})", a.0, b.0), STR, ATOM)
            }
            _ => return None,
        })
    }
}

/// Python の式と型。分からなければ None。
pub(super) fn translate(src: &str, c: &Ctx) -> Option<(String, Kind)> {
    let mut p = P {
        t: lex(src.trim().trim_end_matches(';'))?,
        i: 0,
        c,
    };
    let v = p.binary(0)?;
    (p.i == p.t.len()).then_some((v.0, v.1))
}
