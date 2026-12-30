//! rust2py の構文木版。`syn` で Rust を読み、意味が変わらないと分かる文だけを Python へ直す。
//! 直せない文はその場で NotImplementedError にする(黙って落とさない)。
//! AST-based rust2py: statements are translated only when the meaning is certain.

use std::collections::{BTreeSet, HashMap, HashSet};
use syn::punctuated::Punctuated;
use syn::{BinOp, Expr, Lit, Pat, Stmt, UnOp};

#[derive(Clone, PartialEq, Debug)]
enum T {
    Int,
    Float,
    Bool,
    Str,
    Unit,
    List(Box<T>),
    Dict(Box<T>, Box<T>),
    Set(Box<T>),
    Tuple(Vec<T>),
    Opt(Box<T>),
    Res(Box<T>, Box<T>),
    Named(String),
    /// Mutex / RwLock(中身を直接持つ)
    Lock(Box<T>),
    Guard(Box<T>),
    Unknown,
}

fn list(t: T) -> T {
    T::List(Box::new(t))
}

type R<V> = Result<V, String>;

fn no<V>(why: impl Into<String>) -> R<V> {
    Err(why.into())
}

#[derive(Default)]
struct Module {
    structs: HashMap<String, Vec<(String, T)>>,
    copy: HashSet<String>,
    /// `#[derive(Debug)]` の型(手書きの Debug は出力が分からないので扱わない)
    debug: HashSet<String>,
    enums: HashMap<String, Vec<(String, Vec<(String, T)>)>>,
    /// "name" or "Type::name" → (引数の型, 戻り値, self を取るか, &mut の値引数があるか)
    funcs: HashMap<String, Sig>,
    consts: HashMap<String, T>,
    /// 変数・欄の名前 → 書かれた整数型(型が食い違う名前は空)
    widths: HashMap<String, String>,
}

#[derive(Clone)]
struct Sig {
    ret: T,
    has_self: bool,
    asynch: bool,
}

pub struct Out {
    pub code: String,
    /// (直せなかった理由)
    pub todos: Vec<String>,
    pub functions: usize,
    pub complete: usize,
}

const RESERVED: &[&str] = &[
    "and", "as", "assert", "async", "await", "class", "def", "del", "elif", "except", "finally",
    "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or",
    "pass", "raise", "try", "while", "with", "yield", "None", "True", "False", "print", "len",
    "str", "int", "float", "list", "dict", "set", "max", "min", "sum", "abs", "range", "map",
    "filter", "type", "id", "input", "open", "format", "enumerate", "zip", "sorted", "any", "all",
    "next", "iter", "hash", "object", "bytes", "bool", "tuple", "match", "case", "copy", "math",
    "sys", "asyncio", "dataclass", "logging", "os", "time", "pathlib", "tempfile", "functools", "itertools",
];

fn py(n: &str) -> String {
    let n = n.trim_start_matches("r#");
    if RESERVED.contains(&n) {
        format!("{n}_")
    } else {
        n.to_string()
    }
}

fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 32 || c == '\u{7f}' => o.push_str(&format!("\\x{:02x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// 型指定の無い `collect()` は、受け側の型(`let` の型や戻り値型)に合わせる。
fn coerce_collect(e: &Expr, v: String, t: T, want: &T) -> (String, T) {
    let plain = matches!(e, Expr::MethodCall(m) if m.method == "collect" && m.turbofish.is_none());
    match (&t, want) {
        (T::List(el), T::Str) if plain && **el == T::Str => (format!("\"\".join({v})"), T::Str),
        (T::List(el), T::Set(_)) if plain => (format!("set({v})"), T::Set(el.clone())),
        _ => (v, t),
    }
}

fn int_bits(name: &str) -> Option<(u32, bool)> {
    let signed = name.starts_with('i');
    let bits = match name.get(1..)? {
        "size" => 64,
        n => n.parse().ok()?,
    };
    (name.starts_with(['i', 'u'])).then_some((bits, signed))
}

fn nonzero_literal(e: &Expr) -> bool {
    matches!(e, Expr::Lit(l) if matches!(&l.lit, syn::Lit::Float(f) if f.base10_parse::<f64>().is_ok_and(|v| v != 0.0)))
}

/// `{:?}` の出力を作る式。整数・真偽値と、それを入れた Vec / Option / タプル。
fn debug_code(v: &str, t: &T, depth: usize, m: &Module) -> Option<String> {
    if depth > 6 {
        return None;
    }
    let inner = format!("_d{depth}");
    Some(match t {
        T::Int => format!("str({v})"),
        T::Float => format!("_fdbg({v})"),
        T::Bool => format!("_show({v})"),
        T::Dict(k, val) => {
            let (key, value) = (format!("_k{depth}"), format!("_v{depth}"));
            let kc = debug_code(&key, k, depth + 1, m)?;
            let vc = debug_code(&value, val, depth + 1, m)?;
            format!("\"{{\" + \", \".join({kc} + \": \" + {vc} for {key}, {value} in {v}.items()) + \"}}\"")
        }
        T::List(e) => {
            let c = debug_code(&inner, e, depth + 1, m)?;
            format!("\"[\" + \", \".join({c} for {inner} in {v}) + \"]\"")
        }
        T::Opt(e) => {
            let c = debug_code(v, e, depth + 1, m)?;
            format!("(\"None\" if {v} is None else \"Some(\" + {c} + \")\")")
        }
        // Rust の {:?} と同じ逃がし方(改行・タブ・引用符・逆斜線)
        T::Str => format!("('\"' + {v}.replace('\\\\', '\\\\\\\\').replace('\"', '\\\\\"').replace('\\n', '\\\\n').replace('\\r', '\\\\r').replace('\\t', '\\\\t') + '\"')"),
        T::Tuple(ts) if ts.len() > 1 => {
            let parts: Option<Vec<String>> = ts
                .iter()
                .enumerate()
                .map(|(i, e)| debug_code(&format!("{v}[{i}]"), e, depth + 1, m))
                .collect();
            format!("(\"(\" + {} + \")\")", parts?.join(" + \", \" + "))
        }
        // 名前付きの欄を持つ構造体: `P { x: 1, y: 2 }`
        // 値を持たない列挙子だけの列挙型: クラス名 `型_列挙子` の後ろが名前
        T::Named(n) if m.enums.get(n).is_some_and(|vs| vs.iter().all(|x| x.1.is_empty())) => {
            m.debug.get(n)?;
            format!("type({v}).__name__[{}:]", n.chars().count() + 1)
        }
        T::Named(n) => {
            m.debug.get(n)?;
            let fields = m.structs.get(n).filter(|f| !f.is_empty())?;
            let mut parts = vec![];
            for (field, ft) in fields {
                if field.starts_with(|c: char| c.is_ascii_digit())
                    || ["from", "class", "def", "global", "lambda", "None", "True", "False", "import", "with", "pass"].contains(&field.as_str())
                {
                    return None;
                }
                let c = debug_code(&format!("{v}.{field}"), ft, depth + 1, m)?;
                parts.push(format!("\"{field}: \" + {c}"));
            }
            format!("(\"{n} {{ \" + {} + \" }}\")", parts.join(" + \", \" + "))
        }
        _ => return None,
    })
}

/// `|a, b| a.x.cmp(&b.x).then(..)` の形を (引数名, [(欄の列, 降順か)]) にする。
fn sort_key(e: &Expr) -> Option<(String, Vec<(Vec<String>, bool)>)> {
    fn chain(mut e: &Expr) -> Option<(String, Vec<String>)> {
        let mut fields = vec![];
        loop {
            match e {
                Expr::Reference(r) => e = &r.expr,
                Expr::Field(f) => {
                    fields.insert(
                        0,
                        match &f.member {
                            syn::Member::Named(n) => n.to_string(),
                            syn::Member::Unnamed(i) => i.index.to_string(),
                        },
                    );
                    e = &f.base;
                }
                Expr::Path(p) => return Some((p.path.get_ident()?.to_string(), fields)),
                _ => return None,
            }
        }
    }
    fn parts(e: &Expr, a: &str, b: &str, out: &mut Vec<(Vec<String>, bool)>) -> Option<()> {
        let Expr::MethodCall(m) = e else { return None };
        if m.method == "unwrap" {
            return parts(&m.receiver, a, b, out);
        }
        if m.args.len() != 1 {
            return None;
        }
        if m.method == "then" {
            parts(&m.receiver, a, b, out)?;
            return parts(&m.args[0], a, b, out);
        }
        if !(m.method == "cmp" || m.method == "partial_cmp") {
            return None;
        }
        let (l, lf) = chain(&m.receiver)?;
        let (r, rf) = chain(&m.args[0])?;
        if lf != rf {
            return None;
        }
        if l == a && r == b {
            out.push((lf, false));
        } else if l == b && r == a {
            out.push((lf, true));
        } else {
            return None;
        }
        Some(())
    }
    let Expr::Closure(c) = e else { return None };
    let names: Vec<String> = c
        .inputs
        .iter()
        .filter_map(|p| match p {
            Pat::Ident(i) => Some(i.ident.to_string()),
            _ => None,
        })
        .collect();
    let [a, b] = names.as_slice() else { return None };
    let mut out = vec![];
    parts(&c.body, a, b, &mut out)?;
    Some((a.clone(), out))
}

/// その場で作ったイテレーターか(変数に持ったものは `next` で状態が進むので扱わない)。
fn fresh_iter(e: &Expr) -> bool {
    matches!(e, Expr::MethodCall(m) if matches!(
        m.method.to_string().as_str(),
        "split" | "split_whitespace" | "lines" | "chars" | "bytes"
    ))
}

fn path_str(p: &syn::Path) -> String {
    p.segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::")
}

fn generic_args(seg: &syn::PathSegment) -> Vec<&syn::Type> {
    match &seg.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|a| match a {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => vec![],
    }
}

fn ty(t: &syn::Type, me: Option<&str>) -> T {
    match t {
        syn::Type::Reference(r) => ty(&r.elem, me),
        syn::Type::Paren(r) => ty(&r.elem, me),
        syn::Type::Slice(s) => list(ty(&s.elem, me)),
        syn::Type::Array(a) => list(ty(&a.elem, me)),
        syn::Type::Tuple(t) if t.elems.is_empty() => T::Unit,
        syn::Type::Tuple(t) => T::Tuple(t.elems.iter().map(|x| ty(x, me)).collect()),
        // `impl Into<String>` / `impl AsRef<str>` は文字列として扱う
        syn::Type::ImplTrait(i) => {
            let textual = i.bounds.iter().any(|b| {
                let syn::TypeParamBound::Trait(t) = b else {
                    return false;
                };
                t.path.segments.last().is_some_and(|s| {
                    matches!(s.ident.to_string().as_str(), "Into" | "AsRef")
                        && generic_args(s)
                            .first()
                            .is_some_and(|a| ty(a, me) == T::Str)
                })
            });
            if textual {
                T::Str
            } else {
                T::Unknown
            }
        }
        syn::Type::Path(p) => {
            let Some(seg) = p.path.segments.last() else {
                return T::Unknown;
            };
            let name = seg.ident.to_string();
            let a = generic_args(seg);
            let arg = |i: usize| a.get(i).map(|x| ty(x, me)).unwrap_or(T::Unknown);
            match name.as_str() {
                "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
                | "u128" | "usize" => T::Int,
                "f32" | "f64" => T::Float,
                "bool" => T::Bool,
                "str" | "String" | "char" => T::Str,
                "Vec" | "VecDeque" => list(arg(0)),
                "Box" | "Arc" | "Rc" => arg(0),
                "Mutex" | "RwLock" => T::Lock(Box::new(arg(0))),
                "HashMap" | "BTreeMap" => T::Dict(Box::new(arg(0)), Box::new(arg(1))),
                "HashSet" | "BTreeSet" => T::Set(Box::new(arg(0))),
                "Option" => T::Opt(Box::new(arg(0))),
                "Result" => T::Res(Box::new(arg(0)), Box::new(arg(1))),
                "PathBuf" | "Path" => T::Named("Path".into()),
                "Self" => me.map_or(T::Unknown, |m| T::Named(m.into())),
                _ => T::Named(name),
            }
        }
        _ => T::Unknown,
    }
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && a.parse_args::<syn::Ident>().is_ok_and(|i| i == "test"))
    })
}

fn derives(attrs: &[syn::Attribute], what: &str) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("derive")
            && a.parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
                .is_ok_and(|l| l.iter().any(|p| p.is_ident(what)))
    })
}

fn sig(s: &syn::Signature, me: Option<&str>) -> Sig {
    Sig {
        ret: match &s.output {
            syn::ReturnType::Default => T::Unit,
            syn::ReturnType::Type(_, t) => ty(t, me),
        },
        has_self: s.receiver().is_some(),
        asynch: s.asyncness.is_some(),
    }
}

fn collect(items: &[syn::Item], m: &mut Module) {
    for it in items {
        match it {
            syn::Item::Struct(s) => {
                let fields = s
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, f)| {
                        let n = f
                            .ident
                            .as_ref()
                            .map_or(format!("_{i}"), |n| py(&n.to_string()));
                        (n, ty(&f.ty, None))
                    })
                    .collect();
                let name = s.ident.to_string();
                if derives(&s.attrs, "Copy") {
                    m.copy.insert(name.clone());
                }
                if derives(&s.attrs, "Debug") {
                    m.debug.insert(name.clone());
                }
                m.structs.insert(name, fields);
            }
            syn::Item::Enum(e) => {
                let vs = e
                    .variants
                    .iter()
                    .map(|v| {
                        (
                            v.ident.to_string(),
                            v.fields
                                .iter()
                                .enumerate()
                                .map(|(i, f)| {
                                    let n = f
                                        .ident
                                        .as_ref()
                                        .map_or(format!("_{i}"), |n| py(&n.to_string()));
                                    (n, ty(&f.ty, None))
                                })
                                .collect(),
                        )
                    })
                    .collect();
                if derives(&e.attrs, "Debug") {
                    m.debug.insert(e.ident.to_string());
                }
                m.enums.insert(e.ident.to_string(), vs);
            }
            syn::Item::Fn(f) if !is_test(&f.attrs) => {
                m.funcs
                    .insert(f.sig.ident.to_string(), sig(&f.sig, None));
            }
            syn::Item::Impl(i) => {
                let T::Named(me) = ty(&i.self_ty, None) else {
                    continue;
                };
                for x in &i.items {
                    if let syn::ImplItem::Fn(f) = x {
                        m.funcs
                            .insert(format!("{me}::{}", f.sig.ident), sig(&f.sig, Some(&me)));
                    }
                }
            }
            syn::Item::Const(c) => {
                m.consts.insert(c.ident.to_string(), ty(&c.ty, None));
            }
            syn::Item::Static(c) if matches!(c.mutability, syn::StaticMutability::None) => {
                m.consts.insert(c.ident.to_string(), ty(&c.ty, None));
            }
            _ => {}
        }
    }
}

/// 値の行き先。
#[derive(Clone)]
enum Dest {
    Drop,
    Set(String),
    Return,
}

struct Fx<'a> {
    m: &'a Module,
    me: Option<String>,
    ret: T,
    scopes: Vec<HashMap<String, (String, T)>>,
    used: HashSet<String>,
    helpers: &'a mut BTreeSet<&'static str>,
    pre: Vec<String>,
    /// いま変換している `let` に書かれた型名
    want: Option<String>,
    loops: Vec<Option<String>>,
}

const HELPERS: &[(&str, &str)] = &[
    ("_div", "def _div(a, b):\n    q = abs(a) // abs(b)\n    return q if (a >= 0) == (b >= 0) else -q\n"),
    ("_rem", "def _rem(a, b):\n    r = abs(a) % abs(b)\n    return r if a >= 0 else -r\n"),
    ("_show", "def _show(v):\n    if isinstance(v, bool):\n        return \"true\" if v else \"false\"\n    if isinstance(v, float):\n        if v != v:\n            return \"NaN\"\n        if v in (float(\"inf\"), float(\"-inf\")):\n            return \"inf\" if v > 0 else \"-inf\"\n        s = format(__import__(\"decimal\").Decimal(repr(v)), \"f\")\n        return s[:-2] if s.endswith(\".0\") else s\n    return str(v)\n"),
    ("_fdbg", "def _fdbg(v):\n    if v != v:\n        return \"NaN\"\n    if v in (float(\"inf\"), float(\"-inf\")):\n        return \"inf\" if v > 0 else \"-inf\"\n    d = __import__(\"decimal\").Decimal(repr(v))\n    if v and not 1e-5 <= abs(v) < 1e16:\n        return format(d.normalize(), \"e\").replace(\"e+\", \"e\")\n    s = format(d, \"f\")\n    return s if \".\" in s else s + \".0\"\n"),
    ("RsError", "class RsError(Exception):\n    \"\"\"Rust の Err(値)。\"\"\"\n\n    def __init__(self, value):\n        super().__init__(value)\n        self.value = value\n\n    def __str__(self):\n        return str(self.value)\n"),
    ("_env", "def _env(name):\n    v = os.environ.get(name)\n    if v is None:\n        raise RsError(\"environment variable not found\")\n    return v\n"),
    ("_read_text", "def _read_text(path):\n    try:\n        with open(path, encoding=\"utf-8\", newline=\"\") as f:\n            return f.read()\n    except (OSError, UnicodeDecodeError) as e:\n        raise RsError(str(e))\n"),
    ("_read_bytes", "def _read_bytes(path):\n    try:\n        with open(path, \"rb\") as f:\n            return list(f.read())\n    except OSError as e:\n        raise RsError(str(e))\n"),
    ("_raise", "def _raise(e):\n    raise e\n"),
    ("_at", "def _at(v, i):\n    if i < 0:\n        raise IndexError(i)\n    return v[i]\n"),
    ("_trim_end", "def _trim_end(s, p):\n    while p and s.endswith(p):\n        s = s[: -len(p)]\n    return s\n"),
    ("_trim_start", "def _trim_start(s, p):\n    while p and s.startswith(p):\n        s = s[len(p):]\n    return s\n"),
    ("_is_space", "def _is_space(c):\n    return c.isspace() and not \"\\x1c\" <= c <= \"\\x1f\"\n"),
    ("_write", "def _write(path, data):\n    try:\n        with open(path, \"wb\") as f:\n            f.write(data.encode() if isinstance(data, str) else bytes(data))\n    except OSError as e:\n        raise RsError(str(e))\n"),
    ("_mkdirs", "def _mkdirs(path):\n    try:\n        os.makedirs(path, exist_ok=True)\n    except OSError as e:\n        raise RsError(str(e))\n"),
    ("_parse_int", "def _parse_int(s, lo, hi):\n    if not s:\n        raise RsError(\"cannot parse integer from empty string\")\n    d = s[1:] if s[0] == \"+\" or (s[0] == \"-\" and lo < 0) else s\n    if not d or any(c not in \"0123456789\" for c in d):\n        raise RsError(\"invalid digit found in string\")\n    n = int(s)\n    if n > hi:\n        raise RsError(\"number too large to fit in target type\")\n    if n < lo:\n        raise RsError(\"number too small to fit in target type\")\n    return n\n"),
    ("_fdiv", "def _fdiv(a, b):\n    if b != 0:\n        return a / b\n    if a == 0 or a != a:\n        return float(\"nan\")\n    return math.copysign(float(\"inf\"), a) * math.copysign(1.0, b)\n"),
    ("_wrap", "def _wrap(v, bits, signed):\n    v &= (1 << bits) - 1\n    if signed and v >= 1 << (bits - 1):\n        v -= 1 << bits\n    return v\n"),
    ("_sat", "def _sat(v, bits, signed):\n    if v != v:\n        return 0\n    lo = -(1 << (bits - 1)) if signed else 0\n    hi = (1 << (bits - 1)) - 1 if signed else (1 << bits) - 1\n    if v <= lo:\n        return lo\n    if v >= hi:\n        return hi\n    return int(v)\n"),
    ("_BTreeMap", "class _BTreeMap(dict):\n    def __iter__(self):\n        return iter(sorted(dict.keys(self)))\n\n    def keys(self):\n        return sorted(dict.keys(self))\n\n    def values(self):\n        return [self[k] for k in self.keys()]\n\n    def items(self):\n        return [(k, self[k]) for k in self.keys()]\n"),
    ("_BTreeSet", "class _BTreeSet(set):\n    def __iter__(self):\n        return iter(sorted(set.__iter__(self)))\n"),
    ("_add", "def _add(s, v):\n    new = v not in s\n    s.add(v)\n    return new\n"),
    ("_discard", "def _discard(s, v):\n    had = v in s\n    s.discard(v)\n    return had\n"),
    ("_unwrap", "def _unwrap(v):\n    assert v is not None\n    return v\n"),
    ("_get", "def _get(v, i):\n    return v[i] if 0 <= i < len(v) else None\n"),
];

impl Fx<'_> {
    fn help(&mut self, n: &'static str) -> &'static str {
        self.helpers.insert(n);
        n
    }
    fn lookup(&self, n: &str) -> Option<(String, T)> {
        self.scopes.iter().rev().find_map(|s| s.get(n).cloned())
    }
    /// 新しい束縛。Python は関数スコープなので、同じ名前は別名にする。
    fn bind(&mut self, rust: &str, t: T) -> String {
        let mut name = py(rust);
        let mut i = 2;
        while !self.used.insert(name.clone()) {
            name = format!("{}_{i}", py(rust));
            i += 1;
        }
        self.scopes
            .last_mut()
            .unwrap()
            .insert(rust.to_string(), (name.clone(), t));
        name
    }
    fn temp(&mut self, hint: &str) -> String {
        let mut i = 1;
        loop {
            let n = format!("_{hint}{i}");
            if self.used.insert(n.clone()) {
                return n;
            }
            i += 1;
        }
    }

    fn field(&self, t: &T, f: &str) -> Option<(String, T)> {
        let T::Named(n) = t else { return None };
        self.m.structs.get(n)?.iter().find(|x| x.0 == f).cloned()
    }

    /// 値として使う式。文が必要なら self.pre に積む。
    fn expr(&mut self, e: &Expr) -> R<(String, T)> {
        Ok(match e {
            Expr::Lit(l) => match &l.lit {
                Lit::Int(i) => (i.base10_digits().to_string(), T::Int),
                Lit::Float(f) => {
                    let d = f.base10_digits();
                    let d = if d.contains(['.', 'e']) {
                        d.to_string()
                    } else {
                        format!("{d}.0")
                    };
                    (d, T::Float)
                }
                Lit::Str(s) => (quote(&s.value()), T::Str),
                Lit::Char(c) => (quote(&c.value().to_string()), T::Str),
                Lit::Bool(b) => (if b.value { "True" } else { "False" }.into(), T::Bool),
                Lit::Byte(b) => (b.value().to_string(), T::Int),
                _ => return no("この定数の形は未対応"),
            },
            Expr::Paren(p) => {
                let (s, t) = self.expr(&p.expr)?;
                (format!("({s})"), t)
            }
            Expr::Group(g) => self.expr(&g.expr)?,
            Expr::Reference(r) => self.expr(&r.expr)?,
            Expr::Path(p) => self.path_value(&p.path)?,
            Expr::Unary(u) => {
                let (s, t) = self.expr(&u.expr)?;
                match u.op {
                    UnOp::Deref(_) => (s, t),
                    UnOp::Neg(_) if matches!(t, T::Int | T::Float) => (format!("(-{s})"), t),
                    UnOp::Not(_) if t == T::Bool => (format!("(not {s})"), t),
                    UnOp::Not(_) if t == T::Int => return no("整数の ! はビット幅が要る"),
                    _ => return no("単項演算の型が分からない"),
                }
            }
            Expr::Binary(b) => self.binary(b)?,
            Expr::Cast(c) => {
                let (s, from) = self.expr(&c.expr)?;
                let to = ty(&c.ty, self.me.as_deref());
                let name = match &*c.ty {
                    syn::Type::Path(p) => path_str(&p.path),
                    _ => String::new(),
                };
                match (from, to) {
                    (T::Int | T::Bool, T::Float) => (format!("float({s})"), T::Float),
                    (T::Bool, T::Int) => (format!("int({s})"), T::Int),
                    // `'a' as i64` は文字コード(String は as できないので char だけが来る)
                    (T::Str, T::Int) => (format!("ord({s})"), T::Int),
                    // 整数どうしは変換先の幅で折り返す(負の値を u64 にする場合も同じ式)
                    (T::Int, T::Int) if int_bits(&name).is_some() => {
                        let (bits, signed) = int_bits(&name).unwrap_or((64, true));
                        let f = self.help("_wrap");
                        (format!("{f}({s}, {bits}, {})", if signed { "True" } else { "False" }), T::Int)
                    }
                    // 小数から整数は範囲の端で止まり、NaN は 0
                    (T::Float, T::Int) if int_bits(&name).is_some() => {
                        let (bits, signed) = int_bits(&name).unwrap_or((64, true));
                        let f = self.help("_sat");
                        (format!("{f}({s}, {bits}, {})", if signed { "True" } else { "False" }), T::Int)
                    }
                    _ => return no("この型変換(as)は未対応"),
                }
            }
            Expr::Field(f) => {
                let (s, t) = self.expr(&f.base)?;
                match &f.member {
                    syn::Member::Named(n) => {
                        let n = py(&n.to_string());
                        let ft = self.field(&t, &n).map_or(T::Unknown, |x| x.1);
                        if t != T::Unknown && !matches!(t, T::Named(_)) {
                            return no("構造体でない値のフィールド");
                        }
                        (format!("{s}.{n}"), ft)
                    }
                    syn::Member::Unnamed(i) => match &t {
                        T::Tuple(v) => (
                            format!("{s}[{}]", i.index),
                            v.get(i.index as usize).cloned().unwrap_or(T::Unknown),
                        ),
                        T::Named(_) => {
                            let n = format!("_{}", i.index);
                            let ft = self.field(&t, &n).map_or(T::Unknown, |x| x.1);
                            (format!("{s}.{n}"), ft)
                        }
                        _ => return no("タプルの型が分からない"),
                    },
                }
            }
            Expr::Index(i) => {
                let (s, t) = self.expr(&i.expr)?;
                if let Expr::Range(r) = &*i.index {
                    let lo = match &r.start {
                        Some(x) => self.expr(x)?.0,
                        None => String::new(),
                    };
                    let hi = match &r.end {
                        Some(x) => {
                            let h = self.expr(x)?.0;
                            if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                                format!("{h} + 1")
                            } else {
                                h
                            }
                        }
                        None => String::new(),
                    };
                    return match t {
                        T::Str => Ok((format!("{s}.encode()[{lo}:{hi}].decode()"), T::Str)),
                        T::List(_) => Ok((format!("{s}[{lo}:{hi}]"), t)),
                        _ => no("範囲で切り出す対象の型が分からない"),
                    };
                }
                let (k, kt) = self.expr(&i.index)?;
                match t {
                    T::List(e) => {
                        let at = self.help("_at");
                        (format!("{at}({s}, {k})"), *e)
                    }
                    T::Dict(_, v) => (format!("{s}[{k}]"), *v),
                    _ if kt == T::Str => (format!("{s}[{k}]"), T::Unknown),
                    _ => return no("添字の対象の型が分からない"),
                }
            }
            Expr::Tuple(t) if t.elems.is_empty() => ("None".into(), T::Unit),
            Expr::Tuple(t) => {
                let v = self.args(&t.elems)?;
                let s: Vec<&str> = v.iter().map(|x| x.0.as_str()).collect();
                let comma = if s.len() == 1 { "," } else { "" };
                (
                    format!("({}{comma})", s.join(", ")),
                    T::Tuple(v.iter().map(|x| x.1.clone()).collect()),
                )
            }
            Expr::Array(a) => {
                let v = self.args(&a.elems)?;
                let t = v.first().map_or(T::Unknown, |x| x.1.clone());
                let s: Vec<&str> = v.iter().map(|x| x.0.as_str()).collect();
                (format!("[{}]", s.join(", ")), list(t))
            }
            Expr::Repeat(r) => {
                let (v, t) = self.expr(&r.expr)?;
                let (n, _) = self.expr(&r.len)?;
                if matches!(t, T::Int | T::Float | T::Bool | T::Str) {
                    (format!("[{v}] * {n}"), list(t))
                } else if matches!(t, T::List(_) | T::Set(_) | T::Dict(..)) {
                    // Rust は要素を複製する。`[v] * n` だと同じ物を指してしまう
                    self.help("copy");
                    (format!("[copy.deepcopy({v}) for _ in range({n})]"), list(t))
                } else {
                    return no("配列の繰り返しは単純な値だけ");
                }
            }
            Expr::Struct(s) => self.struct_lit(s)?,
            Expr::Call(c) => self.call(c)?,
            Expr::MethodCall(m) => self.method(m)?,
            Expr::Macro(m) => self.macro_value(&m.mac)?,
            Expr::Await(a) => {
                let (s, t) = self.expr(&a.base)?;
                if matches!(t, T::Guard(_)) {
                    return Ok((s, t)); // 非同期ロックの取得は不要
                }
                (format!("(await {s})"), t)
            }
            Expr::Try(t) => {
                let (s, ty) = self.expr(&t.expr)?;
                match ty {
                    // Err は例外として上へ伝わる
                    T::Res(x, _) if matches!(self.ret, T::Res(..)) => (s, *x),
                    T::Opt(x) if matches!(self.ret, T::Opt(_)) => {
                        let v = self.temp("q");
                        self.pre.push(format!("{v} = {s}"));
                        self.pre.push(format!("if {v} is None:"));
                        self.pre.push("    return None".into());
                        (v, *x)
                    }
                    _ => return no("? の対象の型が分からない"),
                }
            }
            Expr::If(i) if ternary(i).is_some() => {
                let (a, b) = ternary(i).unwrap();
                let c = self.expr(&i.cond)?.0;
                let before = self.pre.len();
                let (a, at) = self.expr(a)?;
                let (b, bt) = self.expr(b)?;
                if self.pre.len() != before {
                    return no("if の枝に文が必要な式がある");
                }
                let t = match &at {
                    T::Unknown => bt,
                    T::Opt(x) if **x == T::Unknown => bt,
                    _ => at,
                };
                (format!("({a} if {c} else {b})"), t)
            }
            Expr::If(_) | Expr::Match(_) | Expr::Block(_) => {
                let v = self.temp("v");
                let mut lines = vec![];
                let t = self.flow(e, &Dest::Set(v.clone()), &mut lines)?;
                self.pre.extend(lines);
                (v, t)
            }
            Expr::Range(r) => {
                let (s, t) = self.range(r)?;
                (s, list(t))
            }
            Expr::Closure(c) => {
                let types = vec![T::Unknown; c.inputs.len()];
                let (v, body, _) = self.closure(e, &types)?;
                if v.iter().any(|x| x.starts_with('(')) {
                    return no("タプルを受けるクロージャ");
                }
                (format!("(lambda {}: {body})", v.join(", ")), T::Unknown)
            }
            other => return no(format!("この式の形は未対応({})", kind(other))),
        })
    }

    fn args(&mut self, a: &Punctuated<Expr, syn::Token![,]>) -> R<Vec<(String, T)>> {
        a.iter().map(|x| self.expr(x)).collect()
    }

    fn path_value(&mut self, p: &syn::Path) -> R<(String, T)> {
        let full = path_str(p);
        let max = match full.as_str() {
            "u8::MAX" => Some("255"),
            "u16::MAX" => Some("65535"),
            "u32::MAX" => Some("4294967295"),
            "u64::MAX" | "usize::MAX" => Some("18446744073709551615"),
            "i32::MAX" => Some("2147483647"),
            "i32::MIN" => Some("-2147483648"),
            "i64::MAX" => Some("9223372036854775807"),
            "i64::MIN" => Some("-9223372036854775808"),
            _ => None,
        };
        if let Some(v) = max {
            return Ok((v.into(), T::Int));
        }
        let float = match full.as_str() {
            "f64::INFINITY" => Some("float(\"inf\")"),
            "f64::NEG_INFINITY" => Some("float(\"-inf\")"),
            "f64::NAN" => Some("float(\"nan\")"),
            "f64::EPSILON" => Some("2.220446049250313e-16"),
            "f64::MAX" => Some("1.7976931348623157e308"),
            "std::f64::consts::PI" | "f64::consts::PI" => Some("3.141592653589793"),
            _ => None,
        };
        if let Some(v) = float {
            return Ok((v.into(), T::Float));
        }
        if p.segments.last().is_some_and(|x| x.ident == "UNIX_EPOCH") {
            return Ok(("0".into(), T::Unknown));
        }
        if let Some(n) = p.get_ident().map(|i| i.to_string()) {
            if n == "self" {
                if let Some(me) = &self.me {
                    return Ok(("self".into(), T::Named(me.clone())));
                }
            }
            if let Some(v) = self.lookup(&n) {
                return Ok(v);
            }
            if n == "None" {
                return Ok(("None".into(), T::Opt(Box::new(T::Unknown))));
            }
            if let Some(t) = self.m.consts.get(&n) {
                return Ok((py(&n), t.clone()));
            }
            return no(format!("`{n}` の定義がこのファイルに無い"));
        }
        if let Some((e, v)) = self.variant(p) {
            let fields = &self.m.enums[&e].iter().find(|x| x.0 == v).unwrap().1;
            if fields.is_empty() {
                return Ok((format!("{e}.{v}"), T::Named(e)));
            }
        }
        no(format!("`{full}` は未対応(外部の名前)"))
    }

    /// パスが列挙型の値なら (列挙型, バリアント)。
    fn variant(&self, p: &syn::Path) -> Option<(String, String)> {
        let n = p.segments.len();
        if n < 2 {
            return None;
        }
        let mut e = p.segments[n - 2].ident.to_string();
        if e == "Self" {
            e = self.me.clone()?;
        }
        let v = p.segments[n - 1].ident.to_string();
        self.m
            .enums
            .get(&e)?
            .iter()
            .any(|x| x.0 == v)
            .then_some((e, v))
    }

    fn binary(&mut self, b: &syn::ExprBinary) -> R<(String, T)> {
        let (l, lt) = self.expr(&b.left)?;
        let before = self.pre.len();
        let (r, rt) = self.expr(&b.right)?;
        if matches!(b.op, BinOp::And(_) | BinOp::Or(_)) && self.pre.len() != before {
            return no("&& / || の右辺に文が必要な式がある");
        }
        let t = if lt == T::Unknown { rt.clone() } else { lt.clone() };
        let num = matches!(t, T::Int | T::Float);
        let op = |o: &str, t: T| Ok((format!("({l} {o} {r})"), t));
        match b.op {
            BinOp::And(_) => op("and", T::Bool),
            BinOp::Or(_) => op("or", T::Bool),
            BinOp::Eq(_) => op("==", T::Bool),
            BinOp::Ne(_) => op("!=", T::Bool),
            BinOp::Lt(_) => op("<", T::Bool),
            BinOp::Le(_) => op("<=", T::Bool),
            BinOp::Gt(_) => op(">", T::Bool),
            BinOp::Ge(_) => op(">=", T::Bool),
            BinOp::Add(_) if num || t == T::Str => op("+", t),
            BinOp::Sub(_) if num => op("-", t),
            BinOp::Mul(_) if num => op("*", t),
            // Rust の小数の 0 除算は inf / NaN。定数の 0 でない除数だけ `/` のまま
            BinOp::Div(_) if t == T::Float && !nonzero_literal(&b.right) => {
                let f = self.help("_fdiv");
                self.help("math");
                Ok((format!("{f}({l}, {r})"), t))
            }
            BinOp::Div(_) if t == T::Float => op("/", t),
            BinOp::Div(_) if t == T::Int => {
                let f = self.help("_div");
                Ok((format!("{f}({l}, {r})"), t))
            }
            BinOp::Rem(_) if t == T::Int => {
                let f = self.help("_rem");
                Ok((format!("{f}({l}, {r})"), t))
            }
            BinOp::BitAnd(_) if t == T::Int => op("&", t),
            BinOp::BitOr(_) if t == T::Int => op("|", t),
            BinOp::BitXor(_) if t == T::Int => op("^", t),
            BinOp::Shr(_) if t == T::Int => op(">>", t),
            _ => no("この演算は型が分からないか未対応"),
        }
    }

    fn struct_lit(&mut self, s: &syn::ExprStruct) -> R<(String, T)> {
        if s.rest.is_some() {
            return no("構造体の `..` 補完は未対応");
        }
        let mut name = path_str(&s.path);
        if name == "Self" {
            name = self.me.clone().ok_or("Self が使えない場所")?;
        }
        let (ctor, t) = if let Some((e, v)) = self.variant(&s.path) {
            (format!("{e}.{v}"), T::Named(e))
        } else if self.m.structs.contains_key(&name) {
            (name.clone(), T::Named(name.clone()))
        } else {
            return no(format!("構造体 `{name}` の定義がこのファイルに無い"));
        };
        let mut fields = vec![];
        for f in &s.fields {
            let syn::Member::Named(n) = &f.member else {
                return no("番号つきフィールド");
            };
            fields.push(format!("{}={}", py(&n.to_string()), self.expr(&f.expr)?.0));
        }
        Ok((format!("{ctor}({})", fields.join(", ")), t))
    }

    fn call(&mut self, c: &syn::ExprCall) -> R<(String, T)> {
        let Expr::Path(p) = &*c.func else {
            return no("関数値の呼び出しは未対応");
        };
        let full = path_str(&p.path);
        let a = self.args(&c.args)?;
        let joined = a.iter().map(|x| x.0.clone()).collect::<Vec<_>>().join(", ");
        let first = a.first().cloned();
        if let Some(n) = p.path.get_ident().map(|i| i.to_string()) {
            if let Some(s) = self.m.funcs.get(&n) {
                return Ok((format!("{}({joined})", py(&n)), s.ret.clone()));
            }
            if let Some((f, T::Unknown)) = self.lookup(&n) {
                return Ok((format!("{f}({joined})"), T::Unknown));
            }
            match (n.as_str(), first.clone()) {
                ("Some", Some((v, t))) if !matches!(t, T::Opt(_)) => {
                    return Ok((v, T::Opt(Box::new(t))))
                }
                ("Ok", Some((v, t))) => return Ok((v, T::Res(Box::new(t), Box::new(T::Unknown)))),
                ("Err", Some((v, _))) => {
                    let e = self.help("RsError");
                    let r = self.help("_raise");
                    return Ok((format!("{r}({e}({v}))"), T::Res(Box::new(T::Unknown), Box::new(T::Unknown))));
                }
                _ => {}
            }
            if self.m.structs.contains_key(&n) {
                return Ok((format!("{n}({joined})"), T::Named(n)));
            }
            return no(format!("関数 `{n}` の定義がこのファイルに無い"));
        }
        if let Some((e, v)) = self.variant(&p.path) {
            return Ok((format!("{e}.{v}({joined})"), T::Named(e)));
        }
        let n = p.path.segments.len();
        if n < 2 {
            return no(format!("`{full}` の型指定つき呼び出しは未対応"));
        }
        let mut owner = p.path.segments[n - 2].ident.to_string();
        let name = p.path.segments[n - 1].ident.to_string();
        if owner == "Self" {
            owner = self.me.clone().ok_or("Self が使えない場所")?;
        }
        if let Some(s) = self.m.funcs.get(&format!("{owner}::{name}")) {
            return Ok((format!("{owner}.{}({joined})", py(&name)), s.ret.clone()));
        }
        Ok(match (owner.as_str(), name.as_str(), first) {
            ("String", "new", _) => ("\"\"".into(), T::Str),
            ("String", "from", Some((v, T::Str))) => (v, T::Str),
            ("Vec" | "VecDeque", "new" | "with_capacity", _) => ("[]".into(), list(T::Unknown)),
            ("HashMap", "new", _) => (
                "{}".into(),
                T::Dict(Box::new(T::Unknown), Box::new(T::Unknown)),
            ),
            // BTree* は走査がキー順なので、順序を保つクラスにする
            ("BTreeMap", "new", _) => (
                format!("{}()", self.help("_BTreeMap")),
                T::Dict(Box::new(T::Unknown), Box::new(T::Unknown)),
            ),
            ("HashSet", "new", _) => ("set()".into(), T::Set(Box::new(T::Unknown))),
            ("BTreeSet", "new", _) => (
                format!("{}()", self.help("_BTreeSet")),
                T::Set(Box::new(T::Unknown)),
            ),
            ("Box" | "Arc" | "Rc", "new", Some(v)) => v,
            ("Mutex" | "RwLock", "new", Some((v, t))) => (v, T::Lock(Box::new(t))),
            _ => return self.std_call(&full, &a),
        })
    }

    /// 標準ライブラリの関数のうち、Python で同じ結果になるもの。
    fn std_call(&mut self, full: &str, a: &[(String, T)]) -> R<(String, T)> {
        let first = a.first().map(|x| x.0.clone()).unwrap_or_default();
        let res = |t: T| T::Res(Box::new(t), Box::new(T::Str));
        let full = full.strip_prefix("std::").unwrap_or(full);
        Ok(match (full, a.len()) {
            ("env::var", 1) => {
                self.help("os");
                self.help("RsError");
                let f = self.help("_env");
                (format!("{f}({first})"), res(T::Str))
            }
            ("env::temp_dir", 0) => {
                self.help("tempfile");
                self.help("pathlib");
                ("pathlib.Path(tempfile.gettempdir())".into(), T::Named("Path".into()))
            }
            ("fs::read_to_string", 1) => {
                self.help("RsError");
                let f = self.help("_read_text");
                (format!("{f}({first})"), res(T::Str))
            }
            ("fs::read", 1) => {
                self.help("RsError");
                let f = self.help("_read_bytes");
                (format!("{f}({first})"), res(list(T::Int)))
            }
            ("i64::from" | "i32::from" | "u64::from" | "u32::from" | "usize::from", 1)
                if matches!(a[0].1, T::Int | T::Bool) =>
            {
                (format!("int({first})"), T::Int)
            }
            ("PathBuf::from" | "Path::new", 1) => {
                self.help("pathlib");
                (format!("pathlib.Path({first})"), T::Named("Path".into()))
            }
            ("fs::write", 2) => {
                self.help("RsError");
                let f = self.help("_write");
                (format!("{f}({first}, {})", a[1].0), res(T::Unit))
            }
            ("fs::create_dir_all", 1) => {
                self.help("os");
                self.help("RsError");
                let f = self.help("_mkdirs");
                (format!("{f}({first})"), res(T::Unit))
            }
            ("String::from_utf8_lossy", 1) if a[0].1 == list(T::Int) => {
                (format!("bytes({first}).decode(\"utf-8\", \"replace\")"), T::Str)
            }
            ("SystemTime::now" | "time::SystemTime::now", 0) => {
                self.help("time");
                ("time.time_ns()".into(), T::Named("SystemTime".into()))
            }
            ("Arc::clone" | "Rc::clone" | "sync::Arc::clone", 1) => a[0].clone(),
            ("Duration::from_secs" | "time::Duration::from_secs", 1) => {
                (first, T::Named("Duration".into()))
            }
            ("Duration::from_millis" | "time::Duration::from_millis", 1) => {
                (format!("({first} / 1000)"), T::Named("Duration".into()))
            }
            ("String::with_capacity", 1) => ("\"\"".into(), T::Str),
            ("Instant::now" | "time::Instant::now", 0) => {
                self.help("time");
                ("time.monotonic()".into(), T::Named("Instant".into()))
            }
            _ => return no(format!("`{full}` は未対応(外部の関数)")),
        })
    }

    fn closure(&mut self, e: &Expr, args: &[T]) -> R<(Vec<String>, String, T)> {
        let Expr::Closure(c) = e else {
            return no("クロージャ以外の関数値は未対応");
        };
        if c.inputs.len() != args.len() {
            return no("クロージャの引数の数");
        }
        self.scopes.push(HashMap::new());
        let before = self.pre.len();
        let mut names = vec![];
        let mut out = Ok(());
        for (p, t) in c.inputs.iter().zip(args) {
            match self.pattern_names(p, t) {
                Ok(n) => names.push(n),
                Err(e) => out = Err(e),
            }
        }
        let body = out.and_then(|_| self.expr(&c.body));
        self.scopes.pop();
        let (body, t) = body?;
        if self.pre.len() != before {
            self.pre.truncate(before);
            return no("クロージャの中に文が必要な式がある");
        }
        Ok((names, body, t))
    }

    /// lambda にする 1 引数のクロージャ。Python の lambda はタプルを分けて受けられないので添字にする。
    fn lambda1(&mut self, e: &Expr, t: &T) -> R<(String, String, T)> {
        let Expr::Closure(c) = e else {
            return no("クロージャ以外の関数値は未対応");
        };
        let mut pat = c.inputs.first().ok_or("クロージャの引数の数")?;
        while let Pat::Reference(r) = pat {
            pat = &r.pat;
        }
        let (Pat::Tuple(tp), 1) = (pat, c.inputs.len()) else {
            let (v, body, bt) = self.closure(e, std::slice::from_ref(t))?;
            return Ok((v[0].clone(), body, bt));
        };
        let tmp = self.temp("t");
        let mut scope = HashMap::new();
        for (i, mut x) in tp.elems.iter().enumerate() {
            while let Pat::Reference(r) = x {
                x = &r.pat;
            }
            let it = match t {
                T::Tuple(ts) => ts.get(i).cloned().unwrap_or(T::Unknown),
                _ => T::Unknown,
            };
            match x {
                Pat::Ident(n) => {
                    scope.insert(n.ident.to_string(), (format!("{tmp}[{i}]"), it));
                }
                Pat::Wild(_) => {}
                _ => return no("入れ子のタプルを受けるクロージャ"),
            }
        }
        self.scopes.push(scope);
        let before = self.pre.len();
        let body = self.expr(&c.body);
        self.scopes.pop();
        let (body, bt) = body?;
        if self.pre.len() != before {
            self.pre.truncate(before);
            return no("クロージャの中に文が必要な式がある");
        }
        Ok((tmp, body, bt))
    }

    /// `for` やクロージャの引数の形 → Python の代入先。
    fn pattern_names(&mut self, p: &Pat, t: &T) -> R<String> {
        Ok(match p {
            Pat::Ident(i) if i.subpat.is_none() => self.bind(&i.ident.to_string(), t.clone()),
            Pat::Wild(_) => "_".into(),
            Pat::Reference(r) => self.pattern_names(&r.pat, t)?,
            Pat::Paren(r) => self.pattern_names(&r.pat, t)?,
            Pat::Type(x) => {
                let t = ty(&x.ty, self.me.as_deref());
                self.pattern_names(&x.pat, &t)?
            }
            Pat::Tuple(tp) => {
                let mut v = vec![];
                for (i, x) in tp.elems.iter().enumerate() {
                    let it = match t {
                        T::Tuple(ts) => ts.get(i).cloned().unwrap_or(T::Unknown),
                        _ => T::Unknown,
                    };
                    v.push(self.pattern_names(x, &it)?);
                }
                format!("({})", v.join(", "))
            }
            _ => return no("この形の束縛は未対応"),
        })
    }

    /// `map.entry(k).or_insert(v)` / `or_insert_with(f)` / `or_default()` を (辞書, キー, 初期値, 値の型) にする。
    fn entry(&mut self, m: &syn::ExprMethodCall) -> R<Option<(String, String, String, T)>> {
        let name = m.method.to_string();
        if !matches!(name.as_str(), "or_insert" | "or_insert_with" | "or_default") {
            return Ok(None);
        }
        let Expr::MethodCall(e) = &*m.receiver else {
            return Ok(None);
        };
        if e.method != "entry" || e.args.len() != 1 {
            return Ok(None);
        }
        let (d, t) = self.expr(&e.receiver)?;
        let t = match t {
            T::Guard(v) => *v,
            t => t,
        };
        let T::Dict(_, vt) = t else {
            return Ok(None);
        };
        let k = self.expr(&e.args[0])?.0;
        let empty = |t: &T| match t {
            T::Int => Some("0"),
            T::Float => Some("0.0"),
            T::Bool => Some("False"),
            T::Str => Some("\"\""),
            T::List(_) => Some("[]"),
            T::Set(_) => Some("set()"),
            T::Dict(..) => Some("{}"),
            _ => None,
        };
        let (v, vt) = match (name.as_str(), m.args.first()) {
            ("or_insert", Some(a)) => {
                let (v, at) = self.expr(a)?;
                (v, if *vt == T::Unknown { at } else { *vt })
            }
            ("or_insert_with", Some(Expr::Closure(c))) if c.inputs.is_empty() => {
                // 無いときだけ呼ばれる式。呼ぶと状態が変わる式は扱わない
                if !matches!(&*c.body, Expr::Lit(_) | Expr::Path(_)) {
                    return no("or_insert_with の式は未対応");
                }
                (self.expr(&c.body)?.0, *vt)
            }
            _ => match empty(&vt) {
                Some(v) => (v.to_string(), *vt),
                None => return no("or_default の値の型が分からない"),
            },
        };
        Ok(Some((d, k, v, vt)))
    }

    fn method(&mut self, m: &syn::ExprMethodCall) -> R<(String, T)> {
        let name = m.method.to_string();
        if let Some((d, k, v, vt)) = self.entry(m)? {
            return Ok((format!("{d}.setdefault({k}, {v})"), vt));
        }
        let (x, mut t) = self.expr(&m.receiver)?;
        match &t {
            T::Lock(v) if m.args.is_empty() && matches!(name.as_str(), "read" | "write" | "lock") => {
                return Ok((x, T::Guard(v.clone())));
            }
            T::Guard(v) => {
                // ポイズンからの復帰も含め、中身そのものになる
                if matches!(name.as_str(), "unwrap" | "expect" | "unwrap_or_else") {
                    return Ok((x, (**v).clone()));
                }
                t = (**v).clone();
            }
            _ => {}
        }
        // 利用者の型のメソッド
        if let T::Named(n) = &t {
            if let Some(s) = self.m.funcs.get(&format!("{n}::{name}")).cloned() {
                if s.has_self {
                    let a = self.args(&m.args)?;
                    let a: Vec<&str> = a.iter().map(|x| x.0.as_str()).collect();
                    return Ok((format!("{x}.{}({})", py(&name), a.join(", ")), s.ret));
                }
            }
        }
        if let (T::List(el), "sort_by" | "sort_unstable_by", 1) =
            (&t, name.as_str(), m.args.len())
        {
            let Some((var, parts)) = sort_key(&m.args[0]) else {
                return no("sort_by の比較の形は未対応");
            };
            // 向きが全部同じなら reverse、混ざるなら整数の欄だけ符号を反転する
            let all_reverse = parts.iter().all(|p| p.1);
            let mut keys = vec![];
            for (fields, reverse) in &parts {
                let mut vt = (**el).clone();
                let mut key = py(&var);
                for f in fields {
                    if let Ok(i) = f.parse::<usize>() {
                        let T::Tuple(ts) = &vt else {
                            return no("sort_by の比較の欄の型が分からない");
                        };
                        vt = ts.get(i).cloned().ok_or("sort_by の欄の番号")?;
                        key = format!("{key}[{i}]");
                    } else {
                        let Some((n, ft)) = self.field(&vt, f) else {
                            return no("sort_by の比較の欄の型が分からない");
                        };
                        key = format!("{key}.{n}");
                        vt = ft;
                    }
                }
                if !matches!(vt, T::Int | T::Str | T::Float | T::Bool | T::Tuple(_)) {
                    return no("sort_by の比較の型が分からない");
                }
                if *reverse && !all_reverse {
                    if vt != T::Int {
                        return no("sort_by の向きの混在は整数の欄だけ対応");
                    }
                    key = format!("-{key}");
                }
                keys.push(key);
            }
            let key = if keys.len() == 1 {
                keys.remove(0)
            } else {
                format!("({})", keys.join(", "))
            };
            let rev = if all_reverse { ", reverse=True" } else { "" };
            return Ok((
                format!("{x}.sort(key=lambda {}: {key}{rev})", py(&var)),
                T::Unit,
            ));
        }
        if let (T::List(el), "fold", 2) = (&t, name.as_str(), m.args.len()) {
            let (init, it) = self.expr(&m.args[0])?;
            let (v, body, _) = self.closure(&m.args[1], &[it.clone(), (**el).clone()])?;
            self.helpers.insert("functools");
            // Python の lambda は引数のタプルを分けて受けられないので、内側の lambda に展開して渡す
            let (mut params, mut body) = (vec![], body);
            for (i, n) in v.iter().enumerate() {
                match n.strip_prefix('(').and_then(|n| n.strip_suffix(')')) {
                    Some(inner) if !inner.contains('(') => {
                        body = format!("(lambda {}: {body})(*_p{i})", inner.trim_end_matches(','));
                        params.push(format!("_p{i}"));
                    }
                    Some(_) => return no("入れ子のタプルを受ける fold は未対応"),
                    None => params.push(n.clone()),
                }
            }
            return Ok((
                format!("functools.reduce(lambda {}, {}: {body}, {x}, {init})", params[0], params[1]),
                it,
            ));
        }
        if let (T::Opt(o), "map_or", 2) = (&t, name.as_str(), m.args.len()) {
            // 既定値は Rust でも先に評価される
            let d = self.expr(&m.args[0])?.0;
            let (tmp, dv) = (self.temp("o"), self.temp("d"));
            self.pre.push(format!("{tmp} = {x}"));
            self.pre.push(format!("{dv} = {d}"));
            let (v, body, bt) = self.lambda1(&m.args[1], o)?;
            return Ok((
                format!("({dv} if {tmp} is None else (lambda {v}: {body})({tmp}))"),
                bt,
            ));
        }
        if let (T::List(el), "partition" | "skip_while" | "take_while", 1) =
            (&t, name.as_str(), m.args.len())
        {
            let (v, body, _) = self.closure(&m.args[0], std::slice::from_ref(el))?;
            let v = &v[0];
            if name == "partition" {
                let tmp = self.temp("p");
                self.pre.push(format!("{tmp} = {x}"));
                return Ok((
                    format!("([{v} for {v} in {tmp} if {body}], [{v} for {v} in {tmp} if not {body}])"),
                    T::Tuple(vec![t.clone(), t.clone()]),
                ));
            }
            self.helpers.insert("itertools");
            let f = if name == "skip_while" { "dropwhile" } else { "takewhile" };
            return Ok((
                format!("list(itertools.{f}(lambda {v}: {body}, {x}))"),
                t.clone(),
            ));
        }
        let n = m.args.len();
        let inner = match &t {
            T::List(e) | T::Set(e) => Some((**e).clone()),
            _ => None,
        };
        // クロージャを取るもの
        if let (Some(el), 1) = (&inner, n) {
            if matches!(name.as_str(), "map" | "filter" | "any" | "all" | "position") {
                let (v, body, bt) = self.closure(&m.args[0], std::slice::from_ref(el))?;
                let v = &v[0];
                return Ok(match name.as_str() {
                    "map" => (format!("[{body} for {v} in {x}]"), list(bt)),
                    "filter" => (format!("[{v} for {v} in {x} if {body}]"), t.clone()),
                    "any" => (format!("any({body} for {v} in {x})"), T::Bool),
                    "all" => (format!("all({body} for {v} in {x})"), T::Bool),
                    _ => (
                        format!("next((_i for _i, {v} in enumerate({x}) if {body}), None)"),
                        T::Opt(Box::new(T::Int)),
                    ),
                });
            }
        }
        if let (T::Opt(o), 1) = (&t, n) {
            if matches!(name.as_str(), "map" | "and_then") {
                let tmp = self.temp("o");
                self.pre.push(format!("{tmp} = {x}"));
                let (v, body, bt) = self.lambda1(&m.args[0], o)?;
                let rt = if name == "map" {
                    T::Opt(Box::new(bt))
                } else {
                    bt
                };
                return Ok((
                    format!("(None if {tmp} is None else (lambda {v}: {body})({tmp}))"),
                    rt,
                ));
            }
        }
        if let Some(r) = self.adapter(m, &name, &x, &t)? {
            return Ok(r);
        }
        let a = self.args(&m.args)?;
        let a0 = a.first().map(|x| x.0.clone()).unwrap_or_default();
        let a1 = a.get(1).map(|x| x.0.clone()).unwrap_or_default();
        let u = T::Unknown;
        let opt = |t: T| T::Opt(Box::new(t));
        Ok(match (name.as_str(), &t, n) {
            ("iter" | "into_iter", T::Dict(k, v), 0) => (
                format!("list({x}.items())"),
                list(T::Tuple(vec![(**k).clone(), (**v).clone()])),
            ),
            ("iter" | "into_iter" | "iter_mut" | "as_str" | "as_ref" | "as_slice" | "borrow"
            | "as_deref" | "lock" | "collect", _, 0) => {
                if name == "collect" && !matches!(t, T::List(_) | T::Set(_)) {
                    return no("collect の対象の型が分からない");
                }
                if let Some(f) = m.turbofish.as_ref().filter(|_| name == "collect") {
                    let want = match f.args.first() {
                        Some(syn::GenericArgument::Type(w)) => ty(w, self.me.as_deref()),
                        _ => T::Unknown,
                    };
                    return Ok(match (&want, &t) {
                        (T::List(_), T::List(_)) => (format!("list({x})"), t),
                        (T::Str, T::List(e)) if **e == T::Str => {
                            (format!("\"\".join({x})"), T::Str)
                        }
                        (T::Set(_), T::List(e)) => (format!("set({x})"), T::Set(e.clone())),
                        _ => return no("collect の型指定は未対応"),
                    });
                }
                (x, t)
            }
            ("flatten", T::List(e), 0) if matches!(**e, T::List(_)) => (
                format!("[_b for _a in {x} for _b in _a]"),
                (**e).clone(),
            ),
            ("cloned" | "copied", T::List(_), 0) => (x, t),
            ("clone" | "to_vec" | "to_owned", T::Int | T::Float | T::Bool | T::Str, 0) => (x, t),
            ("clone" | "to_vec" | "to_owned", _, 0) => {
                self.help("copy");
                (format!("copy.deepcopy({x})"), t)
            }
            ("to_string" | "into", T::Str, 0) => (x, t),
            ("to_string", T::Int | T::Float | T::Bool, 0) => {
                let f = self.help("_show");
                (format!("{f}({x})"), T::Str)
            }
            ("len", T::Str, 0) => (format!("len({x}.encode())"), T::Int),
            ("len" | "count", T::List(_) | T::Set(_) | T::Dict(..), 0) => {
                (format!("len({x})"), T::Int)
            }
            ("is_empty", T::Str | T::List(_) | T::Set(_) | T::Dict(..), 0) => {
                (format!("(len({x}) == 0)"), T::Bool)
            }
            ("push" | "push_back", T::List(_), 1) => (format!("{x}.append({a0})"), T::Unit),
            ("push_front", T::List(_), 1) => (format!("{x}.insert(0, {a0})"), T::Unit),
            ("pop_front", T::List(e), 0) => (
                format!("({x}.pop(0) if {x} else None)"),
                opt((**e).clone()),
            ),
            ("pop_back", T::List(e), 0) => (
                format!("({x}.pop() if {x} else None)"),
                opt((**e).clone()),
            ),
            ("push" | "push_str", T::Str, 1) => return no("文字列への追記は文の形だけ対応"),
            ("pop", T::List(e), 0) => (
                format!("({x}.pop() if {x} else None)"),
                opt((**e).clone()),
            ),
            ("insert", T::List(_), 2) => (format!("{x}.insert({a0}, {a1})"), T::Unit),
            // Rust の insert / remove は「新しかったか」「あったか」を返す
            ("insert", T::Set(_), 1) => {
                let f = self.help("_add");
                (format!("{f}({x}, {a0})"), T::Bool)
            }
            ("insert", T::Dict(..), 2) => (format!("{x}.__setitem__({a0}, {a1})"), T::Unit),
            ("remove", T::List(e), 1) => (format!("{x}.pop({a0})"), (**e).clone()),
            ("remove", T::Set(_), 1) => {
                let f = self.help("_discard");
                (format!("{f}({x}, {a0})"), T::Bool)
            }
            ("remove", T::Dict(_, v), 1) => (format!("{x}.pop({a0}, None)"), opt((**v).clone())),
            ("clear", T::List(_) | T::Set(_) | T::Dict(..), 0) => (format!("{x}.clear()"), T::Unit),
            ("extend" | "extend_from_slice", T::List(_), 1) => {
                (format!("{x}.extend({a0})"), T::Unit)
            }
            ("reverse", T::List(_), 0) => (format!("{x}.reverse()"), T::Unit),
            ("sort" | "sort_unstable", T::List(_), 0) => (format!("{x}.sort()"), T::Unit),
            ("is_empty", T::Unknown, 0) => (format!("(len({x}) == 0)"), T::Bool),
            ("contains", T::Str | T::List(_) | T::Set(_) | T::Unknown, 1) => {
                (format!("({a0} in {x})"), T::Bool)
            }
            ("contains_key", T::Dict(..), 1) => (format!("({a0} in {x})"), T::Bool),
            ("get", T::Dict(_, v), 1) => (format!("{x}.get({a0})"), opt((**v).clone())),
            ("get", T::List(e), 1) => {
                let f = self.help("_get");
                (format!("{f}({x}, {a0})"), opt((**e).clone()))
            }
            ("first", T::List(e), 0) => {
                (format!("({x}[0] if {x} else None)"), opt((**e).clone()))
            }
            ("last", T::List(e), 0) => {
                (format!("({x}[-1] if {x} else None)"), opt((**e).clone()))
            }
            ("keys", T::Dict(k, _), 0) => (format!("list({x}.keys())"), list((**k).clone())),
            ("values", T::Dict(_, v), 0) => (format!("list({x}.values())"), list((**v).clone())),
            ("sum", T::List(e), 0) => (format!("sum({x})"), (**e).clone()),
            ("max" | "min", T::List(e), 0) => {
                (format!("{name}({x}, default=None)"), opt((**e).clone()))
            }
            ("max" | "min", T::Int, 1) => (format!("{name}({x}, {a0})"), T::Int),
            ("abs", T::Int | T::Float, 0) => (format!("abs({x})"), t),
            ("sqrt", T::Float, 0) => {
                self.help("math");
                (format!("math.sqrt({x})"), T::Float)
            }
            ("enumerate", T::List(e), 0) => (
                format!("list(enumerate({x}))"),
                list(T::Tuple(vec![T::Int, (**e).clone()])),
            ),
            ("rev", T::List(_), 0) => (format!("{x}[::-1]"), t),
            ("step_by", T::List(_), 1) => (format!("{x}[::{a0}]"), t),
            ("zip", T::List(e), 1) => match &a[0].1 {
                T::List(f) => (
                    format!("list(zip({x}, {a0}))"),
                    list(T::Tuple(vec![(**e).clone(), (**f).clone()])),
                ),
                _ => return no("zip の相手の型が分からない"),
            },
            ("windows", T::List(_), 1) => (
                format!("[{x}[_i:_i + {a0}] for _i in range(len({x}) - {a0} + 1)]"),
                list(t.clone()),
            ),
            ("chunks", T::List(_), 1) => (
                format!("[{x}[_i:_i + {a0}] for _i in range(0, len({x}), {a0})]"),
                list(t.clone()),
            ),
            ("div_euclid", T::Int, 1) => (
                format!("(({x} - ({x} % abs({a0}))) // {a0})"),
                T::Int,
            ),
            ("rem_euclid", T::Int, 1) => (format!("({x} % abs({a0}))"), T::Int),
            ("skip", T::List(_), 1) => (format!("{x}[{a0}:]"), t),
            ("take", T::List(_), 1) => (format!("{x}[:{a0}]"), t),
            ("join", T::List(e), 1) if **e == T::Str => (format!("{a0}.join({x})"), T::Str),
            ("chars", T::Str, 0) => (format!("list({x})"), list(T::Str)),
            ("bytes" | "as_bytes", T::Str, 0) => (format!("list({x}.encode())"), list(T::Int)),
            ("lines", T::Str, 0) => (format!("{x}.splitlines()"), list(T::Str)),
            ("split", T::Str, 1) => (format!("{x}.split({a0})"), list(T::Str)),
            ("split_whitespace", T::Str, 0) => (format!("{x}.split()"), list(T::Str)),
            ("starts_with", T::Str, 1) => (format!("{x}.startswith({a0})"), T::Bool),
            ("ends_with", T::Str, 1) => (format!("{x}.endswith({a0})"), T::Bool),
            ("trim", T::Str, 0) => (format!("{x}.strip()"), t),
            ("trim_start", T::Str, 0) => (format!("{x}.lstrip()"), t),
            ("trim_end", T::Str, 0) => (format!("{x}.rstrip()"), t),
            ("to_lowercase", T::Str, 0) => (format!("{x}.lower()"), t),
            ("to_uppercase", T::Str, 0) => (format!("{x}.upper()"), t),
            ("replace", T::Str, 2) => (format!("{x}.replace({a0}, {a1})"), t),
            ("is_some", T::Opt(_), 0) => (format!("({x} is not None)"), T::Bool),
            ("is_none", T::Opt(_), 0) => (format!("({x} is None)"), T::Bool),
            ("unwrap_or", T::Opt(e), 1) => {
                let v = self.temp("o");
                self.pre.push(format!("{v} = {x}"));
                (format!("({a0} if {v} is None else {v})"), (**e).clone())
            }
            ("unwrap" | "expect", T::Opt(e), _) => {
                // 式のままにできるので、クロージャの中でも使える
                let f = self.help("_unwrap");
                (format!("{f}({x})"), (**e).clone())
            }
            ("cloned" | "copied", T::Opt(_), 0) => (x, t),
            ("to_ascii_lowercase", T::Str, 0) => {
                (format!("{x}.encode().lower().decode()"), T::Str)
            }
            ("to_ascii_uppercase", T::Str, 0) => {
                (format!("{x}.encode().upper().decode()"), T::Str)
            }
            ("rsplit_once" | "split_once", T::Str, 1) => {
                let f = if name == "split_once" {
                    "partition"
                } else {
                    "rpartition"
                };
                let v = self.temp("p");
                self.pre.push(format!("{v} = {x}.{f}({a0})"));
                (
                    format!("(({v}[0], {v}[2]) if {v}[1] else None)"),
                    opt(T::Tuple(vec![T::Str, T::Str])),
                )
            }
            ("display" | "to_string_lossy", T::Named(p), 0) if p == "Path" => {
                (format!("str({x})"), T::Str)
            }
            ("to_path_buf" | "as_path" | "to_owned" | "clone", T::Named(p), 0) if p == "Path" => (x, t),
            ("duration_since", T::Named(p), 1) if p == "SystemTime" && a0 == "0" => (
                x,
                T::Res(Box::new(T::Named("EpochNanos".into())), Box::new(T::Str)),
            ),
            ("as_secs", T::Named(p), 0) if p == "EpochNanos" => {
                (format!("({x} // 1000000000)"), T::Int)
            }
            ("as_millis", T::Named(p), 0) if p == "EpochNanos" => {
                (format!("({x} // 1000000)"), T::Int)
            }
            ("as_micros", T::Named(p), 0) if p == "EpochNanos" => (format!("({x} // 1000)"), T::Int),
            ("as_nanos", T::Named(p), 0) if p == "EpochNanos" => (x, T::Int),
            ("trim_end_matches", T::Str, 1) if a[0].1 == T::Str => {
                let f = self.help("_trim_end");
                (format!("{f}({x}, {a0})"), T::Str)
            }
            ("trim_start_matches", T::Str, 1) if a[0].1 == T::Str => {
                let f = self.help("_trim_start");
                (format!("{f}({x}, {a0})"), T::Str)
            }
            ("eq_ignore_ascii_case", T::Str, 1) => (
                format!("({x}.encode().lower() == {a0}.encode().lower())"),
                T::Bool,
            ),
            ("is_whitespace", T::Str, 0) => {
                let f = self.help("_is_space");
                (format!("{f}({x})"), T::Bool)
            }
            ("dedup", T::List(_), 0) => (
                format!("{x}.__setitem__(slice(None), [_v for _i, _v in enumerate({x}) if _i == 0 or _v != {x}[_i - 1]])"),
                T::Unit,
            ),
            ("truncate", T::List(_), 1) => {
                (format!("{x}.__delitem__(slice({a0}, None))"), T::Unit)
            }
            ("next", T::List(e), 0) if fresh_iter(&m.receiver) => {
                let f = self.help("_get");
                (format!("{f}({x}, 0)"), opt((**e).clone()))
            }
            ("parse", T::Str, 0) => {
                let want = m.turbofish.as_ref().and_then(|f| match f.args.first() {
                    Some(syn::GenericArgument::Type(syn::Type::Path(p))) => {
                        p.path.get_ident().map(|i| i.to_string())
                    }
                    _ => None,
                });
                let (lo, hi) = match want.or_else(|| self.want.clone()).as_deref() {
                    Some("i32") => ("-2**31", "2**31 - 1"),
                    Some("i64" | "isize") => ("-2**63", "2**63 - 1"),
                    Some("u32") => ("0", "2**32 - 1"),
                    Some("u64" | "usize") => ("0", "2**64 - 1"),
                    _ => return no("parse の型が分からないか未対応"),
                };
                self.help("RsError");
                let f = self.help("_parse_int");
                (
                    format!("{f}({x}, {lo}, {hi})"),
                    T::Res(Box::new(T::Int), Box::new(T::Str)),
                )
            }
            // 整数の桁あふれは Rust でも panic(debug)なので、収まる範囲では同じ値
            ("pow", T::Int, 1) => (format!("({x} ** {a0})"), T::Int),
            // Rust の round は 0.5 を 0 から遠い側へ(Python の round は偶数寄せ)
            ("round", T::Float, 0) => (
                format!("(lambda v: __import__(\"math\").copysign(__import__(\"math\").floor(abs(v) + 0.5), v))({x})"),
                t,
            ),
            ("trunc", T::Float, 0) => (
                format!("(lambda v: __import__(\"math\").copysign(__import__(\"math\").floor(abs(v)), v))({x})"),
                t,
            ),
            ("signum", T::Int, 0) => (format!("(lambda v: (v > 0) - (v < 0))({x})"), t),
            // Rust の find はバイト位置を返す
            ("find", T::Str, 1) if a[0].1 == T::Str => (
                format!("(lambda s, p: None if s.find(p) < 0 else len(s[:s.find(p)].encode()))({x}, {a0})"),
                opt(T::Int),
            ),
            ("floor" | "ceil", T::Float, 0) => {
                self.help("math");
                (
                    format!("(lambda _f: math.copysign(math.{name}(_f), _f) if math.isfinite(_f) else _f)({x})"),
                    T::Float,
                )
            }
            // 受け手は char(Rust の str にはこれらのメソッドが無い)
            ("is_alphabetic", T::Str, 0) => (format!("{x}.isalpha()"), T::Bool),
            ("is_numeric", T::Str, 0) => (format!("{x}.isnumeric()"), T::Bool),
            ("is_alphanumeric", T::Str, 0) => (format!("{x}.isalnum()"), T::Bool),
            ("is_whitespace", T::Str, 0) => (format!("{x}.isspace()"), T::Bool),
            ("is_uppercase", T::Str, 0) => (format!("{x}.isupper()"), T::Bool),
            ("is_lowercase", T::Str, 0) => (format!("{x}.islower()"), T::Bool),
            ("checked_div" | "checked_rem", T::Int, 1) => {
                let f = self.help(if name == "checked_div" { "_div" } else { "_rem" });
                let n = self.temp("n");
                let d = self.temp("d");
                self.pre.push(format!("{n} = {x}"));
                self.pre.push(format!("{d} = {a0}"));
                (
                    format!("(None if {d} == 0 or ({n} == -2**63 and {d} == -1) else {f}({n}, {d}))"),
                    opt(T::Int),
                )
            }
            ("is_ascii_digit", T::Str, 0) => (format!("(\"0\" <= {x} <= \"9\")"), T::Bool),
            ("is_ascii_alphabetic", T::Str, 0) => {
                (format!("({x}.isascii() and {x}.isalpha())"), T::Bool)
            }
            ("is_ascii_alphanumeric", T::Str, 0) => {
                (format!("({x}.isascii() and {x}.isalnum())"), T::Bool)
            }
            ("to_digit", T::Str, 1) if a0 == "10" => (
                format!("(int({x}) if \"0\" <= {x} <= \"9\" else None)"),
                opt(T::Int),
            ),
            ("join", T::Named(p), 1) if p == "Path" => {
                (format!("({x} / {a0})"), t.clone())
            }
            ("parent", T::Named(p), 0) if p == "Path" => {
                (format!("(None if {x}.parent == {x} else {x}.parent)"), opt(t.clone()))
            }
            ("exists", T::Named(p), 0) if p == "Path" => (format!("{x}.exists()"), T::Bool),
            ("is_file", T::Named(p), 0) if p == "Path" => (format!("{x}.is_file()"), T::Bool),
            ("is_dir", T::Named(p), 0) if p == "Path" => (format!("{x}.is_dir()"), T::Bool),
            ("elapsed", T::Named(p), 0) if p == "Instant" => {
                (format!("(time.monotonic() - {x})"), T::Named("Duration".into()))
            }
            ("as_secs", T::Named(p), 0) if p == "Duration" => (format!("int({x})"), T::Int),
            ("as_millis", T::Named(p), 0) if p == "Duration" => {
                (format!("int({x} * 1000)"), T::Int)
            }
            ("as_secs_f64", T::Named(p), 0) if p == "Duration" => (x, T::Float),
            // 結果は型の範囲で止まる。型が分からなければ訳さない(黙って違う値にしない)
            (
                "saturating_sub" | "saturating_add" | "saturating_mul" | "checked_sub"
                | "checked_add" | "checked_mul" | "wrapping_sub" | "wrapping_add" | "wrapping_mul",
                T::Int,
                1,
            ) => {
                let width = match &*m.receiver {
                    Expr::MethodCall(c) if c.method == "len" => Some("usize".to_string()),
                    Expr::Path(p) => p.path.get_ident().and_then(|i| self.m.widths.get(&i.to_string()).cloned()),
                    Expr::Field(f) => match &f.member {
                        syn::Member::Named(i) => self.m.widths.get(&i.to_string()).cloned(),
                        _ => None,
                    },
                    _ => None,
                };
                let (signed, bits) = match width.as_deref() {
                    Some("i8") => (true, 8),
                    Some("i16") => (true, 16),
                    Some("i32") => (true, 32),
                    Some("i64" | "isize") => (true, 64),
                    Some("u8") => (false, 8),
                    Some("u16") => (false, 16),
                    Some("u32") => (false, 32),
                    Some("u64" | "usize") => (false, 64),
                    _ => return no("整数の型が分からない(saturating_/checked_/wrapping_)"),
                };
                let (lo, hi) = if signed {
                    (format!("-2**{}", bits - 1), format!("2**{} - 1", bits - 1))
                } else {
                    ("0".to_string(), format!("2**{bits} - 1"))
                };
                let (kind, op) = name.split_once('_').unwrap_or(("", ""));
                let op = match op {
                    "sub" => "-",
                    "add" => "+",
                    _ => "*",
                };
                let raw = format!("{x} {op} {a0}");
                match kind {
                    "saturating" => (format!("max({lo}, min({raw}, {hi}))"), T::Int),
                    "checked" => (
                        format!("(lambda r: r if {lo} <= r <= {hi} else None)({raw})"),
                        opt(T::Int),
                    ),
                    _ => (format!("((({raw}) - ({lo})) % 2**{bits} + ({lo}))"), T::Int),
                }
            }
            ("unsigned_abs", T::Int, 0) => (format!("abs({x})"), T::Int),
            ("is_positive", T::Int, 0) => (format!("({x} > 0)"), T::Bool),
            ("is_power_of_two", T::Int, 0) => {
                (format!("(lambda v: v > 0 and v & (v - 1) == 0)({x})"), T::Bool)
            }
            ("clamp", T::Int | T::Float, 2) => {
                (format!("max({a0}, min({x}, {a1}))"), t.clone())
            }
            ("unwrap_or_default", T::Res(e, _) | T::Opt(e), 0) => {
                let d = match **e {
                    T::Str => "\"\"",
                    T::Int => "0",
                    T::List(_) => "[]",
                    _ => return no("unwrap_or_default の型が分からない"),
                };
                let v = self.temp("o");
                if matches!(t, T::Res(..)) {
                    let err = self.help("RsError");
                    self.pre.push("try:".into());
                    self.pre.push(format!("    {v} = {x}"));
                    self.pre.push(format!("except {err}:"));
                    self.pre.push(format!("    {v} = {d}"));
                    (v, (**e).clone())
                } else {
                    self.pre.push(format!("{v} = {x}"));
                    (format!("({d} if {v} is None else {v})"), (**e).clone())
                }
            }
            // Err は例外なので、そのまま値になる
            ("unwrap" | "expect", T::Res(e, _), _) => (x, (**e).clone()),
            _ => {
                let _ = u;
                // 覚えた規則(本物の Rust と一致を確かめたもの)
                let args: Vec<(&str, String)> = a
                    .iter()
                    .map(|(v, ty)| (v.as_str(), format!("{ty:?}")))
                    .collect();
                if let Some((py, ret)) = crate::learned::apply(&format!("{t:?}"), &name, &x, &args) {
                    let ty = match ret.as_str() {
                        "Int" => T::Int,
                        "Float" => T::Float,
                        "Bool" => T::Bool,
                        "Str" => T::Str,
                        _ => T::Unknown,
                    };
                    if ty != T::Unknown {
                        if py.contains("math.") {
                            self.help("math");
                        }
                        return Ok((py, ty));
                    }
                }
                return no(format!("メソッド `.{name}()` は未対応か型が分からない({t:?})"));
            }
        })
    }

    /// クロージャや Result を受けるメソッド。該当しなければ None。
    fn adapter(
        &mut self,
        m: &syn::ExprMethodCall,
        name: &str,
        x: &str,
        t: &T,
    ) -> R<Option<(String, T)>> {
        let n = m.args.len();
        let opt = |t: T| T::Opt(Box::new(t));
        let x = x.to_string();
        // 成否の判定。変数に入れた後の Result は値しか持たないので扱わない(呼び出しに直接なら可)
        if matches!(t, T::Res(..))
            && matches!(name, "is_ok" | "is_err")
            && n == 0
            && !matches!(&*m.receiver, Expr::Path(_))
        {
            let v = self.temp("ok");
            self.help("RsError");
            self.pre.push("try:".into());
            self.pre.push(format!("    {x}"));
            self.pre.push(format!("    {v} = True"));
            self.pre.push("except RsError:".into());
            self.pre.push(format!("    {v} = False"));
            let v = if name == "is_ok" {
                v
            } else {
                format!("(not {v})")
            };
            return Ok(Some((v, T::Bool)));
        }
        if let T::Res(ok, bad) = t {
            let ok = (**ok).clone();
            let bad = (**bad).clone();
            let (handler, rt) = match (name, n) {
                ("ok", 0) => (vec!["{v} = None".to_string()], opt(ok)),
                ("unwrap_or", 1) => {
                    let d = self.expr(&m.args[0])?.0;
                    (vec![format!("{{v}} = {d}")], ok)
                }
                ("map_err", 1) | ("unwrap_or_else", 1) => {
                    let e = self.temp("e");
                    let (names, body, bt) =
                        self.closure(&m.args[0], std::slice::from_ref(&bad))?;
                    let call = format!("(lambda {}: {body})({e}.value)", names[0]);
                    let line = if name == "map_err" {
                        let err = self.help("RsError");
                        format!("raise {err}({call})")
                    } else {
                        format!("{{v}} = {call}")
                    };
                    let rt = if name == "map_err" {
                        T::Res(Box::new(ok.clone()), Box::new(bt))
                    } else if ok == T::Unknown {
                        bt
                    } else {
                        ok
                    };
                    (vec![format!("!{e}"), line], rt)
                }
                _ => return Ok(None),
            };
            let v = self.temp("r");
            let err = self.help("RsError");
            let mut handler = handler.into_iter().peekable();
            let bind = handler
                .peek()
                .and_then(|h| h.strip_prefix('!'))
                .map(String::from);
            if bind.is_some() {
                handler.next();
            }
            self.pre.push("try:".into());
            self.pre.push(format!("    {v} = {x}"));
            self.pre.push(match bind {
                Some(e) => format!("except {err} as {e}:"),
                None => format!("except {err}:"),
            });
            for h in handler {
                self.pre.push(format!("    {}", h.replace("{v}", &v)));
            }
            return Ok(Some((v, rt)));
        }
        if let T::Opt(inner) = t {
            let inner = (**inner).clone();
            return Ok(match (name, n) {
                ("ok_or" | "ok_or_else" | "context", 1) => {
                    let why = if name == "ok_or_else" {
                        let (_, body, _) = self.closure(&m.args[0], &[])?;
                        body
                    } else {
                        self.expr(&m.args[0])?.0
                    };
                    let v = self.temp("o");
                    let err = self.help("RsError");
                    self.pre.push(format!("{v} = {x}"));
                    self.pre.push(format!("if {v} is None:"));
                    self.pre.push(format!("    raise {err}({why})"));
                    Some((v, T::Res(Box::new(inner), Box::new(T::Unknown))))
                }
                ("unwrap_or_else", 1) => {
                    let (_, body, bt) = self.closure(&m.args[0], &[])?;
                    let v = self.temp("o");
                    self.pre.push(format!("{v} = {x}"));
                    let rt = if inner == T::Unknown { bt } else { inner };
                    Some((format!("({body} if {v} is None else {v})"), rt))
                }
                ("filter" | "is_some_and", 1) => {
                    let (param, body, _) = self.lambda1(&m.args[0], &inner)?;
                    let v = self.temp("o");
                    self.pre.push(format!("{v} = {x}"));
                    let call = format!("(lambda {param}: {body})({v})");
                    Some(if name == "filter" {
                        (
                            format!("({v} if {v} is not None and {call} else None)"),
                            t.clone(),
                        )
                    } else {
                        (format!("({v} is not None and {call})"), T::Bool)
                    })
                }
                _ => None,
            });
        }
        let el = match t {
            T::List(e) | T::Set(e) => (**e).clone(),
            _ => return Ok(None),
        };
        if n != 1 {
            return Ok(None);
        }
        if !matches!(
            name,
            "filter_map" | "flat_map" | "sort_by_key" | "min_by_key" | "max_by_key" | "retain"
                | "find"
        ) {
            return Ok(None);
        }
        let (v, body, bt) = if matches!(name, "sort_by_key" | "min_by_key" | "max_by_key") {
            self.lambda1(&m.args[0], &el)?
        } else {
            let (names, body, bt) = self.closure(&m.args[0], std::slice::from_ref(&el))?;
            (names[0].clone(), body, bt)
        };
        Ok(Some(match name {
            "filter_map" => {
                let y = self.temp("y");
                let inner = match bt {
                    T::Opt(i) => *i,
                    _ => return no("filter_map の戻り値の型が分からない"),
                };
                (
                    format!("[{y} for {v} in {x} if ({y} := {body}) is not None]"),
                    list(inner),
                )
            }
            "flat_map" => {
                let y = self.temp("y");
                let inner = match bt {
                    T::List(i) => *i,
                    _ => return no("flat_map の戻り値の型が分からない"),
                };
                (format!("[{y} for {v} in {x} for {y} in {body}]"), list(inner))
            }
            "sort_by_key" if matches!(t, T::List(_)) => {
                (format!("{x}.sort(key=lambda {v}: {body})"), T::Unit)
            }
            "min_by_key" => (
                format!("min({x}, key=lambda {v}: {body}, default=None)"),
                opt(el),
            ),
            // Rust の max_by_key は同じ値なら後ろの要素
            "max_by_key" => (
                format!("max(reversed({x}), key=lambda {v}: {body}, default=None)"),
                opt(el),
            ),
            "retain" if matches!(t, T::List(_)) => (
                format!("{x}.__setitem__(slice(None), [{v} for {v} in {x} if {body}])"),
                T::Unit,
            ),
            "find" => (
                format!("next(({v} for {v} in {x} if {body}), None)"),
                opt(el),
            ),
            _ => return Ok(None),
        }))
    }

    /// `format!` の中身 → Python の式。
    fn format(&mut self, args: &[Expr]) -> R<String> {
        let Some(Expr::Lit(syn::ExprLit {
            lit: Lit::Str(f), ..
        })) = args.first()
        else {
            return no("書式は文字列定数だけ対応");
        };
        let fmt = f.value();
        let mut rest = args[1..].iter();
        let mut parts: Vec<String> = vec![];
        let mut text = String::new();
        let mut chars = fmt.chars().peekable();
        while let Some(c) = chars.next() {
            if (c == '{' || c == '}') && chars.peek() == Some(&c) {
                chars.next();
                text.push(c);
                continue;
            }
            if c != '{' {
                text.push(c);
                continue;
            }
            let mut spec = String::new();
            for c in chars.by_ref() {
                if c == '}' {
                    break;
                }
                spec.push(c);
            }
            if !text.is_empty() {
                parts.push(quote(&std::mem::take(&mut text)));
            }
            let (name, fs) = spec.split_once(':').unwrap_or((&spec, ""));
            let (v, t) = if name.is_empty() {
                self.expr(rest.next().ok_or("書式の引数が足りない")?)?
            } else {
                let p: Expr = syn::parse_str(name).map_err(|_| "書式の名前")?;
                self.expr(&p)?
            };
            if fs == "?" && !matches!(t, T::Int | T::Bool) {
                // 型から書式が決まるものだけ。文字列は `char` と区別できないので扱わない
                let Some(code) = debug_code("_d", &t, 0, self.m) else {
                    return no("{:?} はderive(Debug) の型と、基本の型・Vec・Option などだけ対応");
                };
                if code.contains("_show(") {
                    self.help("_show");
                }
                if code.contains("_fdbg(") {
                    self.help("_fdbg");
                }
                parts.push(format!("(lambda _d: {code})({v})"));
                continue;
            }
            if fs.is_empty() || fs == "?" {
                if t == T::Str {
                    parts.push(v);
                } else if t == T::Int {
                    parts.push(format!("str({v})"));
                } else {
                    let f = self.help("_show");
                    parts.push(format!("{f}({v})"));
                }
                continue;
            }
            let ok = crate::util::rxc(r"^([<>^]?)(\+?)(0?\d*)(\.\d+)?$")
                .ok()
                .and_then(|r| r.captures(fs))
                .ok_or("この書式指定は未対応")?;
            let (align, sign, width, prec) = (
                ok[1].to_string(),
                ok[2].to_string(),
                ok[3].to_string(),
                ok.get(4).map_or("", |m| m.as_str()).to_string(),
            );
            let py_spec = match (&t, prec.is_empty()) {
                (T::Float, false) => format!("{align}{sign}{width}{prec}f"),
                (T::Int, true) => format!("{align}{sign}{width}d"),
                (T::Str, true) if !width.starts_with('0') && sign.is_empty() => {
                    let a = if align.is_empty() { "<" } else { &align };
                    format!("{a}{width}")
                }
                _ => return no("この型の書式指定は未対応"),
            };
            parts.push(format!("format({v}, {})", quote(&py_spec)));
        }
        if !text.is_empty() {
            parts.push(quote(&text));
        }
        if rest.next().is_some() {
            return no("書式の引数が多い");
        }
        Ok(if parts.is_empty() {
            "\"\"".into()
        } else {
            parts.join(" + ")
        })
    }

    fn macro_args(mac: &syn::Macro) -> R<Vec<Expr>> {
        mac.parse_body_with(Punctuated::<Expr, syn::Token![,]>::parse_terminated)
            .map(|p| p.into_iter().collect())
            .map_err(|_| "マクロの引数を読めない".into())
    }

    fn macro_value(&mut self, mac: &syn::Macro) -> R<(String, T)> {
        let name = path_str(&mac.path);
        Ok(match name.as_str() {
            "format" | "anyhow" | "anyhow::anyhow" => {
                (self.format(&Self::macro_args(mac)?)?, T::Str)
            }
            "vec" => {
                if let Ok(r) = syn::parse_str::<Expr>(&format!("[{}]", mac.tokens)) {
                    let (s, t) = self.expr(&r)?;
                    (s, t)
                } else {
                    return no("vec! の形");
                }
            }
            "matches" => return no("matches! は未対応"),
            _ => return no(format!("マクロ `{name}!` は未対応")),
        })
    }

    /// 文として使うマクロ。
    fn macro_stmt(&mut self, mac: &syn::Macro, out: &mut Vec<String>) -> R<()> {
        let name = path_str(&mac.path);
        match name.as_str() {
            "println" | "print" | "eprintln" | "eprint" => {
                let a = Self::macro_args(mac)?;
                let s = if a.is_empty() {
                    "\"\"".into()
                } else {
                    self.format(&a)?
                };
                let mut extra = String::new();
                if !name.ends_with("ln") {
                    extra.push_str(", end=\"\"");
                }
                if name.starts_with('e') {
                    self.help("sys");
                    extra.push_str(", file=sys.stderr");
                }
                out.append(&mut self.pre);
                out.push(format!("print({s}{extra})"));
            }
            "bail" | "anyhow::bail" => {
                let s = self.format(&Self::macro_args(mac)?)?;
                let err = self.help("RsError");
                out.append(&mut self.pre);
                out.push(format!("raise {err}({s})"));
            }
            "ensure" | "anyhow::ensure" => {
                let a = Self::macro_args(mac)?;
                if a.len() < 2 {
                    return no("ensure! の引数");
                }
                let c = self.expr(&a[0])?.0;
                out.append(&mut self.pre);
                let s = self.format(&a[1..])?;
                if !self.pre.is_empty() {
                    return no("ensure! のメッセージに文が必要な式がある");
                }
                let err = self.help("RsError");
                out.push(format!("if not {c}:"));
                out.push(format!("    raise {err}({s})"));
            }
            "tracing::info" | "tracing::warn" | "tracing::error" | "tracing::debug" | "info"
            | "warn" | "error" | "debug" => {
                let s = self.format(&Self::macro_args(mac)?)?;
                let level = match name.rsplit("::").next() {
                    Some("warn") => "warning",
                    Some(x) => x,
                    None => "info",
                }
                .to_string();
                self.help("logging");
                out.append(&mut self.pre);
                out.push(format!("logging.{level}({s})"));
            }
            "assert" | "debug_assert" => {
                let a = Self::macro_args(mac)?;
                let c = self.expr(a.first().ok_or("assert")?)?.0;
                out.append(&mut self.pre);
                out.push(format!("assert {c}"));
            }
            "assert_eq" | "assert_ne" => {
                let a = Self::macro_args(mac)?;
                if a.len() < 2 {
                    return no("assert_eq の引数");
                }
                let l = self.expr(&a[0])?.0;
                let r = self.expr(&a[1])?.0;
                let op = if name.ends_with("eq") { "==" } else { "!=" };
                out.append(&mut self.pre);
                out.push(format!("assert {l} {op} {r}"));
            }
            "panic" | "unreachable" | "todo" | "unimplemented" => {
                let a = Self::macro_args(mac)?;
                let s = if a.is_empty() {
                    quote(&name)
                } else {
                    self.format(&a)?
                };
                out.append(&mut self.pre);
                out.push(format!("raise RuntimeError({s})"));
            }
            _ => {
                let (s, _) = self.macro_value(mac)?;
                out.append(&mut self.pre);
                out.push(s);
            }
        }
        Ok(())
    }

    fn deliver(dest: &Dest, v: String, t: &T, out: &mut Vec<String>) {
        match dest {
            Dest::Drop => {
                if v != "None" {
                    out.push(v);
                }
            }
            Dest::Set(n) => out.push(format!("{n} = {v}")),
            Dest::Return => {
                if *t == T::Unit && v != "None" {
                    out.push(v);
                } else {
                    out.push(format!("return {v}"));
                }
            }
        }
    }

    /// 波括弧の中。文ごとに変換し、失敗した文だけ NotImplementedError にする。
    fn block(&mut self, b: &syn::Block, dest: &Dest, todos: &mut Vec<String>) -> (Vec<String>, T) {
        self.scopes.push(HashMap::new());
        let mut out = vec![];
        let mut t = T::Unit;
        for (i, s) in b.stmts.iter().enumerate() {
            let tail = i + 1 == b.stmts.len();
            let mut lines = vec![];
            match self.stmt(s, tail, dest, &mut lines, todos) {
                Ok(x) => {
                    out.append(&mut lines);
                    if tail {
                        t = x;
                    }
                }
                Err(why) => {
                    self.pre.clear();
                    if let Stmt::Local(l) = s {
                        self.define_unknown(&l.pat);
                    }
                    out.push(format!(
                        "raise NotImplementedError({})",
                        quote(&format!("TODO(rust2py): {why}"))
                    ));
                    todos.push(why);
                }
            }
        }
        self.scopes.pop();
        (out, t)
    }

    fn define_unknown(&mut self, p: &Pat) {
        match p {
            Pat::Ident(i) => {
                self.bind(&i.ident.to_string(), T::Unknown);
            }
            Pat::Type(x) => self.define_unknown(&x.pat),
            Pat::Tuple(t) => t.elems.iter().for_each(|x| self.define_unknown(x)),
            Pat::TupleStruct(t) => t.elems.iter().for_each(|x| self.define_unknown(x)),
            _ => {}
        }
    }

    fn stmt(
        &mut self,
        s: &Stmt,
        tail: bool,
        dest: &Dest,
        out: &mut Vec<String>,
        todos: &mut Vec<String>,
    ) -> R<T> {
        match s {
            Stmt::Local(l) => {
                let (pat, declared) = match &l.pat {
                    Pat::Type(p) => (&*p.pat, Some(ty(&p.ty, self.me.as_deref()))),
                    p => (p, None),
                };
                // `let n: i64 = s.parse()?` の型を parse へ伝える
                self.want = match &l.pat {
                    Pat::Type(p) => match &*p.ty {
                        syn::Type::Path(p) => p.path.get_ident().map(|i| i.to_string()),
                        _ => None,
                    },
                    _ => None,
                };
                let Some(init) = &l.init else {
                    let t = declared.unwrap_or(T::Unknown);
                    self.pattern_names(pat, &t)?;
                    return Ok(T::Unit);
                };
                if let Some((_, other)) = &init.diverge {
                    // let Some(x) = e else { .. };
                    let (v, t) = self.expr(&init.expr)?;
                    let (name, inner) = self.some_pattern(pat, &t)?;
                    out.append(&mut self.pre);
                    let tmp = self.temp("o");
                    out.push(format!("{tmp} = {v}"));
                    out.push(format!("if {tmp} is None:"));
                    let mut body = vec![];
                    self.flow(other, &Dest::Drop, &mut body)?;
                    indent(out, body);
                    let n = self.bind(&name, inner);
                    out.push(format!("{n} = {tmp}"));
                    return Ok(T::Unit);
                }
                let e = &*init.expr;
                if matches!(e, Expr::Loop(_)) {
                    let tmp = self.temp("v");
                    let mut lines = vec![];
                    self.effect(e, &Dest::Set(tmp.clone()), false, &mut lines, todos)?;
                    out.append(&mut lines);
                    let t = declared.unwrap_or(T::Int);
                    let n = self.pattern_names(pat, &t)?;
                    out.push(format!("{n} = {tmp}"));
                    return Ok(T::Unit);
                }
                if matches!(e, Expr::If(_) | Expr::Match(_) | Expr::Block(_)) {
                    let tmp = self.temp("v");
                    let mut lines = vec![];
                    let t = self.flow(e, &Dest::Set(tmp.clone()), &mut lines)?;
                    out.append(&mut self.pre);
                    out.append(&mut lines);
                    let n = self.pattern_names(pat, &declared.unwrap_or(t))?;
                    out.push(format!("{n} = {tmp}"));
                    return Ok(T::Unit);
                }
                let (mut v, mut t) = self.expr(e)?;
                if let Some(d) = &declared {
                    (v, t) = coerce_collect(e, v, t, d);
                }
                let t = match declared {
                    // `Vec<_>` のような穴のある型は、式から分かった型を使う
                    Some(T::List(e)) if *e == T::Unknown && matches!(t, T::List(_)) => t,
                    Some(d) if d != T::Unknown => d,
                    _ => t,
                };
                if matches!(&t, T::Named(n) if self.m.copy.contains(n))
                    && matches!(e, Expr::Path(_) | Expr::Field(_) | Expr::Index(_))
                {
                    self.help("copy");
                    v = format!("copy.copy({v})");
                }
                out.append(&mut self.pre);
                let n = self.pattern_names(pat, &t)?;
                out.push(format!("{n} = {v}"));
                Ok(T::Unit)
            }
            // `use` は名前を変えないので出力しない。`const` は代入にする
            Stmt::Item(syn::Item::Use(_)) => Ok(T::Unit),
            Stmt::Item(syn::Item::Const(c)) => {
                let (v, _) = self.expr(&c.expr)?;
                out.append(&mut self.pre);
                let n = self.bind(&c.ident.to_string(), ty(&c.ty, self.me.as_deref()));
                out.push(format!("{n} = {v}"));
                Ok(T::Unit)
            }
            Stmt::Item(_) => no("関数内の定義は未対応"),
            Stmt::Macro(m) => {
                if tail
                    && m.semi_token.is_none()
                    && matches!(path_str(&m.mac.path).as_str(), "format" | "vec")
                {
                    let (v, t) = self.macro_value(&m.mac)?;
                    out.append(&mut self.pre);
                    Self::deliver(dest, v, &t, out);
                    return Ok(t);
                }
                self.macro_stmt(&m.mac, out)?;
                Ok(T::Unit)
            }
            Stmt::Expr(e, semi) => {
                let value = tail && semi.is_none();
                let d = if value { dest.clone() } else { Dest::Drop };
                self.effect(e, &d, value, out, todos)
            }
        }
    }

    /// 式の文。
    fn effect(
        &mut self,
        e: &Expr,
        dest: &Dest,
        value: bool,
        out: &mut Vec<String>,
        todos: &mut Vec<String>,
    ) -> R<T> {
        match e {
            Expr::Macro(m)
                if !matches!(path_str(&m.mac.path).as_str(), "format" | "vec") =>
            {
                self.macro_stmt(&m.mac, out)?;
                Ok(T::Unit)
            }
            Expr::If(_) | Expr::Match(_) | Expr::Block(_) => {
                let mut lines = vec![];
                let t = self.flow_with(e, dest, &mut lines, todos)?;
                out.append(&mut self.pre);
                out.append(&mut lines);
                Ok(t)
            }
            Expr::Return(r) => {
                match &r.expr {
                    Some(x) => {
                        let (v, t) = self.expr(x)?;
                        let (v, t) = coerce_collect(x, v, t, &self.ret);
                        out.append(&mut self.pre);
                        Self::deliver(&Dest::Return, v, &t, out);
                    }
                    None => out.push("return".into()),
                }
                Ok(T::Unknown)
            }
            Expr::Break(b) => {
                if b.label.is_some() || b.expr.is_some() {
                    if let (None, Some(x), Some(Some(var))) = (&b.label, &b.expr, self.loops.last())
                    {
                        let var = var.clone();
                        let v = self.expr(x)?.0;
                        out.append(&mut self.pre);
                        out.push(format!("{var} = {v}"));
                        out.push("break".into());
                        return Ok(T::Unknown);
                    }
                    return no("ラベル付き break は未対応");
                }
                out.push("break".into());
                Ok(T::Unknown)
            }
            Expr::Continue(c) if c.label.is_none() => {
                out.push("continue".into());
                Ok(T::Unknown)
            }
            Expr::Assign(a) => {
                let (v, _) = self.expr(&a.right)?;
                let target = self.place(&a.left)?;
                out.append(&mut self.pre);
                out.push(format!("{target} = {v}"));
                Ok(T::Unit)
            }
            Expr::Binary(b) if compound(&b.op).is_some() => {
                let op = compound(&b.op).unwrap();
                let (_, lt) = self.expr(&b.left)?;
                self.pre.clear();
                let target = self.place(&b.left)?;
                let (v, rt) = self.expr(&b.right)?;
                let t = if lt == T::Unknown { rt } else { lt };
                let line = match (op, &t) {
                    ("+", T::Int | T::Float | T::Str) | ("-" | "*", T::Int | T::Float) => {
                        format!("{target} {op}= {v}")
                    }
                    ("/", T::Float) if nonzero_literal(&b.right) => format!("{target} /= {v}"),
                    ("/", T::Float) => {
                        let f = self.help("_fdiv");
                        self.help("math");
                        format!("{target} = {f}({target}, {v})")
                    }
                    ("/", T::Int) => {
                        let f = self.help("_div");
                        format!("{target} = {f}({target}, {v})")
                    }
                    ("%", T::Int) => {
                        let f = self.help("_rem");
                        format!("{target} = {f}({target}, {v})")
                    }
                    ("&" | "|" | "^" | ">>", T::Int) => format!("{target} {op}= {v}"),
                    _ => return no("複合代入の型が分からないか未対応"),
                };
                out.append(&mut self.pre);
                out.push(line);
                Ok(T::Unit)
            }
            Expr::While(w) => {
                if w.label.is_some() {
                    return no("ラベル付きループは未対応");
                }
                self.loops.push(None);
                let r = self.while_loop(w, out, todos);
                self.loops.pop();
                r
            }
            Expr::Loop(l) => {
                if l.label.is_some() {
                    return no("ラベル付きループは未対応");
                }
                let var = match dest {
                    Dest::Set(n) => Some(n.clone()),
                    Dest::Return => Some(self.temp("loop")),
                    Dest::Drop => None,
                };
                self.loops.push(var.clone());
                let (body, _) = self.block(&l.body, &Dest::Drop, todos);
                self.loops.pop();
                out.push("while True:".into());
                indent(out, body);
                if let (Dest::Return, Some(v), true) = (dest, var, value) {
                    if !matches!(self.ret, T::Unit) {
                        out.push(format!("return {v}"));
                    }
                }
                Ok(T::Unknown)
            }
            Expr::ForLoop(f) => {
                if f.label.is_some() {
                    return no("ラベル付きループは未対応");
                }
                let (iter, el) = match &*f.expr {
                    Expr::Range(r) => self.range(r)?,
                    Expr::Paren(p) => match &*p.expr {
                        Expr::Range(r) => self.range(r)?,
                        _ => return no("for の対象"),
                    },
                    x => {
                        let (s, t) = self.expr(x)?;
                        match t {
                            T::List(e) | T::Set(e) => (s, *e),
                            T::Dict(k, v) => (format!("{s}.items()"), T::Tuple(vec![*k, *v])),
                            _ => return no("for の対象の型が分からない"),
                        }
                    }
                };
                out.append(&mut self.pre);
                self.scopes.push(HashMap::new());
                let name = self.pattern_names(&f.pat, &el);
                let r = name.map(|name| {
                    self.loops.push(None);
                    let (mut body, _) = self.block(&f.body, &Dest::Drop, todos);
                    self.loops.pop();
                    // `for mut p in arr` は要素の写しを書き換える
                    if matches!(&*f.pat, Pat::Ident(i) if i.mutability.is_some())
                        && matches!(&el, T::Named(n) if self.m.copy.contains(n))
                    {
                        self.help("copy");
                        body.insert(0, format!("{name} = copy.copy({name})"));
                    }
                    out.push(format!("for {name} in {iter}:"));
                    indent(out, body);
                    T::Unit
                });
                self.scopes.pop();
                r
            }
            Expr::MethodCall(m) if matches!(m.method.to_string().as_str(), "push" | "push_str") => {
                let (_, t) = self.expr(&m.receiver)?;
                self.pre.clear();
                if t == T::Str {
                    let target = self.place(&m.receiver)?;
                    let v = self.expr(m.args.first().ok_or("push")?)?.0;
                    out.append(&mut self.pre);
                    out.push(format!("{target} += {v}"));
                    return Ok(T::Unit);
                }
                let (v, t) = self.expr(e)?;
                out.append(&mut self.pre);
                Self::deliver(dest, v, &t, out);
                Ok(t)
            }
            _ => {
                let (mut v, mut t) = self.expr(e)?;
                if matches!(dest, Dest::Return) {
                    (v, t) = coerce_collect(e, v, t, &self.ret);
                }
                out.append(&mut self.pre);
                // 値を捨てる場所に残った名前だけの行は不要
                Self::deliver(dest, v, &t, out);
                Ok(t)
            }
        }
    }

    fn while_loop(
        &mut self,
        w: &syn::ExprWhile,
        out: &mut Vec<String>,
        todos: &mut Vec<String>,
    ) -> R<T> {
        if let Expr::Let(l) = &*w.cond {
            let (v, t) = self.expr(&l.expr)?;
            let mut head = std::mem::take(&mut self.pre);
            self.scopes.push(HashMap::new());
            let r = self.some_pattern(&l.pat, &t).map(|(name, inner)| {
                let n = self.bind(&name, inner);
                head.push(format!("{n} = {v}"));
                head.push(format!("if {n} is None:"));
                head.push("    break".into());
                let (body, _) = self.block(&w.body, &Dest::Drop, todos);
                out.push("while True:".into());
                indent(out, head);
                indent(out, body);
                T::Unit
            });
            self.scopes.pop();
            return r;
        }
        let c = self.expr(&w.cond)?.0;
        let pre = std::mem::take(&mut self.pre);
        let (body, _) = self.block(&w.body, &Dest::Drop, todos);
        if pre.is_empty() {
            out.push(format!("while {c}:"));
            indent(out, body);
        } else {
            out.push("while True:".into());
            indent(out, pre);
            out.push(format!("    if not {c}:"));
            out.push("        break".into());
            indent(out, body);
        }
        Ok(T::Unit)
    }

    fn range(&mut self, r: &syn::ExprRange) -> R<(String, T)> {
        let lo = match &r.start {
            Some(x) => self.expr(x)?.0,
            None => return no("始まりの無い範囲"),
        };
        let hi = match &r.end {
            Some(x) => self.expr(x)?.0,
            None => return no("終わりの無い範囲"),
        };
        let hi = if matches!(r.limits, syn::RangeLimits::Closed(_)) {
            format!("{hi} + 1")
        } else {
            hi
        };
        Ok((format!("range({lo}, {hi})"), T::Int))
    }

    fn some_pattern(&mut self, p: &Pat, t: &T) -> R<(String, T)> {
        let T::Opt(inner) = t else {
            return no("Option でない値への let パターン");
        };
        match p {
            Pat::TupleStruct(ts) if path_str(&ts.path) == "Some" && ts.elems.len() == 1 => {
                match &ts.elems[0] {
                    Pat::Ident(i) => Ok((i.ident.to_string(), (**inner).clone())),
                    _ => no("Some の中の形が複雑"),
                }
            }
            _ => no("このパターンは未対応"),
        }
    }

    /// パターン → (条件, 束縛する (名前, 値の式, 型))
    #[allow(clippy::type_complexity)]
    fn pattern(&mut self, p: &Pat, v: &str, t: &T) -> R<(Vec<String>, Vec<(String, String, T)>)> {
        let mut cond = vec![];
        let mut binds = vec![];
        match p {
            Pat::Wild(_) | Pat::Rest(_) => {}
            Pat::Reference(r) => return self.pattern(&r.pat, v, t),
            Pat::Paren(r) => return self.pattern(&r.pat, v, t),
            Pat::Ident(i) if i.subpat.is_none() => {
                let n = i.ident.to_string();
                if n == "None" {
                    cond.push(format!("{v} is None"));
                } else if self.m.consts.contains_key(&n) {
                    cond.push(format!("{v} == {}", py(&n)));
                } else {
                    binds.push((n, v.to_string(), t.clone()));
                }
            }
            Pat::Lit(l) => {
                let x = self.expr(&Expr::Lit(l.clone()))?.0;
                cond.push(format!("{v} == {x}"));
            }
            Pat::Or(o) => {
                let mut any = vec![];
                for c in &o.cases {
                    let (c, b) = self.pattern(c, v, t)?;
                    if !b.is_empty() || c.is_empty() {
                        return no("`|` の中の束縛は未対応");
                    }
                    any.push(c.join(" and "));
                }
                cond.push(format!("({})", any.join(" or ")));
            }
            Pat::Range(r) => {
                if let Some(a) = &r.start {
                    let a = self.expr(a)?.0;
                    cond.push(format!("{v} >= {a}"));
                }
                if let Some(b) = &r.end {
                    let b = self.expr(b)?.0;
                    let op = if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                        "<="
                    } else {
                        "<"
                    };
                    cond.push(format!("{v} {op} {b}"));
                }
            }
            Pat::Tuple(tp) => {
                for (i, x) in tp.elems.iter().enumerate() {
                    if matches!(x, Pat::Rest(_)) {
                        return no("タプルの `..` は未対応");
                    }
                    let it = match t {
                        T::Tuple(ts) => ts.get(i).cloned().unwrap_or(T::Unknown),
                        _ => T::Unknown,
                    };
                    let (c, b) = self.pattern(x, &format!("{v}[{i}]"), &it)?;
                    cond.extend(c);
                    binds.extend(b);
                }
            }
            Pat::Path(p) => {
                if let Some((e, n)) = self.variant(&p.path) {
                    cond.push(format!("isinstance({v}, {e}._{n})"));
                } else if path_str(&p.path) == "None" {
                    cond.push(format!("{v} is None"));
                } else if let Some(n) = p.path.get_ident().filter(|i| {
                    self.m.consts.contains_key(&i.to_string())
                }) {
                    cond.push(format!("{v} == {}", py(&n.to_string())));
                } else {
                    return no("このパターンの名前は未対応");
                }
            }
            Pat::TupleStruct(ts) => {
                if path_str(&ts.path) == "Some" && ts.elems.len() == 1 {
                    let T::Opt(inner) = t else {
                        return no("Option でない値への Some");
                    };
                    cond.push(format!("{v} is not None"));
                    let (c, b) = self.pattern(&ts.elems[0], v, inner)?;
                    cond.extend(c);
                    binds.extend(b);
                } else if let Some((e, n)) = self.variant(&ts.path) {
                    cond.push(format!("isinstance({v}, {e}._{n})"));
                    let types = self.m.enums[&e].iter().find(|x| x.0 == n).unwrap().1.clone();
                    for (i, x) in ts.elems.iter().enumerate() {
                        if matches!(x, Pat::Rest(_)) {
                            break;
                        }
                        let it = types.get(i).map_or(T::Unknown, |x| x.1.clone());
                        let (c, b) = self.pattern(x, &format!("{v}._{i}"), &it)?;
                        cond.extend(c);
                        binds.extend(b);
                    }
                } else {
                    return no("このパターンは未対応");
                }
            }
            Pat::Struct(s) => {
                let Some((e, n)) = self.variant(&s.path) else {
                    return no("構造体パターンは列挙型だけ対応");
                };
                cond.push(format!("isinstance({v}, {e}._{n})"));
                let types = self.m.enums[&e].iter().find(|x| x.0 == n).unwrap().1.clone();
                for f in &s.fields {
                    let syn::Member::Named(m) = &f.member else {
                        return no("番号つきフィールド");
                    };
                    let m = py(&m.to_string());
                    let it = types
                        .iter()
                        .find(|x| x.0 == m)
                        .map_or(T::Unknown, |x| x.1.clone());
                    let (c, b) = self.pattern(&f.pat, &format!("{v}.{m}"), &it)?;
                    cond.extend(c);
                    binds.extend(b);
                }
            }
            _ => return no("このパターンは未対応"),
        }
        Ok((cond, binds))
    }

    fn flow(&mut self, e: &Expr, dest: &Dest, out: &mut Vec<String>) -> R<T> {
        // 値として使う場合は、中で 1 文でも直せなければ全体を直せないとする
        let mut todos = vec![];
        let t = self.flow_with(e, dest, out, &mut todos)?;
        match todos.into_iter().next() {
            Some(why) => Err(why),
            None => Ok(t),
        }
    }

    /// if / match / ブロック。
    fn flow_with(
        &mut self,
        e: &Expr,
        dest: &Dest,
        out: &mut Vec<String>,
        todos: &mut Vec<String>,
    ) -> R<T> {
        match e {
            Expr::Block(b) => {
                if b.label.is_some() {
                    return no("ラベル付きブロックは未対応");
                }
                let (lines, t) = self.block(&b.block, dest, todos);
                out.extend(lines);
                Ok(t)
            }
            Expr::If(i) => {
                let (head, then, t) = if let Expr::Let(l) = &*i.cond {
                    let (v, vt) = self.expr(&l.expr)?;
                    out.append(&mut self.pre);
                    let tmp = if matches!(*l.expr, Expr::Path(_)) {
                        v
                    } else {
                        let tmp = self.temp("m");
                        out.push(format!("{tmp} = {v}"));
                        tmp
                    };
                    self.scopes.push(HashMap::new());
                    let r = self.pattern(&l.pat, &tmp, &vt).map(|(c, binds)| {
                        let mut body = vec![];
                        for (n, v, t) in binds {
                            let n = self.bind(&n, t);
                            body.push(format!("{n} = {v}"));
                        }
                        let (lines, t) = self.block(&i.then_branch, dest, todos);
                        body.extend(lines);
                        let c = if c.is_empty() {
                            "True".into()
                        } else {
                            c.join(" and ")
                        };
                        (c, body, t)
                    });
                    self.scopes.pop();
                    r?
                } else {
                    let c = self.expr(&i.cond)?.0;
                    out.append(&mut self.pre);
                    let (body, t) = self.block(&i.then_branch, dest, todos);
                    (c, body, t)
                };
                out.push(format!("if {head}:"));
                indent(out, then);
                if let Some((_, other)) = &i.else_branch {
                    let mut lines = vec![];
                    self.flow_with(other, dest, &mut lines, todos)?;
                    if lines.first().is_some_and(|l| l.starts_with("if ")) {
                        lines[0] = format!("el{}", lines[0]);
                        out.extend(lines);
                    } else {
                        out.push("else:".into());
                        indent(out, lines);
                    }
                }
                Ok(t)
            }
            Expr::Match(m) => self.match_expr(m, dest, out, todos),
            _ => {
                let (v, t) = self.expr(e)?;
                out.append(&mut self.pre);
                Self::deliver(dest, v, &t, out);
                Ok(t)
            }
        }
    }

    fn arm_body(
        &mut self,
        body: &Expr,
        dest: &Dest,
        todos: &mut Vec<String>,
    ) -> R<(Vec<String>, T)> {
        let mut lines = vec![];
        let t = match body {
            Expr::Block(_) | Expr::If(_) | Expr::Match(_) => {
                self.flow_with(body, dest, &mut lines, todos)?
            }
            _ => self.effect(body, dest, true, &mut lines, todos)?,
        };
        Ok((lines, t))
    }

    fn match_expr(
        &mut self,
        m: &syn::ExprMatch,
        dest: &Dest,
        out: &mut Vec<String>,
        todos: &mut Vec<String>,
    ) -> R<T> {
        let (v, vt) = self.expr(&m.expr)?;
        out.append(&mut self.pre);
        let mut result = T::Unknown;
        if let T::Res(ok, bad) = &vt {
            // Ok / Err の 2 本だけ → try / except
            let mut ok_arm = None;
            let mut err_arm = None;
            for a in &m.arms {
                let Pat::TupleStruct(ts) = &a.pat else {
                    return no("Result の match は Ok(..) と Err(..) だけ対応");
                };
                if a.guard.is_some() || ts.elems.len() != 1 {
                    return no("Result の match のガードは未対応");
                }
                match path_str(&ts.path).as_str() {
                    "Ok" => ok_arm = Some((&ts.elems[0], &a.body)),
                    "Err" => err_arm = Some((&ts.elems[0], &a.body)),
                    _ => return no("Result の match のパターン"),
                }
            }
            let (Some((op, ob)), Some((ep, eb))) = (ok_arm, err_arm) else {
                return no("Result の match は Ok と Err の両方が要る");
            };
            if !matches!(*m.expr, Expr::Call(_) | Expr::MethodCall(_) | Expr::Await(_)) {
                return no("Result を変数に入れてからの match は未対応");
            }
            let err = self.help("RsError");
            let tmp = self.temp("r");
            let caught = self.temp("e");
            self.scopes.push(HashMap::new());
            let r = self.pattern_names(op, ok).and_then(|on| {
                let (mut l, t) = self.arm_body(ob, dest, todos)?;
                if on != "_" {
                    l.insert(0, format!("{on} = {tmp}"));
                }
                Ok((l, t))
            });
            self.scopes.pop();
            let (ok_lines, t) = r?;
            self.scopes.push(HashMap::new());
            let r = self.pattern_names(ep, bad).and_then(|en| {
                let (mut l, _) = self.arm_body(eb, dest, todos)?;
                if en != "_" {
                    l.insert(0, format!("{en} = {caught}.value"));
                }
                Ok(l)
            });
            self.scopes.pop();
            let err_lines = r?;
            out.push("try:".into());
            out.push(format!("    {tmp} = {v}"));
            out.push(format!("except {err} as {caught}:"));
            indent(out, err_lines);
            out.push("else:".into());
            indent(out, ok_lines);
            return Ok(t);
        }
        let tmp = if matches!(*m.expr, Expr::Path(_)) {
            v
        } else {
            let tmp = self.temp("m");
            out.push(format!("{tmp} = {v}"));
            tmp
        };
        // ガードがあると elif の連鎖にできないので、番兵で抜ける
        let guarded = m.arms.iter().any(|a| a.guard.is_some());
        let done = if guarded {
            let d = self.temp("done");
            out.push(format!("{d} = False"));
            Some(d)
        } else {
            None
        };
        let mut exhaustive = false;
        for (i, arm) in m.arms.iter().enumerate() {
            self.scopes.push(HashMap::new());
            let r = (|fx: &mut Self| -> R<()> {
                let (cond, binds) = fx.pattern(&arm.pat, &tmp, &vt)?;
                let mut body = vec![];
                for (n, v, t) in binds {
                    let n = fx.bind(&n, t);
                    body.push(format!("{n} = {v}"));
                }
                let guard = match &arm.guard {
                    Some((_, g)) => {
                        let g = fx.expr(g)?.0;
                        if !fx.pre.is_empty() {
                            return no("ガードに文が必要な式がある");
                        }
                        Some(g)
                    }
                    None => None,
                };
                let (lines, t) = fx.arm_body(&arm.body, dest, todos)?;
                if result == T::Unknown {
                    result = t;
                }
                let c = cond.join(" and ");
                if let Some(d) = &done {
                    let c = if c.is_empty() {
                        format!("not {d}")
                    } else {
                        format!("not {d} and {c}")
                    };
                    out.push(format!("if {c}:"));
                    indent(out, std::mem::take(&mut body));
                    if let Some(g) = guard {
                        out.push(format!("    if {g}:"));
                        let mut inner = vec![format!("{d} = True")];
                        inner.extend(lines);
                        let mut one = vec![];
                        indent(&mut one, inner);
                        indent(out, one);
                    } else {
                        let mut inner = vec![format!("{d} = True")];
                        inner.extend(lines);
                        indent(out, inner);
                    }
                    return Ok(());
                }
                body.extend(lines);
                // 最後の枝は網羅性(Rust が保証)により else
                let last = i + 1 == m.arms.len();
                if c.is_empty() || (last && i > 0) {
                    exhaustive = true;
                    if i == 0 {
                        out.append(&mut body);
                    } else {
                        out.push("else:".into());
                        indent(out, body);
                    }
                } else {
                    let kw = if i == 0 { "if" } else { "elif" };
                    out.push(format!("{kw} {c}:"));
                    indent(out, body);
                }
                Ok(())
            })(self);
            self.scopes.pop();
            r?;
            if exhaustive {
                break;
            }
        }
        Ok(result)
    }

    /// 代入の左辺。
    fn place(&mut self, e: &Expr) -> R<String> {
        Ok(match e {
            Expr::Path(_) => self.expr(e)?.0,
            Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => {
                if let Expr::MethodCall(m) = &*u.expr {
                    if let Some((d, k, v, _)) = self.entry(m)? {
                        let tmp = self.temp("k");
                        self.pre.push(format!("{tmp} = {k}"));
                        self.pre.push(format!("{d}.setdefault({tmp}, {v})"));
                        return Ok(format!("{d}[{tmp}]"));
                    }
                }
                let (s, t) = self.expr(&u.expr)?;
                if matches!(t, T::Int | T::Float | T::Bool | T::Str | T::Unknown) {
                    return no("参照先の単純な値の書き換えは Python で表せない");
                }
                s
            }
            Expr::Field(f) => {
                let (s, _) = self.expr(&f.base)?;
                match &f.member {
                    syn::Member::Named(n) => format!("{s}.{}", py(&n.to_string())),
                    syn::Member::Unnamed(_) => return no("タプルの要素への代入"),
                }
            }
            Expr::Index(i) => {
                let (s, t) = self.expr(&i.expr)?;
                if !matches!(t, T::List(_) | T::Dict(..)) {
                    return no("添字代入の対象の型が分からない");
                }
                let k = self.expr(&i.index)?.0;
                format!("{s}[{k}]")
            }
            _ => return no("この代入先は未対応"),
        })
    }
}

fn compound(op: &BinOp) -> Option<&'static str> {
    Some(match op {
        BinOp::AddAssign(_) => "+",
        BinOp::SubAssign(_) => "-",
        BinOp::MulAssign(_) => "*",
        BinOp::DivAssign(_) => "/",
        BinOp::RemAssign(_) => "%",
        BinOp::BitAndAssign(_) => "&",
        BinOp::BitOrAssign(_) => "|",
        BinOp::BitXorAssign(_) => "^",
        BinOp::ShrAssign(_) => ">>",
        _ => return None,
    })
}

fn indent(out: &mut Vec<String>, lines: Vec<String>) {
    if lines.is_empty() {
        out.push("    pass".into());
    }
    out.extend(lines.into_iter().map(|l| format!("    {l}")));
}

struct Gen {
    m: Module,
    helpers: BTreeSet<&'static str>,
    out: Out,
}

impl Gen {
    fn function(
        &mut self,
        s: &syn::Signature,
        body: &syn::Block,
        me: Option<&str>,
    ) -> Vec<String> {
        let info = sig(s, me);
        let name = s.ident.to_string();
        let mut fx = Fx {
            m: &self.m,
            me: me.map(String::from),
            ret: info.ret.clone(),
            scopes: vec![HashMap::new()],
            used: HashSet::new(),
            helpers: &mut self.helpers,
            pre: vec![],
                    want: None,
            loops: vec![],
        };
        let mut params = vec![];
        let mut copies: Vec<String> = vec![];
        let mut bad: Vec<String> = vec![];
        for a in &s.inputs {
            match a {
                syn::FnArg::Receiver(_) => params.push("self".to_string()),
                syn::FnArg::Typed(p) => {
                    let t = ty(&p.ty, me);
                    if let syn::Type::Reference(r) = &*p.ty {
                        if r.mutability.is_some()
                            && matches!(t, T::Int | T::Float | T::Bool | T::Str)
                        {
                            bad.push("&mut の単純な値の引数は Python で表せない".into());
                        }
                    }
                    // `mut p: 値型` を書き換えても呼び出し元は変わらない
                    let own_copy = matches!(&*p.pat, Pat::Ident(i) if i.mutability.is_some())
                        && (matches!(&t, T::Named(n) if self.m.copy.contains(n))
                            || matches!(&*p.ty, syn::Type::Array(_)));
                    match fx.pattern_names(&p.pat, &t) {
                        Ok(n) => {
                            if own_copy {
                                fx.helpers.insert("copy");
                                copies.push(format!("{n} = copy.deepcopy({n})"));
                            }
                            params.push(n)
                        }
                        Err(e) => bad.push(e),
                    }
                }
            }
        }
        let dest = if info.ret == T::Unit {
            Dest::Drop
        } else {
            Dest::Return
        };
        let mut todos = bad.clone();
        let lines = if bad.is_empty() {
            fx.block(body, &dest, &mut todos).0
        } else {
            vec![format!(
                "raise NotImplementedError({})",
                quote(&format!("TODO(rust2py): {}", bad[0]))
            )]
        };
        self.out.functions += 1;
        if todos.is_empty() {
            self.out.complete += 1;
        }
        self.out.todos.extend(todos);
        let kw = if info.asynch { "async def" } else { "def" };
        let mut v = vec![format!("{kw} {}({}):", py(&name), params.join(", "))];
        indent(&mut v, copies);
        indent(&mut v, lines);
        v
    }
}

/// 1 ファイルを変換する。構文解析できなければ None。
const INT_TYPES: &[&str] = &["i8", "i16", "i32", "i64", "isize", "u8", "u16", "u32", "u64", "usize"];

/// `name: u32` の宣言と `let name = ….len();` から、名前ごとの整数型を集める(T は幅を持たないため)。
fn int_widths(src: &str) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut add = |name: &str, ty: &str| {
        let old = out.entry(name.to_string()).or_insert_with(|| ty.to_string());
        if old != ty {
            old.clear();
        }
    };
    for line in src.lines() {
        let line = line.split("//").next().unwrap_or("");
        for (i, _) in line.match_indices(':') {
            let name = line[..i].trim_end().rsplit(|c| !word(c)).next().unwrap_or("");
            let rest = line[i + 1..].trim_start().trim_start_matches('&').trim_start_matches("mut ");
            let ty = rest.split(|c| !word(c)).next().unwrap_or("");
            if !name.is_empty() && INT_TYPES.contains(&ty) {
                add(name, ty);
            }
        }
        if let Some(rest) = line.trim().strip_prefix("let ") {
            let rest = rest.trim_start_matches("mut ");
            if let Some((name, value)) = rest.split_once('=') {
                if value.trim().ends_with(".len();") {
                    add(name.trim(), "usize");
                }
            }
        }
    }
    out
}

pub fn convert(src: &str) -> Option<Out> {
    let file = syn::parse_file(src).ok()?;
    let mut m = Module::default();
    collect(&file.items, &mut m);
    m.widths = int_widths(src);
    let mut g = Gen {
        m,
        helpers: BTreeSet::new(),
        out: Out {
            code: String::new(),
            todos: vec![],
            functions: 0,
            complete: 0,
        },
    };
    let mut types: Vec<Vec<String>> = vec![];
    let mut consts: Vec<String> = vec![];
    let mut funcs: Vec<Vec<String>> = vec![];
    let mut methods: HashMap<String, Vec<String>> = HashMap::new();
    let mut main = None;
    for it in &file.items {
        match it {
            syn::Item::Impl(i) => {
                let T::Named(me) = ty(&i.self_ty, None) else {
                    continue;
                };
                if i.trait_.is_some() {
                    g.out.todos.push(format!("impl トレイト for {me} は未対応"));
                    continue;
                }
                for x in &i.items {
                    if let syn::ImplItem::Fn(f) = x {
                        let mut v = g.function(&f.sig, &f.block, Some(&me));
                        if f.sig.receiver().is_none() {
                            v.insert(0, "@staticmethod".into());
                        }
                        let slot = methods.entry(me.clone()).or_default();
                        slot.push(String::new());
                        slot.extend(v);
                    }
                }
            }
            syn::Item::Fn(f) if !is_test(&f.attrs) => {
                if f.sig.ident == "main" {
                    main = Some(f.sig.asyncness.is_some());
                }
                funcs.push(g.function(&f.sig, &f.block, None));
            }
            syn::Item::Const(c) => {
                let mut fx = Fx {
                    m: &g.m,
                    me: None,
                    ret: T::Unit,
                    scopes: vec![HashMap::new()],
                    used: HashSet::new(),
                    helpers: &mut g.helpers,
                    pre: vec![],
                    want: None,
                    loops: vec![],
                };
                let name = py(&c.ident.to_string());
                match fx.expr(&c.expr) {
                    Ok((v, _)) if fx.pre.is_empty() => consts.push(format!("{name} = {v}")),
                    _ => {
                        consts.push(format!("{name} = None  # TODO(rust2py): 定数の式"));
                        g.out.todos.push("定数の式".into());
                    }
                }
            }
            _ => {}
        }
    }
    for it in &file.items {
        match it {
            syn::Item::Struct(s) => {
                let name = s.ident.to_string();
                g.helpers.insert("dataclass");
                let mut v = vec!["@dataclass".to_string(), format!("class {name}:")];
                let mut body: Vec<String> = g.m.structs[&name]
                    .iter()
                    .map(|(n, _)| format!("{n}: object"))
                    .collect();
                if let Some(m) = methods.remove(&name) {
                    body.extend(m);
                }
                indent(&mut v, body);
                types.push(v);
            }
            syn::Item::Enum(e) => {
                let name = e.ident.to_string();
                g.helpers.insert("dataclass");
                let mut v = vec![format!("class {name}:")];
                indent(&mut v, methods.remove(&name).unwrap_or_default());
                types.push(v);
                for var in &e.variants {
                    let vn = var.ident.to_string();
                    let fields: Vec<String> = var
                        .fields
                        .iter()
                        .enumerate()
                        .map(|(i, f)| {
                            f.ident
                                .as_ref()
                                .map_or(format!("_{i}"), |n| py(&n.to_string()))
                        })
                        .collect();
                    let mut v = vec![
                        "@dataclass".to_string(),
                        format!("class {name}_{vn}({name}):"),
                    ];
                    indent(&mut v, fields.iter().map(|f| format!("{f}: object")).collect());
                    v.push(format!("{name}._{vn} = {name}_{vn}"));
                    if fields.is_empty() {
                        v.push(format!("{name}.{vn} = {name}_{vn}()"));
                    } else {
                        v.push(format!("{name}.{vn} = {name}_{vn}"));
                    }
                    types.push(v);
                }
            }
            _ => {}
        }
    }
    // このファイルに型の定義が無い impl
    for (name, lines) in methods {
        let mut v = vec![format!("class {name}:")];
        indent(&mut v, lines);
        types.push(v);
    }
    let mut head = vec!["\"\"\"pl2pl rust2py が生成した Python。\"\"\"".to_string()];
    for (h, line) in [
        ("functools", "import functools"),
        ("itertools", "import itertools"),
        ("logging", "import logging"),
        ("os", "import os"),
        ("pathlib", "import pathlib"),
        ("tempfile", "import tempfile"),
        ("time", "import time"),
        ("sys", "import sys"),
        ("math", "import math"),
        ("copy", "import copy"),
        ("dataclass", "from dataclasses import dataclass"),
    ] {
        if g.helpers.contains(h) {
            head.push(line.into());
        }
    }
    if main == Some(true) {
        head.push("import asyncio".into());
    }
    let mut blocks = vec![head.join("\n")];
    for (n, code) in HELPERS {
        if g.helpers.contains(n) {
            blocks.push(code.trim_end().to_string());
        }
    }
    blocks.extend(types.into_iter().map(|v| v.join("\n")));
    if !consts.is_empty() {
        blocks.push(consts.join("\n"));
    }
    blocks.extend(funcs.into_iter().map(|v| v.join("\n")));
    match main {
        Some(true) => blocks.push("if __name__ == \"__main__\":\n    asyncio.run(main())".into()),
        Some(false) => blocks.push("if __name__ == \"__main__\":\n    main()".into()),
        None => {}
    }
    g.out.code = blocks.join("\n\n\n") + "\n";
    Some(g.out)
}

fn kind(e: &Expr) -> &'static str {
    match e {
        Expr::Closure(_) => "closure",
        Expr::Range(_) => "range",
        Expr::Let(_) => "let",
        Expr::Async(_) => "async",
        Expr::Unsafe(_) => "unsafe",
        Expr::Return(_) => "return",
        Expr::Continue(_) => "continue",
        Expr::Break(_) => "break",
        Expr::Assign(_) => "assign",
        Expr::While(_) => "while",
        Expr::ForLoop(_) => "for",
        Expr::Loop(_) => "loop",
        Expr::Yield(_) => "yield",
        _ => "other",
    }
}

/// `if c { a } else { b }`(枝が式 1 つ)なら Python の条件式にできる。
fn ternary(i: &syn::ExprIf) -> Option<(&Expr, &Expr)> {
    if matches!(*i.cond, Expr::Let(_)) {
        return None;
    }
    let one = |b: &[Stmt]| -> bool { matches!(b, [Stmt::Expr(e, None)] if !matches!(e, Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) | Expr::Assign(_))) };
    let Some((_, other)) = &i.else_branch else {
        return None;
    };
    let Expr::Block(other) = &**other else {
        return None;
    };
    if !one(&i.then_branch.stmts) || !one(&other.block.stmts) {
        return None;
    }
    match (&i.then_branch.stmts[0], &other.block.stmts[0]) {
        (Stmt::Expr(a, _), Stmt::Expr(b, _)) => Some((a, b)),
        _ => None,
    }
}
