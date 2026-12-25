//! `pl2pl c2go` / `rust2go`: `mini` の中間表現 `St` を Go へ書き出す。
//! 型の混在(int と float64 など)は C と同じ昇格で型変換を入れる(`gotype`)。型が分からない式は
//! そのまま出し、Go のビルドエラーになる(黙って違う結果にはしない)。
//! 読めない行はコメントの TODO とレポートに残す。
use crate::gotype::Types;
use crate::mini::{self, Part, St, Ty};
use regex::Regex;

pub(crate) fn go_ty(t: Ty) -> &'static str {
    match t {
        Ty::Int => "int32",
        Ty::Long => "int64",
        Ty::Double => "float64",
        Ty::Bool => "bool",
        Ty::Str => "string",
    }
}

/// C の書き方の式の型変換を Go の形へ。
pub(crate) fn go_expr(e: &str) -> String {
    // C の整数の接尾辞(`9000000000LL` など)は Go に無い。文字列の中は変えない
    let suffix = Regex::new(r#""(?:[^"\\]|\\.)*"|\b(\d+)(?:[lL]{1,2})\b"#).unwrap();
    let e = &suffix.replace_all(e, |c: &regex::Captures| {
        c.get(1).map_or(&c[0], |n| n.as_str()).to_string()
    });
    // 文字列定数の中の `(int)x` は型変換ではないので、そのまま残す
    let cast = Regex::new(r#""(?:[^"\\]|\\.)*"|\(\s*(double|long long|long|int)\s*\)\s*(\([^()]*\)|\w+(?:\([^()]*\))?)"#).unwrap();
    let e = cast.replace_all(e, |c: &regex::Captures| {
        let Some(ty) = c.get(1) else {
            return c[0].to_string();
        };
        let t = match ty.as_str() {
            "double" => "float64",
            "int" => "int32",
            _ => "int64",
        };
        let x = c[2]
            .strip_prefix('(')
            .and_then(|x| x.strip_suffix(')'))
            .unwrap_or(&c[2]);
        format!("{t}({x})")
    });
    // Go は定数どうしの計算を任意精度で行う(0.1 + 0.2 が 0.3 になる)ので、
    // 小数の定数が 2 つ以上ある式は float64 に固定して C / Rust と同じ丸めにする
    let lit = Regex::new(r"\d+\.\d*(?:[eE][-+]?\d+)?").unwrap();
    if lit.find_iter(&e).count() >= 2 && !e.contains('"') {
        lit.replace_all(&e, "float64($0)").to_string()
    } else {
        e.to_string()
    }
}

#[derive(Default)]
struct Uses {
    fmt: bool,
    strconv: bool,
    os: bool,
}

/// `fmt.Scan` の引数。単語は C と同じく ASCII の空白だけで区切る型を通す。
fn scan_arg(v: &(String, Ty)) -> String {
    if v.1 == Ty::Str {
        format!("(*pl_word)(&{})", v.0)
    } else {
        format!("&{}", v.0)
    }
}

fn print_stmt(parts: &[Part], nl: bool, types: &Types, u: &mut Uses) -> Result<String, ()> {
    let (mut f, mut a) = (String::new(), vec![]);
    for p in parts {
        match p {
            Part::Lit(t) => f.push_str(&t.replace('%', "%%")),
            Part::Val {
                expr,
                ty,
                width,
                prec,
                g,
            } => {
                let w = width.map(|x| x.to_string()).unwrap_or_default();
                let e = types.value(expr, *ty);
                match ty {
                    Ty::Int | Ty::Long => f.push_str(&format!("%{w}d")),
                    Ty::Bool => f.push_str(&format!("%{w}t")),
                    Ty::Str => f.push_str(&format!("%{w}s")),
                    Ty::Double if *g => f.push_str(&format!("%{w}.6g")),
                    Ty::Double if prec.is_none() => {
                        // Rust の `{}` と同じ最短表記
                        u.strconv = true;
                        f.push_str(&format!("%{w}s"));
                        a.push(format!("strconv.FormatFloat({e}, 'f', -1, 64)"));
                        continue;
                    }
                    Ty::Double => f.push_str(&format!("%{w}.{}f", prec.unwrap_or(6))),
                }
                a.push(e);
            }
        }
    }
    if nl {
        f.push('\n');
    }
    u.fmt = true;
    let q = f
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t");
    Ok(if a.is_empty() {
        format!("fmt.Print(\"{}\")", q.replace("%%", "%"))
    } else {
        format!("fmt.Printf(\"{q}\", {})", a.join(", "))
    })
}

fn body(
    sts: &[St],
    name: &str,
    tag: &str,
    in_main: bool,
    ty_of: &Types,
    u: &mut Uses,
    rep: &mut Vec<String>,
) -> String {
    let sts: &[St] = &mini::guard_bounds(sts, tag, rep);
    let mut o = String::new();
    let mut d = 1usize;
    for (i, s) in sts.iter().enumerate() {
        let ind = "\t".repeat(d);
        match s {
            St::Decl { name, ty, init } => {
                let v = init.as_deref().map(|x| ty_of.expr(x, Some(*ty)));
                let t = go_ty(*ty);
                match v {
                    Some(v) => o.push_str(&format!("{ind}var {name} {t} = {v}\n")),
                    None => o.push_str(&format!("{ind}var {name} {t}\n")),
                }
                o.push_str(&format!("{ind}_ = {name}\n"));
            }
            St::Array {
                name,
                ty,
                len,
                init,
            } => {
                // スライスにすると、関数に渡しても C と同じく呼び出し先の変更が見える
                let t = go_ty(*ty);
                o.push_str(&format!(
                    "{ind}var {name} []{t} = make([]{t}, {len})
{ind}_ = {name}
"
                ));
                if !init.is_empty() {
                    let v = init
                        .iter()
                        .map(|x| ty_of.expr(x, Some(*ty)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    o.push_str(&format!(
                        "{ind}copy({name}, []{t}{{{v}}})
"
                    ));
                }
            }
            St::Grid {
                name,
                ty,
                dims,
                rows,
            } => {
                let want = Some(*ty);
                let t = go_ty(*ty);
                o.push_str(&format!(
                    "{ind}var {name} [][]{t} = make([][]{t}, {})\n",
                    dims.0
                ));
                o.push_str(&format!(
                    "{ind}for r := range {name} {{\n{ind}{name}[r] = make([]{t}, {})\n{ind}}}\n",
                    dims.1
                ));
                for (r, row) in rows.iter().enumerate() {
                    let v = row
                        .iter()
                        .map(|x| ty_of.expr(x, want))
                        .collect::<Vec<_>>()
                        .join(", ");
                    o.push_str(&format!("{ind}copy({name}[{r}], []{t}{{{v}}})\n"));
                }
            }
            St::Assign { lhs, op, rhs } => {
                o.push_str(&format!("{ind}{}\n", ty_of.assign(lhs, op, rhs)))
            }
            St::For {
                var,
                from,
                to,
                incl,
                down,
                step,
                outer,
            } => {
                let counter = if *outer { ty_of.counter(var) } else { Ty::Int };
                let cmp = match (down, incl) {
                    (false, false) => "<",
                    (false, true) => "<=",
                    (true, false) => ">",
                    (true, true) => ">=",
                };
                let inc = match (down, step.as_str()) {
                    (false, "1") => format!("{var}++"),
                    (true, "1") => format!("{var}--"),
                    (false, s) => format!("{var} += {}", ty_of.expr(s, Some(counter))),
                    (true, s) => format!("{var} -= {}", ty_of.expr(s, Some(counter))),
                };
                // 外で宣言した変数はそのまま使う(`:=` だと別の変数になり、終了後の値が残らない)
                let start = if *outer {
                    format!("{var} = {}", ty_of.expr(from, Some(counter)))
                } else {
                    format!("{var} := int32({})", go_expr(from))
                };
                o.push_str(&format!(
                    "{ind}for {start}; {var} {cmp} {}; {inc} {{\n",
                    ty_of.expr(to, Some(counter))
                ));
                d += 1;
            }
            St::While(c) => {
                o.push_str(&format!("{ind}for {} {{\n", ty_of.expr(c, Some(Ty::Bool))));
                d += 1;
            }
            St::WhileRead { vars } => {
                u.fmt = true;
                let v: Vec<String> = vars.iter().map(scan_arg).collect();
                let n = vars.len();
                o.push_str(&format!("{ind}for {{\n{ind}\tif n, _ := fmt.Scan({}); n != {n} {{\n{ind}\t\tbreak\n{ind}\t}}\n", v.join(", ")));
                d += 1;
            }
            St::If(c) => {
                o.push_str(&format!("{ind}if {} {{\n", ty_of.expr(c, Some(Ty::Bool))));
                d += 1;
            }
            St::ElseIf(c) => o.push_str(&format!(
                "{}}} else if {} {{\n",
                "\t".repeat(d - 1),
                ty_of.expr(c, Some(Ty::Bool))
            )),
            St::Else => o.push_str(&format!("{}}} else {{\n", "\t".repeat(d - 1))),
            St::End => {
                d = d.saturating_sub(1).max(1);
                o.push_str(&format!("{}}}\n", "\t".repeat(d)));
            }
            St::Print { parts, nl } => match print_stmt(parts, *nl, ty_of, u) {
                Ok(l) => o.push_str(&format!("{ind}{l}\n")),
                Err(()) => {
                    rep.push(format!(
                        "{name}: 比較式を整数として表示する printf は未対応({tag})"
                    ));
                    o.push_str(&format!("{ind}// TODO({tag}): printf of a comparison\n"));
                }
            },
            St::Return(e) if !in_main => {
                o.push_str(&format!("{ind}return {}\n", ty_of.expr(e, ty_of.ret)))
            }
            St::Return(e) => {
                let e = e.trim();
                if !(e.is_empty() || e == "0") {
                    u.os = true;
                    o.push_str(&format!("{ind}os.Exit(int({}))\n", go_expr(e)));
                } else if i + 1 != sts.len() {
                    o.push_str(&format!("{ind}return\n"));
                }
            }
            St::Read { vars } => {
                u.fmt = true;
                let v: Vec<String> = vars.iter().map(scan_arg).collect();
                o.push_str(&format!(
                    "{ind}fmt.Scan({})
",
                    v.join(", ")
                ));
            }
            St::Call(c) => o.push_str(&format!("{ind}{}\n", ty_of.expr(c, None))),
            St::Break => o.push_str(&format!("{ind}break\n")),
            St::Continue => o.push_str(&format!("{ind}continue\n")),
            St::Todo(l) => o.push_str(&format!("{ind}// TODO({tag}): {l}\n")),
        }
    }
    o
}

/// `gofmt` があれば整える(無ければ、または構文エラーならそのまま)。
fn gofmt(src: &str) -> Option<String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut c = Command::new("gofmt")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    c.stdin.take()?.write_all(src.as_bytes()).ok()?;
    let o = c.wait_with_output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8(o.stdout).ok())
        .flatten()
}

const PL_ARGC: &str = "\nfunc pl_argc() int32 {\n\treturn int32(len(os.Args))\n}\n";
const PL_ARG: &str = "\nfunc pl_arg(i int32) string {\n\treturn os.Args[i]\n}\n";
const PL_ATOI: &str = "\n// C の atoi と同じく、先頭の数字だけを読む(読めなければ 0)\nfunc pl_atoi(i int32) int32 {\n\ts := strings.TrimLeft(os.Args[i], \" \\t\\n\")\n\tn := 0\n\tfor n < len(s) && (s[n] >= '0' && s[n] <= '9' || n == 0 && (s[n] == '+' || s[n] == '-')) {\n\t\tn++\n\t}\n\tv, _ := strconv.ParseInt(s[:n], 10, 32)\n\treturn int32(v)\n}\n";
const PL_ATOF: &str = "\n// C の atof と同じく、数として読める先頭部分を使う(読めなければ 0)\nfunc pl_atof(i int32) float64 {\n\ts := strings.TrimLeft(os.Args[i], \" \\t\\n\")\n\tfor n := len(s); n > 0; n-- {\n\t\tif v, err := strconv.ParseFloat(s[:n], 64); err == nil {\n\t\t\treturn v\n\t\t}\n\t}\n\treturn 0\n}\n";

fn emit(
    units: Vec<mini::Unit>,
    consts: &[(String, i64)],
    name: &str,
    tag: &str,
    rep: &mut Vec<String>,
) -> Vec<(String, String)> {
    let mut u = Uses::default();
    let mut funcs = String::new();
    let sigs = Types::signatures(&units);
    for (n, params, ret, sts) in units {
        mini::summary(rep, name, &sts, tag);
        let ps = params
            .iter()
            .map(|(p, t)| match p.strip_suffix("[]") {
                Some(base) => format!("{base} []{}", go_ty(*t)),
                None => format!("{p} {}", go_ty(*t)),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let main = n == "main";
        let r = match ret {
            Some(t) if !main => format!(" {}", go_ty(t)),
            _ => String::new(),
        };
        let mut ty_of = Types::new(&sigs, &params, if main { None } else { ret }, &sts);
        ty_of.constants(consts);
        let b = body(&sts, name, tag, main, &ty_of, &mut u, rep);
        funcs.push_str(&format!("\nfunc {n}({ps}){r} {{\n{b}}}\n"));
    }
    let mut o = format!(
        "// {}\npackage main\n",
        crate::i18n::cm("hdr", &[("tool", tag)])
    );
    let helpers: Vec<&str> = [
        ("pl_argc(", PL_ARGC),
        ("pl_atoi(", PL_ATOI),
        ("pl_atof(", PL_ATOF),
        ("pl_arg(", PL_ARG),
    ]
    .iter()
    .filter(|h| funcs.contains(h.0))
    .map(|h| h.1)
    .collect();
    u.fmt |= [
        "pl_itoa(",
        "pl_fmtd(",
        "pl_fmtl(",
        "pl_fmtf(",
        "pl_fmtx(",
        "pl_fmtlx(",
    ]
    .iter()
    .any(|h| funcs.contains(h));
    let pads = funcs.contains("pl_pad(");
    let reads = [
        "pl_getchar(",
        "pl_fgets(",
        "pl_more(",
        "pl_skip(",
        "pl_word(",
    ]
    .iter()
    .any(|h| funcs.contains(h));
    u.os |= reads;
    let chomps = funcs.contains("pl_chomp(");
    let stoi = funcs.contains("pl_stoi(");
    let words = funcs.contains("(*pl_word)(");
    u.strconv |= stoi;
    let num = funcs.contains("pl_atoi(") || funcs.contains("pl_atof(");
    u.os |= !helpers.is_empty();
    u.strconv |= num;
    let imports: Vec<&str> = [
        (reads, "bufio"),
        (u.fmt, "fmt"),
        (u.os, "os"),
        (u.strconv, "strconv"),
        (num || pads || chomps || stoi || words, "strings"),
    ]
    .iter()
    .filter(|x| x.0)
    .map(|x| x.1)
    .collect();
    if !imports.is_empty() {
        o.push_str("\nimport (\n");
        for i in imports {
            o.push_str(&format!("\t\"{i}\"\n"));
        }
        o.push_str(")\n");
    }
    if !consts.is_empty() {
        o.push_str("\n// enum\nconst (\n");
        for (n, v) in consts {
            o.push_str(&format!("\t{n} = {v}\n"));
        }
        o.push_str(")\n");
    }
    o.push_str(&funcs);
    helpers.iter().for_each(|h| o.push_str(h));
    if funcs.contains("pl_same(") {
        o.push_str("\n// strcmp で比べる文字列の印(そのまま返す)\nfunc pl_same(s string) string {\n\treturn s\n}\n");
    }
    if funcs.contains("pl_len(") {
        o.push_str("\n// C の strlen と同じくバイト数を返す\nfunc pl_len(s string) int32 {\n\treturn int32(len(s))\n}\n");
    }
    if funcs.contains("pl_cat(") {
        o.push_str(
            "\n// C の strcat と同じ連結\nfunc pl_cat(a, b string) string {\n\treturn a + b\n}\n",
        );
    }
    if funcs.contains("pl_itoa(") {
        o.push_str(
            "\n// C の %d と同じ表記\nfunc pl_itoa(n int32) string {\n\treturn fmt.Sprint(n)\n}\n",
        );
    }
    for (name, ty) in [
        ("pl_fmtd", "int32"),
        ("pl_fmtl", "int64"),
        ("pl_fmtf", "float64"),
    ] {
        if funcs.contains(&format!("{name}(")) {
            o.push_str(&format!("\n// C の sprintf と同じ書式\nfunc {name}(f string, v {ty}) string {{\n\treturn fmt.Sprintf(f, v)\n}}\n"));
        }
    }
    for (name, ty, to) in [
        ("pl_fmtx", "int32", "uint32"),
        ("pl_fmtlx", "int64", "uint64"),
    ] {
        if funcs.contains(&format!("{name}(")) {
            o.push_str(&format!("\n// C の %x と同じく、負の値は 2 の補数で表す\nfunc {name}(f string, v {ty}) string {{\n\treturn fmt.Sprintf(f, {to}(v))\n}}\n"));
        }
    }
    if funcs.contains("pl_char(") {
        o.push_str("\n// C の符号つき char への代入と同じ回り込み\nfunc pl_char(n int32) int32 {\n\treturn int32(int8(n))\n}\n");
    }
    if reads {
        o.push_str("\nvar pl_stdin = bufio.NewReader(os.Stdin)\n");
    }
    if funcs.contains("pl_getchar(") {
        o.push_str("\n// C の getchar と同じく 1 バイト読む。入力の終わりは -1\nfunc pl_getchar() int32 {\n\tb, err := pl_stdin.ReadByte()\n\tif err != nil {\n\t\treturn -1\n\t}\n\treturn int32(b)\n}\n");
    }
    if funcs.contains("pl_more(") {
        o.push_str("\n// 入力が残っていれば 1\nfunc pl_more() int32 {\n\tif _, err := pl_stdin.Peek(1); err != nil {\n\t\treturn 0\n\t}\n\treturn 1\n}\n");
    }
    if funcs.contains("pl_skip(") {
        o.push_str("\n// ASCII の空白を読み飛ばす。入力が残っていれば 1\nfunc pl_skip() int32 {\n\tfor {\n\t\tb, err := pl_stdin.Peek(1)\n\t\tif err != nil {\n\t\t\treturn 0\n\t\t}\n\t\tif !pl_space(b[0]) {\n\t\t\treturn 1\n\t\t}\n\t\tpl_stdin.Discard(1)\n\t}\n}\n");
    }
    if funcs.contains("pl_word(") {
        o.push_str("\n// C の scanf の %Ns と同じく、次の語を最大 n バイト読む\nfunc pl_word(n int32) string {\n\tvar s []byte\n\tfor len(s) < int(n) {\n\t\tb, err := pl_stdin.Peek(1)\n\t\tif err != nil || pl_space(b[0]) {\n\t\t\tbreak\n\t\t}\n\t\ts = append(s, b[0])\n\t\tpl_stdin.Discard(1)\n\t}\n\treturn string(s)\n}\n");
    }
    if funcs.contains("pl_skip(") || funcs.contains("pl_word(") {
        o.push_str("\n// C の isspace と同じ ASCII の空白\nfunc pl_space(b byte) bool {\n\treturn b == ' ' || b >= '\\t' && b <= '\\r'\n}\n");
    }
    if funcs.contains("pl_fgets(") {
        o.push_str("\n// C の fgets と同じく、改行までか最大 n-1 バイトを読む\nfunc pl_fgets(n int32) string {\n\tvar s []byte\n\tfor len(s) < int(n)-1 {\n\t\tb, err := pl_stdin.ReadByte()\n\t\tif err != nil {\n\t\t\tbreak\n\t\t}\n\t\ts = append(s, b)\n\t\tif b == '\\n' {\n\t\t\tbreak\n\t\t}\n\t}\n\treturn string(s)\n}\n");
    }
    if words {
        o.push_str("\n// C の scanf の %s と同じく、ASCII の空白で区切った 1 語を読む\ntype pl_word string\n\nfunc (w *pl_word) Scan(s fmt.ScanState, _ rune) error {\n\tother := func(r rune) bool { return !strings.ContainsRune(\" \\t\\n\\r\\f\\v\", r) }\n\tfor {\n\t\tr, _, err := s.ReadRune()\n\t\tif err != nil {\n\t\t\treturn err\n\t\t}\n\t\tif other(r) {\n\t\t\ts.UnreadRune()\n\t\t\tbreak\n\t\t}\n\t}\n\tt, err := s.Token(false, other)\n\tif err == nil {\n\t\t*w = pl_word(t)\n\t}\n\treturn err\n}\n");
    }
    if chomps {
        o.push_str("\n// 最初の改行から後ろを切る\nfunc pl_chomp(s string) string {\n\ts, _, _ = strings.Cut(s, \"\\n\")\n\treturn s\n}\n");
    }
    if stoi {
        o.push_str("\n// C の atoi と同じく、先頭の数字だけを読む(読めなければ 0)\nfunc pl_stoi(s string) int32 {\n\ts = strings.TrimLeft(s, \" \\t\\n\\r\")\n\tn := 0\n\tfor n < len(s) && (s[n] >= '0' && s[n] <= '9' || n == 0 && (s[n] == '+' || s[n] == '-')) {\n\t\tn++\n\t}\n\tv, _ := strconv.ParseInt(s[:n], 10, 32)\n\treturn int32(v)\n}\n");
    }
    if funcs.contains("pl_chr(") {
        o.push_str("\n// C の %c と同じく 1 バイトの文字\nfunc pl_chr(n int32) string {\n\treturn string([]byte{byte(n)})\n}\n");
    }
    if pads {
        o.push_str("\n// C の %s の幅と同じくバイト数でそろえる(負の幅は右を空ける)\nfunc pl_pad(s string, w int32) string {\n\tn := int(w)\n\tif n < 0 {\n\t\tn = -n\n\t}\n\tfill := strings.Repeat(\" \", max(n-len(s), 0))\n\tif w < 0 {\n\t\treturn s + fill\n\t}\n\treturn fill + s\n}\n");
    }
    if funcs.contains("pl_trunc(") {
        o.push_str("\n// C の snprintf と同じく、最大 n-1 バイトに切り詰める\nfunc pl_trunc(s string, n int32) string {\n\tif int(n) <= len(s) {\n\t\treturn s[:n-1]\n\t}\n\treturn s\n}\n");
    }
    if funcs.contains("b2i(") {
        o.push_str("\n// C と同じく、真は 1、偽は 0\nfunc b2i(b bool) int32 {\n\tif b {\n\t\treturn 1\n\t}\n\treturn 0\n}\n");
    }
    let o = gofmt(&o).unwrap_or(o);
    vec![(format!("{}.go", mini::base(name)), o)]
}

pub fn c2go(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    emit(
        mini::c_program(&mini::lower_args(src), name, rep),
        &mini::enum_constants(src),
        name,
        "c2go",
        rep,
    )
}

pub fn rust2go(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    emit(
        mini::rust_program(src, name, rep),
        &[],
        name,
        "rust2go",
        rep,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn c2go_functions_and_casts() {
        let src = "#include <stdio.h>\ndouble half(int x) {\n    return (double)x / 2.0;\n}\nint main(void) {\n    double h = half(5);\n    printf(\"h=%.2f 100%%\\n\", h);\n    return 0;\n}\n";
        let mut r = vec![];
        let t = &c2go(src, "a.c", &mut r)[0].1;
        for w in [
            "func half(x int32) float64 {",
            "return float64(x) / 2.0",
            "var h float64 = half(5)",
            "fmt.Printf(\"h=%.2f 100%%\\n\", h)",
            "func main() {",
        ] {
            assert!(t.contains(w), "missing {w}\n{t}");
        }
        assert!(!t.contains("\treturn\n"), "{t}");
    }
    #[test]
    fn c2go_mixed_types_are_converted() {
        let src = "double scaled(double k, int n) {\n    return n * k;\n}\nint main(void) {\n    int x = 3;\n    double total = 0.0;\n    total += x * 1.5;\n    total += scaled(x, 2);\n    x += 0.9;\n    int y = total / 2;\n    return 0;\n}\n";
        let mut r = vec![];
        let t = &c2go(src, "a.c", &mut r)[0].1;
        for w in [
            "return float64(n) * k",
            "total += float64(x) * 1.5",
            "scaled(float64(x), 2)",
            "x = int32(float64(x) + 0.9)",
            "var y int32 = int32(total / 2)",
        ] {
            assert!(t.contains(w), "missing {w}\n{t}");
        }
    }
    #[test]
    fn c2go_comparison_print_and_exit_code() {
        let mut r = vec![];
        let src =
            "int main(void) {\n    int a = 1;\n    printf(\"%d\\n\", a == 1);\n    return 3;\n}\n";
        let t = &c2go(src, "a.c", &mut r)[0].1;
        assert!(
            t.contains("b2i(a == 1)") && t.contains("os.Exit(int(3))") && t.contains("func b2i("),
            "{t}\n{r:?}"
        );
    }
}
