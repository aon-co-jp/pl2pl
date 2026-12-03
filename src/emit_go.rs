//! `pl2pl c2go` / `rust2go`: `mini` の中間表現 `St` を Go へ書き出す。
//! 型の混在(int と float64 など)は Go のビルドエラーになる(黙って違う結果にはしない)。
//! 読めない行はコメントの TODO とレポートに残す。
use crate::mini::{self, Part, St, Ty};
use regex::Regex;
use std::collections::HashMap;

fn go_ty(t: Ty) -> &'static str {
    match t {
        Ty::Int => "int32",
        Ty::Long => "int64",
        Ty::Double => "float64",
        Ty::Bool => "bool",
        Ty::Str => "string",
    }
}

/// C の書き方の式の型変換を Go の形へ。
fn go_expr(e: &str) -> String {
    let cast = Regex::new(r"\(\s*(double|long long|long|int)\s*\)\s*(\([^()]*\)|\w+(?:\([^()]*\))?)").unwrap();
    let e = cast.replace_all(e, |c: &regex::Captures| {
        let t = match &c[1] {
            "double" => "float64",
            "int" => "int32",
            _ => "int64",
        };
        let x = c[2].strip_prefix('(').and_then(|x| x.strip_suffix(')')).unwrap_or(&c[2]);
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

fn print_stmt(parts: &[Part], nl: bool, u: &mut Uses) -> Result<String, ()> {
    let (mut f, mut a) = (String::new(), vec![]);
    for p in parts {
        match p {
            Part::Lit(t) => f.push_str(&t.replace('%', "%%")),
            Part::Val { expr, ty, width, prec, g } => {
                // C の %d に比較式を渡すと 0/1 だが、Go では bool になって表示が変わるので変換しない
                if matches!(ty, Ty::Int | Ty::Long) && Regex::new(r"==|!=|<=|>=|&&|\|\||[^-<>]>[^>]|[^<]<[^<]|^!").unwrap().is_match(expr) {
                    return Err(());
                }
                let w = width.map(|x| x.to_string()).unwrap_or_default();
                let e = go_expr(expr);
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
    let q = f.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t");
    Ok(if a.is_empty() {
        format!("fmt.Print(\"{}\")", q.replace("%%", "%"))
    } else {
        format!("fmt.Printf(\"{q}\", {})", a.join(", "))
    })
}

fn body(sts: &[St], name: &str, tag: &str, in_main: bool, u: &mut Uses, rep: &mut Vec<String>) -> String {
    let mut o = String::new();
    let mut d = 1usize;
    for (i, s) in sts.iter().enumerate() {
        let ind = "\t".repeat(d);
        match s {
            St::Decl { name, ty, init } => {
                let v = init.as_deref().map(go_expr);
                let t = go_ty(*ty);
                match v {
                    Some(v) => o.push_str(&format!("{ind}var {name} {t} = {v}\n")),
                    None => o.push_str(&format!("{ind}var {name} {t}\n")),
                }
                o.push_str(&format!("{ind}_ = {name}\n"));
            }
            St::Assign { lhs, op, rhs } => o.push_str(&format!("{ind}{lhs} {op}= {}\n", go_expr(rhs))),
            St::For { var, from, to, incl, down, step } => {
                let cmp = match (down, incl) {
                    (false, false) => "<",
                    (false, true) => "<=",
                    (true, false) => ">",
                    (true, true) => ">=",
                };
                let inc = match (down, step.as_str()) {
                    (false, "1") => format!("{var}++"),
                    (true, "1") => format!("{var}--"),
                    (false, s) => format!("{var} += {}", go_expr(s)),
                    (true, s) => format!("{var} -= {}", go_expr(s)),
                };
                o.push_str(&format!("{ind}for {var} := int32({}); {var} {cmp} {}; {inc} {{\n", go_expr(from), go_expr(to)));
                d += 1;
            }
            St::While(c) => {
                o.push_str(&format!("{ind}for {} {{\n", go_expr(c)));
                d += 1;
            }
            St::If(c) => {
                o.push_str(&format!("{ind}if {} {{\n", go_expr(c)));
                d += 1;
            }
            St::ElseIf(c) => o.push_str(&format!("{}}} else if {} {{\n", "\t".repeat(d - 1), go_expr(c))),
            St::Else => o.push_str(&format!("{}}} else {{\n", "\t".repeat(d - 1))),
            St::End => {
                d = d.saturating_sub(1).max(1);
                o.push_str(&format!("{}}}\n", "\t".repeat(d)));
            }
            St::Print { parts, nl } => match print_stmt(parts, *nl, u) {
                Ok(l) => o.push_str(&format!("{ind}{l}\n")),
                Err(()) => {
                    rep.push(format!("{name}: 比較式を整数として表示する printf は未対応({tag})"));
                    o.push_str(&format!("{ind}// TODO({tag}): printf of a comparison\n"));
                }
            },
            St::Return(e) if !in_main => o.push_str(&format!("{ind}return {}\n", go_expr(e))),
            St::Return(e) => {
                let e = e.trim();
                if !(e.is_empty() || e == "0") {
                    u.os = true;
                    o.push_str(&format!("{ind}os.Exit(int({}))\n", go_expr(e)));
                } else if i + 1 != sts.len() {
                    o.push_str(&format!("{ind}return\n"));
                }
            }
            St::Call(c) => o.push_str(&format!("{ind}{}\n", go_expr(c))),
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
    let mut c = Command::new("gofmt").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    c.stdin.take()?.write_all(src.as_bytes()).ok()?;
    let o = c.wait_with_output().ok()?;
    o.status.success().then(|| String::from_utf8(o.stdout).ok()).flatten()
}

type Unit = (String, Vec<(String, Ty)>, Option<Ty>, Vec<St>);

fn emit(units: Vec<Unit>, name: &str, tag: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let mut u = Uses::default();
    let mut funcs = String::new();
    for (n, params, ret, sts) in units {
        mini::summary(rep, name, &sts, tag);
        let ps = params.iter().map(|(p, t)| format!("{p} {}", go_ty(*t))).collect::<Vec<_>>().join(", ");
        let main = n == "main";
        let r = match ret {
            Some(t) if !main => format!(" {}", go_ty(t)),
            _ => String::new(),
        };
        let b = body(&sts, name, tag, main, &mut u, rep);
        funcs.push_str(&format!("\nfunc {n}({ps}){r} {{\n{b}}}\n"));
    }
    let mut o = format!("// {}\npackage main\n", crate::i18n::cm("hdr", &[("tool", tag)]));
    let imports: Vec<&str> = [(u.fmt, "fmt"), (u.os, "os"), (u.strconv, "strconv")].iter().filter(|x| x.0).map(|x| x.1).collect();
    if !imports.is_empty() {
        o.push_str("\nimport (\n");
        for i in imports {
            o.push_str(&format!("\t\"{i}\"\n"));
        }
        o.push_str(")\n");
    }
    o.push_str(&funcs);
    let o = gofmt(&o).unwrap_or(o);
    vec![(format!("{}.go", mini::base(name)), o)]
}

pub fn c2go(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let units = mini::c_units(src);
    let units = if units.len() < 2 {
        vec![("main".to_string(), vec![], None, mini::parse_c_with(src, name, rep, true))]
    } else {
        units
            .into_iter()
            .map(|(n, params, ret, lines)| {
                let text = format!("int main(void) {{\n{}\n}}\n", lines.join("\n"));
                let sts = mini::parse_c_with(&text, name, rep, true);
                (n, params, ret, sts)
            })
            .collect()
    };
    emit(units, name, "c2go", rep)
}

pub fn rust2go(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let units = mini::rust_units(src);
    if units.len() < 2 {
        let sts = mini::parse_rust(src, name, rep);
        return emit(vec![("main".to_string(), vec![], None, sts)], name, "rust2go", rep);
    }
    let preset: HashMap<String, Ty> = units.iter().filter_map(|(n, _, r, _)| r.map(|t| (n.clone(), t))).collect();
    let units = units
        .into_iter()
        .map(|(n, params, ret, mut lines)| {
            // 末尾の式は戻り値
            if let Some(last) = lines.iter().rposition(|x| !x.is_empty()) {
                let t = lines[last].clone();
                if ret.is_some() && !t.ends_with(';') && !t.ends_with('{') && !t.ends_with('}') {
                    lines[last] = format!("return {t};");
                }
            }
            let mut vars = preset.clone();
            vars.extend(params.iter().cloned());
            let text = format!("fn main() {{\n{}\n}}\n", lines.join("\n"));
            let sts = mini::parse_rust_with(&text, name, rep, vars);
            (n, params, ret, sts)
        })
        .collect();
    emit(units, name, "rust2go", rep)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn c2go_functions_and_casts() {
        let src = "#include <stdio.h>\ndouble half(int x) {\n    return (double)x / 2.0;\n}\nint main(void) {\n    double h = half(5);\n    printf(\"h=%.2f 100%%\\n\", h);\n    return 0;\n}\n";
        let mut r = vec![];
        let t = &c2go(src, "a.c", &mut r)[0].1;
        for w in ["func half(x int32) float64 {", "return float64(x) / 2.0", "var h float64 = half(5)", "fmt.Printf(\"h=%.2f 100%%\\n\", h)", "func main() {"] {
            assert!(t.contains(w), "missing {w}\n{t}");
        }
        assert!(!t.contains("\treturn\n"), "{t}");
    }
    #[test]
    fn c2go_comparison_print_and_exit_code() {
        let mut r = vec![];
        let src = "int main(void) {\n    int a = 1;\n    printf(\"%d\\n\", a == 1);\n    return 3;\n}\n";
        let t = &c2go(src, "a.c", &mut r)[0].1;
        assert!(t.contains("TODO(c2go)") && t.contains("os.Exit(int(3))") && !r.is_empty(), "{t}\n{r:?}");
    }
}
