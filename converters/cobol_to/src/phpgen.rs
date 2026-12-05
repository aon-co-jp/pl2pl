//! COBOL → PHP の出力。意味は Python の出力と同じ(数値は 10^小数桁 倍した整数、割り算は 0 方向への切り捨て)。
//! 共通の関数は出力先の runtime.php(名前空間 Cobolto)にある。
use super::*;

/// PHP の展開をしない文字列。
fn q(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn cast(e: String) -> String {
    format!("(string) ({e})")
}

fn rescale(code: &str, from: u32, to: u32, rounded: bool) -> String {
    if from == to {
        code.to_string()
    } else if to > from {
        format!("({code} * {})", p10(to - from))
    } else if rounded {
        format!("_rdiv({code}, {})", p10(from - to))
    } else {
        format!("intdiv({code}, {})", p10(from - to))
    }
}

fn var(p: &Program, name: &str) -> String {
    let (b, _, _) = split_lv(name);
    format!("$this->{}", canon(p, &b))
}

fn sx(p: &Program, e: &Expr) -> (String, u32) {
    match e {
        Expr::Num(n) => lit_num(n),
        Expr::Str(s) => (q(s), 0),
        Expr::Var(v) => (var(p, v), scale_of(p, &split_lv(v).0)),
        Expr::Idx(v, i) => (format!("{}[({}) - 1]", var(p, v), sx(p, i).0), scale_of(p, &split_lv(v).0)),
        Expr::Slice(v, a, len) => {
            let n = len.as_ref().map(|x| sx(p, x).0).unwrap_or("-1".into());
            (format!("_sub({}, {}, {n})", cast(var(p, v)), sx(p, a).0), 0)
        }
        Expr::Neg(x) => {
            let (c, s) = sx(p, x);
            (format!("(-{c})"), s)
        }
        Expr::Func(n, args) => func(p, n, args),
        Expr::Bin(op, a, b) => {
            let (ca, sa) = sx(p, a);
            let (cb, sb) = sx(p, b);
            let both = is_numeric(p, a) && is_numeric(p, b);
            match op {
                '+' | '-' => {
                    if !both || sa == sb {
                        (format!("({ca} {op} {cb})"), sa.max(sb))
                    } else {
                        let s = sa.max(sb);
                        (format!("({} {op} {})", rescale(&ca, sa, s, false), rescale(&cb, sb, s, false)), s)
                    }
                }
                '*' => (format!("({ca} * {cb})"), sa + sb),
                '/' => {
                    if sa == 0 && sb == 0 {
                        (format!("intdiv({ca}, {cb})"), 0)
                    } else {
                        (format!("intdiv({ca} * {}, {cb})", p10(4 + sb)), sa + 4)
                    }
                }
                _ => {
                    let scale = match &**b {
                        Expr::Num(n) if sa > 0 => sa * n.parse::<u32>().unwrap_or(1),
                        _ => sa,
                    };
                    (format!("({ca} ** {cb})"), scale)
                }
            }
        }
    }
}

fn func(p: &Program, n: &str, args: &[Expr]) -> (String, u32) {
    let a: Vec<(String, u32)> = args.iter().map(|x| sx(p, x)).collect();
    let a0 = a.first().cloned().unwrap_or(("0".into(), 0));
    let list = a.iter().map(|x| x.0.clone()).collect::<Vec<_>>().join(", ");
    match n {
        "LENGTH" => {
            if let Some(Expr::Var(v) | Expr::Idx(v, _)) = args.first() {
                if let Some(x) = var_of(p, &split_lv(v).0).filter(|x| x.width > 0) {
                    return (x.width.to_string(), 0);
                }
            }
            (format!("_len({})", cast(a0.0)), 0)
        }
        "UPPER-CASE" => (format!("strtoupper({})", cast(a0.0)), 0),
        "LOWER-CASE" => (format!("strtolower({})", cast(a0.0)), 0),
        "REVERSE" => (format!("_reverse({})", cast(a0.0)), 0),
        "MAX" => (if a.len() > 1 { format!("max({list})") } else { a0.0 }, a0.1),
        "MIN" => (if a.len() > 1 { format!("min({list})") } else { a0.0 }, a0.1),
        "ABS" => (format!("abs({})", a0.0), a0.1),
        "MOD" => (format!("_mod({}, {})", a0.0, a.get(1).map(|x| x.0.clone()).unwrap_or("1".into())), 0),
        "NUMVAL" => (format!("_num({})", cast(a0.0)), 0),
        _ => (a0.0, 0),
    }
}

fn disp(p: &Program, e: &Expr) -> String {
    let (c, s) = sx(p, e);
    if s > 0 && is_numeric(p, e) {
        format!("_fmt({c}, {s})")
    } else {
        c
    }
}

fn cond(p: &Program, c: &Cond) -> String {
    match c {
        Cond::Cmp(o, a, b) => {
            let (ca, sa) = sx(p, a);
            let (cb, sb) = sx(p, b);
            if !(is_numeric(p, a) && is_numeric(p, b)) {
                // PHP の == は数字の文字列を数値として比べるので、文字の比較は strcmp
                format!("(strcmp({}, {}) {o} 0)", cast(ca), cast(cb))
            } else {
                let s = sa.max(sb);
                format!("({} {o} {})", rescale(&ca, sa, s, false), rescale(&cb, sb, s, false))
            }
        }
        Cond::And(a, b) => format!("({} && {})", cond(p, a), cond(p, b)),
        Cond::Or(a, b) => format!("({} || {})", cond(p, a), cond(p, b)),
        Cond::Not(a) => format!("!({})", cond(p, a)),
        Cond::Class(e, k) => format!("_is_class({}, {})", cast(sx(p, e).0), q(k)),
    }
}

fn lv(p: &Program, t: &str) -> String {
    let (_, sub, _) = split_lv(t);
    match sub.and_then(|k| p.subs.get(k)) {
        Some(ix) => format!("{}[({}) - 1]", var(p, t), sx(p, ix).0),
        None => var(p, t),
    }
}

fn val_for(p: &Program, t: &str, e: &Expr) -> String {
    let (b, _, rounded) = split_lv(t);
    let (c, s) = sx(p, e);
    let numeric = is_numeric(p, e);
    if is_num(p, &b) {
        if numeric {
            rescale(&c, s, scale_of(p, &b), rounded)
        } else {
            format!("_num({})", cast(c))
        }
    } else {
        cast(if numeric && s > 0 { disp(p, e) } else { c })
    }
}

fn str_for(p: &Program, t: &str, s: String) -> String {
    if is_num(p, &split_lv(t).0) {
        format!("_num({s})")
    } else {
        s
    }
}

fn divisors(p: &Program, e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Bin(op, a, b) => {
            divisors(p, a, out);
            divisors(p, b, out);
            if *op == '/' {
                out.push(sx(p, b).0);
            }
        }
        Expr::Neg(x) => divisors(p, x, out),
        _ => {}
    }
}

fn size_emit(p: &Program, inner: &Stmt, err: &[Stmt], ok: &[Stmt], ind: usize, o: &mut String) {
    let pad = "    ".repeat(ind);
    let (t, e, kind) = match inner {
        Stmt::Assign(t, e) => (t, e, 0),
        Stmt::AddTo(t, e) => (t, e, 1),
        Stmt::SubFrom(t, e) => (t, e, 2),
        Stmt::MulBy(t, e) => (t, e, 3),
        other => {
            emit(p, std::slice::from_ref(other), ind, o);
            o.push_str(&format!("{pad}// TODO(COBOL_to): ON SIZE ERROR(複数の対象は未対応)\n"));
            return;
        }
    };
    let (b, _, rounded) = split_lv(t);
    let tg = lv(p, t);
    let value = match kind {
        0 => val_for(p, t, e),
        1 => format!("{tg} + {}", val_for(p, t, e)),
        2 => format!("{tg} - {}", val_for(p, t, e)),
        _ => {
            let (c, sc) = sx(p, e);
            let ts = scale_of(p, &b);
            if ts == 0 && sc == 0 { format!("{tg} * {c}") } else { rescale(&format!("({tg} * {c})"), ts + sc, ts, rounded) }
        }
    };
    let width = var_of(p, &b).filter(|v| v.numeric && v.width > 0 && v.width <= 18).map(|v| v.width);
    let over = width.map_or("false".to_string(), |w| format!("abs($sv) >= 10 ** {w}"));
    let mut divs = vec![];
    divisors(p, e, &mut divs);
    if divs.is_empty() {
        o.push_str(&format!("{pad}$sv = {value};\n{pad}$se = {over};\n"));
    } else {
        let zero = divs.iter().map(|d| format!("({d}) == 0")).collect::<Vec<_>>().join(" || ");
        o.push_str(&format!("{pad}if ({zero}) {{\n{pad}    $se = true;\n{pad}}} else {{\n{pad}    $sv = {value};\n{pad}    $se = {over};\n{pad}}}\n"));
    }
    o.push_str(&format!("{pad}if ($se) {{\n"));
    emit(p, err, ind + 1, o);
    o.push_str(&format!("{pad}}} else {{\n{pad}    {tg} = $sv;\n"));
    emit(p, ok, ind + 1, o);
    o.push_str(&format!("{pad}}}\n"));
}

fn block(p: &Program, head: String, body: &[Stmt], ind: usize, o: &mut String) {
    let pad = "    ".repeat(ind);
    o.push_str(&format!("{pad}{head} {{\n"));
    emit(p, body, ind + 1, o);
    o.push_str(&format!("{pad}}}\n"));
}

fn if_else(p: &Program, test: String, yes: &[Stmt], no: &[Stmt], ind: usize, o: &mut String) {
    let pad = "    ".repeat(ind);
    o.push_str(&format!("{pad}if ({test}) {{\n"));
    emit(p, yes, ind + 1, o);
    if !no.is_empty() {
        o.push_str(&format!("{pad}}} else {{\n"));
        emit(p, no, ind + 1, o);
    }
    o.push_str(&format!("{pad}}}\n"));
}

/// READ / RETURN の INTO を、1 項目のレコードの MOVE にする。
fn with_into(p: &Program, file: &str, into: &Option<String>, rest: &[Stmt]) -> Vec<Stmt> {
    let mut ok = vec![];
    if let Some(i) = into {
        match p.files.iter().find(|x| x.name == file) {
            Some(fd) if fd.fields.len() == 1 => ok.push(Stmt::Move(Expr::Var(fd.fields[0].clone()), vec![i.clone()])),
            _ => ok.push(Stmt::Todo("READ / RETURN INTO: 複数項目のレコードは未対応".into())),
        }
    }
    ok.extend(rest.iter().cloned());
    ok
}

/// WRITE / RELEASE の FROM
fn from_record(p: &Program, file: &str, from: &Option<Expr>, ind: usize, o: &mut String) {
    if let Some(e) = from {
        match p.files.iter().find(|x| x.name == file) {
            Some(fd) if fd.fields.len() == 1 => emit(p, &[Stmt::Move(e.clone(), vec![fd.fields[0].clone()])], ind, o),
            _ => o.push_str(&format!("{}// TODO(COBOL_to): WRITE / RELEASE FROM: 複数項目のレコードは未対応\n", "    ".repeat(ind))),
        }
    }
}

/// INSPECT の本体。`m` は対象の文字列を持つ PHP の変数か項目。置き換え後の値の式を返す(数え上げは None)。
fn inspect(p: &Program, op: &Inspect, m: &str, ind: usize, o: &mut String) -> Option<String> {
    let s = |e: &Expr| cast(sx(p, e).0);
    match op {
        Inspect::Tally(c, pat, lead) => {
            let pattern = pat.as_ref().map(|e| s(e)).unwrap_or("null".into());
            o.push_str(&format!("{}$this->{} += _tally({m}, {pattern}, {lead});\n", "    ".repeat(ind), canon(p, c)));
            None
        }
        Inspect::Replace { lead: true, from, to, .. } => Some(format!("_replace_lead({m}, {}, {})", s(from), s(to))),
        Inspect::Replace { first: true, from, to, .. } => Some(format!("_replace_first({m}, {}, {})", s(from), s(to))),
        Inspect::Replace { from, to, .. } => Some(format!("str_replace({}, {}, {m})", s(from), s(to))),
        Inspect::Convert(a, b) => Some(format!("_convert({m}, {}, {})", s(a), s(b))),
    }
}

fn sql_emit(p: &Program, kind: &SqlKind, sql: &str, params: &[String], into: &[String], ind: usize, o: &mut String) {
    let pad = "    ".repeat(ind);
    let sc = format!("$this->{}", canon(p, "sqlcode"));
    let list = params
        .iter()
        .map(|n| {
            let (name, flag) = n.split_once(':').map_or((n.as_str(), None), |(a, b)| (a, Some(b)));
            let base = cast(disp(p, &Expr::Var(name.to_string())));
            match flag {
                Some(f) => format!("($this->{} < 0 ? SQL_NULL : {base})", canon(p, f)),
                None => base,
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let assigns = |row: &str, pad: &str| -> String {
        let mut a = String::new();
        for (i, item) in into.iter().enumerate() {
            let (name, flag) = item.split_once(':').map_or((item.as_str(), None), |(x, y)| (x, Some(y)));
            let (numeric, scale) = var_of(p, name).map(|v| (v.numeric, v.scale)).unwrap_or((true, 0));
            let raw = format!("({row}[{i}] ?? '')");
            if let Some(f) = flag {
                a += &format!("{pad}$this->{} = {raw} === SQL_NULL ? -1 : 0;\n", canon(p, f));
            }
            let src = format!("({raw} === SQL_NULL ? '' : {raw})");
            let c = canon(p, name);
            a += &if numeric { format!("{pad}$this->{c} = _sqlnum({src}, {scale});\n") } else { format!("{pad}$this->{c} = (string) {src};\n") };
        }
        a
    };
    let inner = format!("{pad}    ");
    match kind {
        SqlKind::Exec => o.push_str(&format!("{pad}[{sc}] = _sql({}, [{list}]);\n", q(sql))),
        SqlKind::Prep(n) => o.push_str(&format!("{pad}$this->_prep[{}] = trim({});\n{pad}{sc} = 0;\n", q(n), cast(disp(p, &Expr::Var(sql.to_string()))))),
        SqlKind::ExecPrep(n) => o.push_str(&format!("{pad}if (isset($this->_prep[{0}])) {{\n{inner}[{sc}] = _sql($this->_prep[{0}], [{list}]);\n{pad}}} else {{\n{inner}{sc} = -518;\n{pad}}}\n", q(n))),
        SqlKind::ExecDyn => o.push_str(&format!("{pad}[{sc}] = _sql(trim({}), []);\n", cast(disp(p, &Expr::Var(sql.to_string()))))),
        SqlKind::Select => {
            o.push_str(&format!("{pad}[$c, $rows] = _sql({}, [{list}]);\n{pad}{sc} = $c !== 0 ? $c : (count($rows) === 0 ? 100 : 0);\n{pad}if ($c === 0 && count($rows) > 0) {{\n", q(sql)));
            o.push_str(&assigns("$rows[0]", &inner));
            o.push_str(&format!("{pad}}}\n"));
        }
        SqlKind::Open(n) => o.push_str(&format!("{pad}[$c, $rows] = _sql({}, [{list}]);\n{pad}{sc} = $c;\n{pad}$this->_cur[{}] = [$rows, 0];\n", q(sql), q(n))),
        SqlKind::Fetch(n) => {
            o.push_str(&format!("{pad}if (isset($this->_cur[{0}]) && $this->_cur[{0}][1] < count($this->_cur[{0}][0])) {{\n{inner}$row = $this->_cur[{0}][0][$this->_cur[{0}][1]++];\n{inner}{sc} = 0;\n", q(n)));
            o.push_str(&assigns("$row", &inner));
            o.push_str(&format!("{pad}}} else {{\n{inner}{sc} = isset($this->_cur[{}]) ? 100 : -501;\n{pad}}}\n", q(n)));
        }
        SqlKind::Close(n) => o.push_str(&format!("{pad}{sc} = isset($this->_cur[{0}]) ? 0 : -501;\n{pad}unset($this->_cur[{0}]);\n", q(n))),
    }
}

fn sort_emit(p: &Program, s: &Stmt, ind: usize, o: &mut String) {
    let Stmt::SortFile(sd, keys, using, giving, input, output) = s else { return };
    let pad = "    ".repeat(ind);
    let layout = p.files.iter().find(|f| &f.name == sd).or_else(|| using.first().and_then(|u| p.files.iter().find(|f| &f.name == u)));
    let mut ks = vec![];
    for (key, ascending) in keys {
        let mut off = 0usize;
        let mut hit = None;
        for field in layout.map(|f| f.fields.as_slice()).unwrap_or_default() {
            let v = var_of(p, field);
            let w = v.map(|x| x.width.max(1)).unwrap_or(1);
            if ident(field) == *key {
                hit = Some(format!("[{off}, {w}, {}, {}]", v.map(|x| x.numeric).unwrap_or(false), !*ascending));
            }
            off += w;
        }
        match hit {
            Some(h) => ks.push(h),
            None => {
                o.push_str(&format!("{pad}// TODO(COBOL_to): SORT のキー {key} がレコードの項目に無い\n"));
                return;
            }
        }
    }
    let perform = |pr: &(String, Option<String>)| match &pr.1 {
        Some(b) => Stmt::Thru(pr.0.clone(), b.clone()),
        None => Stmt::Call(pr.0.clone()),
    };
    o.push_str(&format!("{pad}$this->_sort = [];\n"));
    match input {
        Some(pr) => emit(p, &[perform(pr)], ind, o),
        None => using.iter().for_each(|u| o.push_str(&format!("{pad}$this->sort_read({});\n", q(u)))),
    }
    o.push_str(&format!("{pad}_sort_records($this->_sort, [{}]);\n", ks.join(", ")));
    match output {
        Some(pr) => {
            o.push_str(&format!("{pad}$this->_sort_pos = 0;\n"));
            emit(p, &[perform(pr)], ind, o);
        }
        None => giving.iter().for_each(|g| o.push_str(&format!("{pad}$this->sort_write({});\n", q(g)))),
    }
}

fn emit(p: &Program, ss: &[Stmt], ind: usize, o: &mut String) {
    let pad = "    ".repeat(ind);
    for s in ss {
        match s {
            Stmt::Display(a) | Stmt::DisplayNoNl(a) => {
                let mut items: Vec<String> = a.iter().map(|e| cast(disp(p, e))).collect();
                if matches!(s, Stmt::Display(_)) {
                    items.push("\"\\n\"".into());
                }
                if !items.is_empty() {
                    o.push_str(&format!("{pad}$this->_out .= {};\n", items.join(" . ")));
                }
            }
            Stmt::Accept(t) => o.push_str(&format!("{pad}{} = {};\n", lv(p, t), str_for(p, t, "_accept()".into()))),
            Stmt::AcceptSys(t, kind) => o.push_str(&format!("{pad}{} = {};\n", lv(p, t), str_for(p, t, format!("_sys({})", q(kind))))),
            Stmt::Move(src, targets) => targets.iter().for_each(|t| o.push_str(&format!("{pad}{} = {};\n", lv(p, t), val_for(p, t, src)))),
            Stmt::Assign(t, e) => o.push_str(&format!("{pad}{} = {};\n", lv(p, t), val_for(p, t, e))),
            Stmt::AddTo(t, e) => o.push_str(&format!("{pad}{} += {};\n", lv(p, t), val_for(p, t, e))),
            Stmt::SubFrom(t, e) => o.push_str(&format!("{pad}{} -= {};\n", lv(p, t), val_for(p, t, e))),
            Stmt::MulBy(t, e) => {
                let (b, _, rounded) = split_lv(t);
                let (c, sc) = sx(p, e);
                let ts = scale_of(p, &b);
                let tg = lv(p, t);
                if ts == 0 && sc == 0 {
                    o.push_str(&format!("{pad}{tg} *= {c};\n"));
                } else {
                    o.push_str(&format!("{pad}{tg} = {};\n", rescale(&format!("({tg} * {c})"), ts + sc, ts, rounded)));
                }
            }
            Stmt::If(Cond::Cmp(op, Expr::Num(a), Expr::Num(b)), body, _) if op == "==" && a == "1" && b == "1" => emit(p, body, ind, o),
            Stmt::If(c, yes, no) => if_else(p, cond(p, c), yes, no, ind, o),
            Stmt::Perform(lp, body) => match lp {
                Loop::Once => emit(p, body, ind, o),
                Loop::Times(n) => block(p, format!("for ($t{ind} = 0, $n{ind} = {}; $t{ind} < $n{ind}; $t{ind}++)", sx(p, n).0), body, ind, o),
                Loop::Until(c) => block(p, format!("while (!{})", format!("({})", cond(p, c))), body, ind, o),
                Loop::Varying { var, from, by, until } => {
                    o.push_str(&format!("{pad}{} = {};\n{pad}while (!({})) {{\n", lv(p, var), val_for(p, var, from), cond(p, until)));
                    emit(p, body, ind + 1, o);
                    o.push_str(&format!("{pad}    {} += {};\n{pad}}}\n", lv(p, var), val_for(p, var, by)));
                }
            },
            Stmt::Call(n) => o.push_str(&format!("{pad}if (($r = $this->p_{n}()) !== 0) {{\n{pad}    return $r;\n{pad}}}\n")),
            Stmt::Thru(a, b) => match (p.paragraphs.iter().position(|x| &x.0 == a), p.paragraphs.iter().position(|x| &x.0 == b)) {
                (Some(x), Some(y)) if x <= y => {
                    let calls: Vec<Stmt> = p.paragraphs[x..=y].iter().map(|q| Stmt::Call(q.0.clone())).collect();
                    emit(p, &calls, ind, o);
                }
                _ => o.push_str(&format!("{pad}// TODO(COBOL_to): PERFORM {a} THRU {b}: 段落が見つからない/順序が逆\n")),
            },
            Stmt::Goto(n) => o.push_str(&format!("{pad}$this->_goto = {};\n{pad}return 2;\n", q(n))),
            Stmt::Initialize(names) => {
                for n in names {
                    let (b, _, _) = split_lv(n);
                    match var_of(p, &b) {
                        Some(v) => {
                            let zero = if v.numeric { Expr::Num("0".into()) } else { Expr::Str(String::new()) };
                            emit(p, &[Stmt::Move(zero, vec![n.clone()])], ind, o);
                        }
                        None => o.push_str(&format!("{pad}// TODO(COBOL_to): INITIALIZE {b}: 群項目は未対応\n")),
                    }
                }
            }
            Stmt::Str(sources, target) => {
                let items: Vec<String> = sources
                    .iter()
                    .map(|(e, d)| match d {
                        None => cast(disp(p, e)),
                        Some(d) => format!("_upto({}, {})", cast(disp(p, e)), cast(sx(p, d).0)),
                    })
                    .collect();
                o.push_str(&format!("{pad}{} = {};\n", lv(p, target), str_for(p, target, format!("({})", items.join(" . ")))));
            }
            Stmt::Unstring(src, d, all, targets) => {
                o.push_str(&format!("{pad}$u = _split({}, {}, {all});\n", cast(sx(p, src).0), cast(sx(p, d).0)));
                for (k, t) in targets.iter().enumerate() {
                    o.push_str(&format!("{pad}if (count($u) > {k}) {{\n{pad}    {} = {};\n{pad}}}\n", lv(p, t), str_for(p, t, format!("$u[{k}]"))));
                }
            }
            Stmt::Inspect(target, op) => {
                let t = format!("$this->{}", canon(p, target));
                if let Some(v) = inspect(p, op, &cast(t.clone()), ind, o) {
                    o.push_str(&format!("{pad}{t} = {v};\n"));
                }
            }
            Stmt::InspectScoped(target, op, after, before) => {
                let t = format!("$this->{}", canon(p, target));
                let a = after.as_ref().map(|e| cast(sx(p, e).0)).unwrap_or("null".into());
                let b = before.as_ref().map(|e| cast(sx(p, e).0)).unwrap_or("null".into());
                o.push_str(&format!("{pad}[$head, $mid, $tail] = _scope({}, {a}, {b});\n", cast(t.clone())));
                if let Some(v) = inspect(p, op, "$mid", ind, o) {
                    o.push_str(&format!("{pad}{t} = $head . {v} . $tail;\n"));
                }
            }
            Stmt::CallExt(name, args) => o.push_str(&format!("{pad}call_ext({}, [{}]);\n", q(name), args.iter().map(|e| disp(p, e)).collect::<Vec<_>>().join(", "))),
            Stmt::Open(f, mode) => o.push_str(&format!("{pad}$this->f_open({}, {});\n", q(f), q(mode))),
            Stmt::Close(f) => o.push_str(&format!("{pad}$this->f_close({});\n", q(f))),
            Stmt::Read(f, into, at_end, not_at_end) => if_else(p, format!("$this->f_read({})", q(f)), &with_into(p, f, into, not_at_end), at_end, ind, o),
            Stmt::Write(f, from) => {
                from_record(p, f, from, ind, o);
                o.push_str(&format!("{pad}$this->f_write({});\n", q(f)));
            }
            Stmt::SortFile(..) => sort_emit(p, s, ind, o),
            Stmt::Release(f, from) => {
                from_record(p, f, from, ind, o);
                o.push_str(&format!("{pad}$this->_sort[] = $this->f_pack({});\n", q(f)));
            }
            Stmt::Return(f, into, at_end, not_at_end) => {
                o.push_str(&format!("{pad}if ($this->_sort_pos < count($this->_sort)) {{\n{pad}    $this->f_unpack({}, $this->_sort[$this->_sort_pos++]);\n", q(f)));
                emit(p, &with_into(p, f, into, not_at_end), ind + 1, o);
                o.push_str(&format!("{pad}}} else {{\n"));
                emit(p, at_end, ind + 1, o);
                o.push_str(&format!("{pad}}}\n"));
            }
            Stmt::Sql(kind, sql, params, into) => sql_emit(p, kind, sql, params, into, ind, o),
            Stmt::SizeErr(inner, err, ok) => size_emit(p, inner, err, ok, ind, o),
            Stmt::Stop => o.push_str(&format!("{pad}return 1;\n")),
            Stmt::Nop => {}
            Stmt::Todo(t) => o.push_str(&format!("{pad}// TODO(COBOL_to): 未対応の文 {}\n", t.replace("?>", "? >").replace('\n', " "))),
        }
    }
}

fn initial(v: &Var) -> String {
    if v.numeric {
        return init_value(v);
    }
    let s = v.init.as_str();
    let quoted = s.len() >= 2 && ((s.starts_with('\'') && s.ends_with('\'')) || (s.starts_with('"') && s.ends_with('"')));
    q(if quoted { &s[1..s.len() - 1] } else { s })
}

pub fn to_php(p: &Program, class: &str) -> String {
    let mut o = String::from("<?php\n// COBOL_to generated (PHP). 数値は整数(10^小数桁 倍)、文字は string。\ndeclare(strict_types=0);\n\nnamespace Cobolto;\n\nrequire_once __DIR__ . '/runtime.php';\n\n");
    o += &note_lines(p, "//");
    o += &format!("final class {class} extends State\n{{\n");
    for v in &p.vars {
        let note = if v.undeclared { " // TODO(COBOL_to): 宣言が見つからない変数" } else { "" };
        o += &format!("    public ${};{note}\n", ident(&v.name));
    }
    o += "\n    protected array $_files = [\n";
    for f in &p.files {
        let fields: Vec<String> = f
            .fields
            .iter()
            .map(|n| {
                let v = var_of(p, n);
                format!("[{}, {}, {}]", q(n), v.map(|x| x.width.max(1)).unwrap_or(1), v.map(|x| x.numeric).unwrap_or(false))
            })
            .collect();
        let status = f.status.as_ref().map(|s| q(s)).unwrap_or("null".into());
        o += &format!("        {} => ['assign' => {}, 'literal' => {}, 'status' => {status}, 'fields' => [{}]],\n", q(&f.name), q(&f.assign), f.assign_lit, fields.join(", "));
    }
    o += "    ];\n";
    let names: Vec<String> = order(p).iter().map(|n| q(n)).collect();
    o += &format!("    protected array $_order = [{}];\n\n    public function __construct()\n    {{\n", names.join(", "));
    for v in &p.vars {
        let init = initial(v);
        let value = if v.occurs > 0 { format!("array_fill(0, {}, {init})", v.occurs) } else { init };
        o += &format!("        $this->{} = {value};\n", ident(&v.name));
    }
    o += "    }\n";
    let mut bodies: Vec<(String, &Vec<Stmt>)> = vec![("_entry".into(), &p.stmts)];
    bodies.extend(p.paragraphs.iter().map(|(n, ss)| (n.clone(), ss)));
    for (n, ss) in bodies {
        o += &format!("\n    protected function p_{n}(): int\n    {{\n");
        emit(p, ss, 2, &mut o);
        o += "        return 0;\n    }\n";
    }
    o += &format!("}}\n\nif (PHP_SAPI === 'cli' && realpath($_SERVER['argv'][0] ?? '') === __FILE__) {{\n    echo {class}::run();\n}}\n");
    o
}
