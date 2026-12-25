//! Go 出力の型変換。C は int と double を自動で昇格するが Go はしないので、式を構文解析して
//! 必要な所にだけ `float64(..)` などを入れる。変換が要らない式や型が分からない式は、元の書き方の
//! まま(後者は Go のビルドエラーになる)。
use crate::emit_go::{go_expr, go_ty};
use crate::emit_py::{parse, Ex};
use crate::mini::{St, Ty, Unit};
use std::collections::HashMap;

/// 関数名 → (引数の型。配列は `None`、戻り値の型)
pub(crate) type Sigs = HashMap<String, (Vec<Option<Ty>>, Option<Ty>)>;

pub(crate) struct Types<'a> {
    sigs: &'a Sigs,
    /// 同じ名前が違う型で宣言されたものは `None`(変換しない)。
    vars: HashMap<String, Option<Ty>>,
    pub ret: Option<Ty>,
}

/// (Go の式, 型。`None` は型を持たない整数定数, Go の優先順位)
type Out = (String, Option<Ty>, u8);

const ATOM: u8 = 20;

fn rank(t: Ty) -> u8 {
    match t {
        Ty::Int => 1,
        Ty::Long => 2,
        Ty::Double => 3,
        _ => 0,
    }
}

/// `o` を型 `want` にする。型を持たない定数はそのまま。
/// 比較の結果と数値は、C と同じく 0 / 1 と「0 以外は真」で行き来させる。
fn convert(o: Out, want: Ty, changed: &mut bool) -> Out {
    if want == Ty::Bool && o.1 != Some(Ty::Bool) && o.1 != Some(Ty::Str) {
        *changed = true;
        return (format!("{} != 0", wrap(o, 4)), Some(Ty::Bool), 3);
    }
    if o.1 == Some(Ty::Bool) && rank(want) > 0 {
        *changed = true;
        let v = format!("b2i({})", o.0);
        let v = if want == Ty::Int {
            v
        } else {
            format!("{}({v})", go_ty(want))
        };
        return (v, Some(want), ATOM);
    }
    match o.1 {
        Some(t) if t != want && rank(t) > 0 && rank(want) > 0 => {
            *changed = true;
            (format!("{}({})", go_ty(want), o.0), Some(want), ATOM)
        }
        _ => o,
    }
}

fn wrap(o: Out, min: u8) -> String {
    if o.2 < min {
        format!("({})", o.0)
    } else {
        o.0
    }
}

/// Go の二項演算子の優先順位(C と違い、`<< >> &` は `*` と、`| ^` は `+` と同じ)。
fn prec(op: &str) -> u8 {
    match op {
        "*" | "/" | "%" | "<<" | ">>" | "&" => 5,
        "+" | "-" | "|" | "^" => 4,
        "&&" => 2,
        "||" => 1,
        _ => 3,
    }
}

impl<'a> Types<'a> {
    pub fn signatures(units: &[Unit]) -> Sigs {
        // `mini::lower_args` が使う補助関数も型を持つ
        let args = [
            ("pl_len", vec![Some(Ty::Str)], Ty::Int),
            ("pl_cat", vec![Some(Ty::Str), Some(Ty::Str)], Ty::Str),
            ("pl_itoa", vec![Some(Ty::Int)], Ty::Str),
            ("pl_fmtd", vec![Some(Ty::Str), Some(Ty::Int)], Ty::Str),
            ("pl_fmtl", vec![Some(Ty::Str), Some(Ty::Long)], Ty::Str),
            ("pl_fmtf", vec![Some(Ty::Str), Some(Ty::Double)], Ty::Str),
            ("pl_fmtx", vec![Some(Ty::Str), Some(Ty::Int)], Ty::Str),
            ("pl_fmtlx", vec![Some(Ty::Str), Some(Ty::Long)], Ty::Str),
            ("pl_chr", vec![Some(Ty::Int)], Ty::Str),
            ("pl_char", vec![Some(Ty::Int)], Ty::Int),
            ("pl_getchar", vec![], Ty::Int),
            ("pl_skip", vec![], Ty::Int),
            ("pl_word", vec![Some(Ty::Int)], Ty::Str),
            ("pl_more", vec![], Ty::Int),
            ("pl_fgets", vec![Some(Ty::Int)], Ty::Str),
            ("pl_chomp", vec![Some(Ty::Str)], Ty::Str),
            ("pl_stoi", vec![Some(Ty::Str)], Ty::Int),
            ("pl_pad", vec![Some(Ty::Str), Some(Ty::Int)], Ty::Str),
            ("pl_trunc", vec![Some(Ty::Str), Some(Ty::Int)], Ty::Str),
            ("pl_argc", vec![], Ty::Int),
            ("pl_atoi", vec![Some(Ty::Int)], Ty::Int),
            ("pl_atof", vec![Some(Ty::Int)], Ty::Double),
            ("pl_arg", vec![Some(Ty::Int)], Ty::Str),
        ];
        units
            .iter()
            .map(|(n, params, ret, _)| {
                let p = params
                    .iter()
                    .map(|(p, t)| (!p.ends_with("[]")).then_some(*t))
                    .collect();
                (n.clone(), (p, *ret))
            })
            .chain(
                args.into_iter()
                    .map(|(n, p, r)| (n.to_string(), (p, Some(r)))),
            )
            .collect()
    }

    pub fn new(sigs: &'a Sigs, params: &[(String, Ty)], ret: Option<Ty>, sts: &[St]) -> Self {
        let mut t = Types {
            sigs,
            vars: HashMap::new(),
            ret,
        };
        for (p, ty) in params {
            t.declare(p.trim_end_matches("[]"), *ty);
        }
        for s in sts {
            match s {
                St::Decl { name, ty, .. }
                | St::Array { name, ty, .. }
                | St::Grid { name, ty, .. } => t.declare(name, *ty),
                // 先に `long` で宣言した変数を数える場合は、その型のまま
                St::For { var, .. } => {
                    t.vars.entry(var.clone()).or_insert(Some(Ty::Int));
                }
                _ => {}
            }
        }
        t
    }

    /// `enum` の定数は整数として扱う。
    pub fn constants(&mut self, consts: &[(String, i64)]) {
        for (n, _) in consts {
            self.declare(n, Ty::Int);
        }
    }

    fn declare(&mut self, name: &str, ty: Ty) {
        let e = self.vars.entry(name.to_string()).or_insert(Some(ty));
        if *e != Some(ty) {
            *e = None;
        }
    }

    /// `for` で数える変数の型。分からなければ `int`。
    pub fn counter(&self, name: &str) -> Ty {
        self.var(name).unwrap_or(Ty::Int)
    }

    fn var(&self, name: &str) -> Option<Ty> {
        self.vars.get(name).copied().flatten()
    }

    fn render(&self, e: &Ex, fix: bool, changed: &mut bool) -> Option<Out> {
        Some(match e {
            Ex::Atom(s, t) => match t {
                Ty::Bool => (s.to_lowercase(), Some(Ty::Bool), ATOM),
                Ty::Int => (s.clone(), None, ATOM),
                Ty::Double if fix => (format!("float64({s})"), Some(Ty::Double), ATOM),
                t => (s.clone(), Some(*t), ATOM),
            },
            Ex::Name(n) => (n.clone(), Some(self.var(n)?), ATOM),
            Ex::Index(n, idx) => {
                let t = self.var(n)?;
                let mut s = n.clone();
                for i in idx {
                    s = format!("{s}[{}]", self.render(i, fix, changed)?.0);
                }
                (s, Some(t), ATOM)
            }
            Ex::Call(f, args) => {
                let (params, ret) = self.sigs.get(f)?;
                if params.len() != args.len() {
                    return None;
                }
                let mut v = vec![];
                for (a, p) in args.iter().zip(params) {
                    v.push(match (a, p) {
                        (Ex::Name(n), None) => n.clone(),
                        (a, Some(p)) => convert(self.render(a, fix, changed)?, *p, changed).0,
                        _ => return None,
                    });
                }
                // 戻り値の無い関数の呼び出し(文)でも、引数の型はそろえる
                (format!("{f}({})", v.join(", ")), *ret, ATOM)
            }
            Ex::Cast(t, x) => {
                // C の `(int)x` の文字のままでは Go の型にならないので、必ず木から組み立てる
                *changed = true;
                // Go は小数の定数を整数型へ変換できないので、C と同じく 0 の方向へ切り捨てた値にする
                let constant = match &**x {
                    Ex::Atom(v, Ty::Double) => v.parse::<f64>().ok(),
                    Ex::Un("-", v) => match &**v {
                        Ex::Atom(v, Ty::Double) => v.parse::<f64>().ok().map(|v| -v),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(v) = constant.filter(|_| matches!(t, Ty::Int | Ty::Long)) {
                    *changed = true;
                    return Some((
                        format!("{}({})", go_ty(*t), v.trunc() as i64),
                        Some(*t),
                        ATOM,
                    ));
                }
                let o = self.render(x, fix, changed)?;
                if o.1 == Some(Ty::Bool) {
                    *changed = true;
                    return Some(convert(o, *t, changed));
                }
                (format!("{}({})", go_ty(*t), o.0), Some(*t), ATOM)
            }
            Ex::Un(op, x) => {
                let mut o = self.render(x, fix, changed)?;
                if *op == "!" && o.1 != Some(Ty::Bool) {
                    *changed = true;
                    return Some((format!("{} == 0", wrap(o, 4)), Some(Ty::Bool), 3));
                }
                if *op != "!" && o.1 == Some(Ty::Bool) {
                    o = convert(o, Ty::Int, changed);
                }
                let t = o.1;
                // ビット反転は、Go では `^`
                let op = if *op == "~" {
                    *changed = true;
                    "^"
                } else {
                    *op
                };
                (format!("{op}{}", wrap(o, 6)), t, 6)
            }
            Ex::Bin(op, l, r) => {
                let (mut l, mut r) = (self.render(l, fix, changed)?, self.render(r, fix, changed)?);
                let p = prec(op);
                let logic = matches!(*op, "&&" | "||");
                let shift = matches!(*op, "<<" | ">>");
                // Go は `& << >>` が `+ -` より強く、C と違う。元の文字列を使わず、木から括弧を付け直す
                if matches!(*op, "<<" | ">>" | "&" | "|" | "^") {
                    *changed = true;
                }
                let mixed = (l.1 == Some(Ty::Bool)) != (r.1 == Some(Ty::Bool));
                if logic {
                    l = convert(l, Ty::Bool, changed);
                    r = convert(r, Ty::Bool, changed);
                } else if p != 3 || mixed {
                    if l.1 == Some(Ty::Bool) {
                        l = convert(l, Ty::Int, changed);
                    }
                    if r.1 == Some(Ty::Bool) {
                        r = convert(r, Ty::Int, changed);
                    }
                }
                let mut t = l.1;
                if !logic && !shift {
                    let top = [l.1, r.1].into_iter().flatten().max_by_key(|t| rank(*t));
                    if let Some(top) = top {
                        l = convert(l, top, changed);
                        r = convert(r, top, changed);
                    }
                    t = top;
                }
                if p == 3 || logic {
                    t = Some(Ty::Bool);
                }
                (format!("{} {op} {}", wrap(l, p), wrap(r, p + 1)), t, p)
            }
        })
    }

    /// 式を Go にする。`want` は代入先などの型。
    pub fn expr(&self, src: &str, want: Option<Ty>) -> String {
        // 小数の定数が 2 つ以上ある式は float64 に固定する(`go_expr` と同じ理由)
        let fix = regex::Regex::new(r"\d+\.\d*")
            .unwrap()
            .find_iter(src)
            .count()
            >= 2;
        let mut changed = false;
        let out = parse(src).and_then(|e| self.render(&e, fix, &mut changed));
        let out = out.map(|o| match want {
            Some(w) => convert(o, w, &mut changed),
            None => o,
        });
        match out {
            Some(o) if changed => o.0,
            _ => go_expr(src),
        }
    }

    /// 表示する値。比較の結果は C と同じく 0 / 1 にする。
    pub fn value(&self, src: &str, ty: Ty) -> String {
        let found = parse(src)
            .and_then(|e| self.render(&e, false, &mut false))
            .and_then(|o| o.1);
        self.expr(src, (found == Some(Ty::Bool)).then_some(ty))
    }

    /// 代入。整数に小数を `+=` する場合は、C と同じく小数で計算してから切り捨てる。
    pub fn assign(&self, lhs: &str, op: &str, rhs: &str) -> String {
        let ty_of = |s: &str| {
            parse(s)
                .and_then(|e| self.render(&e, false, &mut false))
                .and_then(|o| o.1)
        };
        let (l, r) = (ty_of(lhs), ty_of(rhs));
        match (l, r) {
            (Some(l @ (Ty::Int | Ty::Long)), Some(Ty::Double)) if !op.is_empty() => {
                let t = go_ty(l);
                format!("{lhs} = {t}(float64({lhs}) {op} {})", self.operand(rhs))
            }
            _ => format!("{lhs} {op}= {}", self.expr(rhs, l)),
        }
    }

    /// 二項演算の右辺に置く式(二項式なら括弧で囲む)。
    fn operand(&self, src: &str) -> String {
        let s = self.expr(src, Some(Ty::Double));
        match parse(src) {
            Some(Ex::Bin(..)) if !s.starts_with("float64(") => format!("({s})"),
            _ => s,
        }
    }
}
