//! `pl2pl cs2rust`: 単純な C#(`static` メソッド・int/long/double/bool/string・for/while/if/else・
//! `Console.WriteLine`/`Write`・補間文字列・キャスト)を Rust へ変換する最初の一歩。
//! クラスのインスタンス・LINQ・ジェネリクス・例外・async・配列は TODO として残しレポートに載せる。
//! 注意: C# の int は 32 ビット(桁あふれは折り返す)、変換後の Rust は debug ではパニックする。

fn ty(t: &str) -> Option<&'static str> {
    match t.trim() {
        "int" => Some("i32"),
        "long" => Some("i64"),
        "double" => Some("f64"),
        "float" => Some("f32"),
        "bool" => Some("bool"),
        "string" => Some("&str"),
        _ => None,
    }
}

thread_local! {
    /// `foreach (var g in xs.GroupBy(..))` のグループ変数(名前, 要素型)
    static GROUPS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// `var gs = xs.GroupBy(..);` で受けたグループ列の変数(名前, 要素型)
    static GVARS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 変換中の C# ソース全体(LINQ の要素型を宣言から決めるため)
    static SRC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// 配列・List 変数の要素型を宣言(`double[] ds`・`List<string> xs`)から決める。分からなければ i32
fn elem_of(n: &str) -> &'static str {
    if let Some(g) = n.strip_prefix("__g_") {
        if let Some((_, et)) = GROUPS.with(|v| v.borrow().iter().find(|(a, _)| a == g).cloned()) {
            return match et.as_str() {
                "f64" => "f64",
                "i64" => "i64",
                "&str" => "&str",
                "bool" => "bool",
                _ => "i32",
            };
        }
    }
    SRC.with(|s| {
        let s = s.borrow();
        let re = crate::util::rxc(&format!(
            r"\b(?:(\w+)\[\]|List<(\w+)>)\s+{}\b",
            regex::escape(n)
        ))
        .unwrap();
        match re
            .captures(&s)
            .and_then(|c| c.get(1).or(c.get(2)).map(|m| m.as_str().to_string()))
            .as_deref()
        {
            Some("double") | Some("float") => "f64",
            Some("long") => "i64",
            Some("string") => "&str",
            Some("bool") => "bool",
            _ => "i32",
        }
    })
}

thread_local! {
    /// string 型の変数名(`.Length` を `.len()` にするため)。
    static STRS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn is_str(n: &str) -> bool {
    STRS.with(|v| v.borrow().iter().any(|x| x == n))
}

thread_local! {
    /// int / long の変数名とフィールド名(小数との演算で `as f64` を付ける)。
    static INTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn note_int(n: &str) {
    INTS.with(|v| v.borrow_mut().push(n.to_string()));
}

/// 小数を含む式の中の整数変数(`self.X` 形のフィールドも)を `(x as f64)` にする。`[...]` の中は触らない。
fn wrap_ints(s: &str) -> String {
    let names = INTS.with(|v| v.borrow().clone());
    if names.is_empty() {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let (mut i, mut depth) = (0usize, 0i32);
    while i < chars.len() {
        let c = chars[i];
        if c == '[' {
            depth += 1;
        } else if c == ']' {
            depth -= 1;
        }
        if depth == 0
            && (c.is_alphabetic() || c == '_')
            && (i == 0
                || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_' || chars[i - 1] == '.'))
        {
            let mut j = i;
            while j < chars.len()
                && (chars[j].is_alphanumeric() || chars[j] == '_' || chars[j] == '.')
            {
                j += 1;
            }
            let word: String = chars[i..j].iter().collect();
            let bare = word
                .strip_prefix("self.")
                .or_else(|| word.strip_prefix("self_."))
                .unwrap_or(&word);
            let next = chars.get(j).copied().unwrap_or(' ');
            let is_call = next == '(' || (next == ':' && chars.get(j + 1) == Some(&':'));
            let prev_as = out.trim_end().ends_with(" as") || out.trim_end().ends_with("as");
            if !is_call
                && !prev_as
                && names
                    .iter()
                    .any(|n| n == &word || (n == bare && !word.starts_with("self")))
                && !word.contains(".len")
            {
                out.push_str(&format!("({word} as f64)"));
                i = j;
                continue;
            }
            out.push_str(&word);
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

thread_local! {
    /// 変換対象のクラス名(`new C(..)` を `C::new(..)` にする)。
    static CLASSES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// インターフェース型の要素を持つリスト(`List<IShape>`)の変数名。`Vec<Box<dyn I>>` にする。
    static DYNLISTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    /// クラス・インターフェース型の引数を取る関数の名前と、その引数の位置(`new` を直接渡すとき `&mut` を付ける)。
    static REFFNS: std::cell::RefCell<Vec<(String, Vec<usize>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// double / float のフィールド名(メソッド内の整数リテラルを `2.0` にする判断に使う)。
    static FFLOATS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// bool 型の変数名(C# は True/False と表示するので、表示の直前に文字列へ直す)。
    static BOOLS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// bool を返す static メソッド名(呼び出し結果の表示を True/False にする)。
    static BOOLFNS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn note_bool(n: &str) {
    BOOLS.with(|b| b.borrow_mut().push(n.to_string()));
}

/// 式が bool かどうかの簡単な判定(比較・論理演算・ContainsKey・bool 変数・true/false)。
fn boolish(e: &str) -> bool {
    let t = e.trim();
    if t == "true" || t == "false" {
        return true;
    }
    if BOOLS.with(|b| b.borrow().iter().any(|x| x == t)) {
        return true;
    }
    let t = t.strip_prefix('!').unwrap_or(t);
    if BOOLS.with(|b| b.borrow().iter().any(|x| x == t)) {
        return true;
    }
    if t.contains("ContainsKey(")
        || t.contains(".Contains(")
        || t.contains(".StartsWith(")
        || t.contains(".EndsWith(")
    {
        return true;
    }
    if BOOLFNS.with(|f| f.borrow().iter().any(|n| t.starts_with(&format!("{n}(")))) {
        return true;
    }
    // 文字列リテラルの外にある比較・論理演算子
    let mut q = false;
    let b: Vec<char> = t.chars().collect();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            '"' => q = !q,
            '=' | '!' | '<' | '>' | '&' | '|' if !q => {
                let two: String = b[i..(i + 2).min(b.len())].iter().collect();
                if matches!(two.as_str(), "==" | "!=" | "<=" | ">=" | "&&" | "||") {
                    return true;
                }
                if (b[i] == '<' || b[i] == '>') && !t.contains("=>") {
                    return true;
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// 表示用の式: bool なら `"True"`/`"False"` の文字列にする。
fn show(e: &str) -> String {
    if boolish(e) {
        format!("(if {} {{ \"True\" }} else {{ \"False\" }})", expr(e))
    } else {
        expr(e)
    }
}

thread_local! {
    /// Dictionary の変数名(読み取りは `get(..).expect(..)`、書き込みは insert にする)。
    static DICTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn is_dict(n: &str) -> bool {
    DICTS.with(|d| d.borrow().iter().any(|x| x == n))
}

thread_local! {
    /// 配列・List の変数名(関数へ渡すとき `&` を付ける)。
    static VECS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn note_vec(n: &str) {
    VECS.with(|v| v.borrow_mut().push(n.to_string()));
}

/// `int[]` / `List<int>` の要素型(対応する型だけ)。
fn elem_ty(t: &str) -> Option<&'static str> {
    let t = t.trim();
    if let Some(i) = t.strip_suffix("[]") {
        return ty(i);
    }
    t.strip_prefix("List<")
        .and_then(|x| x.strip_suffix('>'))
        .and_then(ty)
}

thread_local! {
    /// メソッド内の double / float 変数名(整数リテラルを `2.0` に直す判断に使う)。
    static FLOATS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn note_float(n: &str) {
    FLOATS.with(|f| f.borrow_mut().push(n.to_string()));
}

/// 式が小数を含むとき、単独の整数リテラルを `N.0` にする(C# は `x / 2` を許すが Rust は許さない)。
fn floatify(s: &str) -> String {
    let mut names = FLOATS.with(|f| f.borrow().clone());
    names.extend(FFLOATS.with(|f| f.borrow().clone()));
    let has_float = s.contains("as f64")
        || s.contains("consts::PI")
        || s.contains("as f32")
        || names.iter().any(|n| {
            crate::util::rxc(&format!(r"\b{}\b", regex::escape(n)))
                .unwrap()
                .is_match(s)
        });
    if !has_float {
        return s.to_string();
    }
    let lit = crate::util::rxc(r"(^|[^\w\.])(\d+)([^\w\.]|$)").unwrap();
    let mut cur = wrap_ints(s);
    for _ in 0..3 {
        cur = lit.replace_all(&cur, "${1}${2}.0${3}").into_owned();
    }
    cur
}

thread_local! {
    /// コンストラクターの引数の型: (クラス名, 型の並び)。`new C(2)` の整数を float の引数では小数にする。
    static CTORS: std::cell::RefCell<Vec<(String, Vec<String>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// インターフェース名(trait にし、引数の型は `&dyn` にする)。
    static IFACES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// クラス型のローカル変数(関数へ渡すとき `&mut` を付ける)。
    static OWNED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    static TRY_OPEN: std::cell::RefCell<bool> = const { std::cell::RefCell::new(false) };
}

thread_local! {
    /// `catch (Exception e)` の変数名(`e.Message` を文字列の `e` にする)。
    static CATCHES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 閉じ括弧の位置(`s` の `open` 番目は `(`)。見つからなければ None。
fn matching_paren(s: &[char], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    for (k, &c) in s.iter().enumerate().skip(open) {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

/// `xs.Where(x => c).Select(x => e).Sum()` のような LINQ の呼び出し(配列・List 変数に対するもの)を、イテレーターの呼び出しに直す。
/// 対応: Where・Select(途中)、Sum・Count・Max・Min・Any・All(終わり)。それ以外が続くものは元のまま残す。
/// GroupBy: キーが最初に出た順のグループ(LINQ と同じ順)を (キー, 要素の Vec) の列で作る式
fn group_vec(xs: &str, p: &str, key: &str, et: &str) -> String {
    format!("{{ let mut gs: Vec<(_, Vec<{et}>)> = vec![]; for {p} in {xs}.iter().copied() {{ let k = {key}; match gs.iter_mut().find(|(a, _)| *a == k) {{ Some((_, v)) => v.push({p}), None => gs.push((k, vec![{p}])) }} }} gs }}")
}

fn linq(e: &str) -> String {
    let names = VECS.with(|v| v.borrow().clone());
    let mut s = e.to_string();
    for n in names {
        loop {
            let chars: Vec<char> = s.chars().collect();
            let pat = format!("{n}.");
            let text: String = chars.iter().collect();
            let Some(pos) = text.match_indices(&pat).map(|(i, _)| i).find(|&i| {
                let before = text[..i].chars().last();
                let after = &text[i + pat.len()..];
                !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
                    && [
                        "Where(",
                        "Select(",
                        "Sum(",
                        "Count(",
                        "Max(",
                        "Min(",
                        "Any(",
                        "All(",
                        "OrderBy(",
                        "OrderByDescending(",
                        "Distinct(",
                        "Take(",
                        "Skip(",
                        "First(",
                        "ToList(",
                        "ToArray(",
                    ]
                    .iter()
                    .any(|m| after.starts_with(m))
            }) else {
                break;
            };
            // 文字位置に直す
            let start = text[..pos].chars().count();
            let mut k = start + pat.chars().count();
            let mut iter = format!("{n}.iter().copied()");
            let et = elem_of(&n);
            let mut keys: Vec<(String, String, bool)> = vec![];
            let flush = |iter: &mut String, keys: &mut Vec<(String, String, bool)>| {
                if keys.is_empty() {
                    return;
                }
                let cmp: Vec<String> = keys
                    .iter()
                    .map(|(p, b, d)| {
                        // キーはブロックで求める(&str を返す閉包は寿命の推論が通らないため)。
                        // 小数も比べられるよう partial_cmp(NaN の扱いは C# と違うが未対応)
                        let kx = format!("{{ let {p}: {et} = *x; {b} }}");
                        let ky = format!("{{ let {p}: {et} = *y; {b} }}");
                        // 比べられない(NaN)ときは C# と同じく NaN を最小とする: NaN は自分自身と等しくない
                        let ord = |a: &str, b: &str| format!("{{ let (a, b) = ({a}, {b}); a.partial_cmp(&b).unwrap_or_else(|| (b != b).cmp(&(a != a))) }}");
                        if *d { ord(&ky, &kx) } else { ord(&kx, &ky) }
                    })
                    .collect();
                *iter = format!("{{ let mut v: Vec<{et}> = {iter}.collect(); v.sort_by(|x, y| {}); v }}.into_iter()", cmp.join(".then_with(|| ") + &")".repeat(cmp.len() - 1));
                keys.clear();
            };
            let mut done = false;
            let mut result: Option<String> = None;
            while !done {
                let rest: String = chars[k..].iter().collect();
                let Some(m) = [
                    "Where",
                    "Select",
                    "Sum",
                    "Count",
                    "Max",
                    "Min",
                    "Any",
                    "All",
                    "OrderByDescending",
                    "OrderBy",
                    "ThenByDescending",
                    "ThenBy",
                    "Distinct",
                    "Take",
                    "Skip",
                    "First",
                    "ToList",
                    "ToArray",
                ]
                .iter()
                .find(|m| rest.starts_with(&format!("{m}("))) else {
                    break;
                };
                let open = k + m.chars().count();
                let Some(close) = matching_paren(&chars, open) else {
                    break;
                };
                let arg: String = chars[open + 1..close].iter().collect();
                let lam = crate::util::rxc(r"^\s*(\w+)\s*=>\s*(.+)$")
                    .unwrap()
                    .captures(&arg)
                    .map(|c| (c[1].to_string(), expr(&c[2])));
                k = close + 1;
                if !m.starts_with("ThenBy") && !m.starts_with("OrderBy") {
                    flush(&mut iter, &mut keys);
                }
                match (*m, lam, arg.trim().is_empty()) {
                    ("Where", Some((p, b)), _) => iter = format!("{iter}.filter(|&{p}| {b})"),
                    ("Select", Some((p, b)), _) => iter = format!("{iter}.map(|{p}| {b})"),
                    // OrderBy は安定な並べ替え(LINQ と同じく同じ値の順序を保つ)
                    // OrderBy・ThenBy はキーをためて、次の別の呼び出しの前に1回だけ安定に並べ替える
                    ("OrderBy" | "OrderByDescending" | "ThenBy" | "ThenByDescending", Some((p, b)), _) => {
                        if m.starts_with("Order") {
                            flush(&mut iter, &mut keys);
                        }
                        keys.push((p, b, m.ends_with("Descending")));
                    }
                    // Distinct は最初に出た順を保つ(LINQ と同じ)
                    ("Distinct", None, true) => iter = format!("{{ let mut s: Vec<{et}> = vec![]; {iter}.filter(|x| if s.contains(x) {{ false }} else {{ s.push(*x); true }}).collect::<Vec<{et}>>() }}.into_iter()"),
                    ("Take", None, false) => iter = format!("{iter}.take(({}) as usize)", expr(&arg)),
                    ("Skip", None, false) => iter = format!("{iter}.skip(({}) as usize)", expr(&arg)),
                    ("ToList", None, true) | ("ToArray", None, true) => {
                        result = Some(format!("{iter}.collect::<Vec<{et}>>()"));
                        done = true;
                    }
                    // First は無いと例外(C#)→ Rust では停止(panic)
                    ("First", None, true) => {
                        result = Some(format!("{iter}.next().unwrap()"));
                        done = true;
                    }
                    ("First", Some((p, b)), _) => {
                        result = Some(format!("{iter}.find(|&{p}| {b}).unwrap()"));
                        done = true;
                    }
                    ("Count", None, true) => {
                        result = Some(format!("({iter}.count() as i32)"));
                        done = true;
                    }
                    ("Count", Some((p, b)), _) => {
                        result = Some(format!("({iter}.filter(|&{p}| {b}).count() as i32)"));
                        done = true;
                    }
                    ("Sum", None, true) => {
                        result = Some(format!("{iter}.reduce(|a, b| a + b).unwrap_or_default()"));
                        done = true;
                    }
                    ("Max", None, true) => {
                        result = Some(format!("{iter}.reduce(|a, b| if b > a {{ b }} else {{ a }}).unwrap_or_default()"));
                        done = true;
                    }
                    ("Min", None, true) => {
                        result = Some(format!("{iter}.reduce(|a, b| if b < a {{ b }} else {{ a }}).unwrap_or_default()"));
                        done = true;
                    }
                    ("Any", Some((p, b)), _) => {
                        result = Some(format!("{iter}.any(|{p}| {b})"));
                        done = true;
                    }
                    ("All", Some((p, b)), _) => {
                        result = Some(format!("{iter}.all(|{p}| {b})"));
                        done = true;
                    }
                    _ => break,
                }
                if !done && !chars.get(k).is_some_and(|&c| c == '.') {
                    break;
                }
                if !done {
                    k += 1;
                }
            }
            match result {
                Some(r) => {
                    let head: String = chars[..start].iter().collect();
                    let tail: String = chars[k..].iter().collect();
                    s = format!("{head}{r}{tail}");
                }
                None => break,
            }
        }
    }
    s
}

/// LINQ のクエリ構文 `from x in xs where 条件 orderby キー [descending] select 式` をメソッド呼び出しの形へ
/// (`(from ..)` の括弧つき、または式の終わりまでの形)。
fn query(e: &str) -> String {
    let re = crate::util::rxc(r"(\()?\bfrom\s+(\w+)\s+in\s+(\w+)((?:\s+where\s+.+?)?)(?:\s+orderby\s+(.+?)(\s+descending)?)?\s+select\s+(.+)$").unwrap();
    let Some(c) = re.captures(e) else {
        return e.to_string();
    };
    let (x, xs) = (&c[2], &c[3]);
    let mut sel = c[7].to_string();
    let mut rest = String::new();
    if c.get(1).is_some() {
        // 括弧で閉じる位置までが select の式
        let mut d = 0;
        let mut cut = sel.len();
        for (i, ch) in sel.char_indices() {
            match ch {
                '(' => d += 1,
                ')' if d == 0 => {
                    cut = i;
                    break;
                }
                ')' => d -= 1,
                _ => {}
            }
        }
        rest = sel[cut + 1..].to_string();
        sel.truncate(cut);
    }
    let mut chain = xs.to_string();
    if let Some(w) = c[4].trim().strip_prefix("where") {
        chain += &format!(".Where({x} => {})", w.trim());
    }
    if let Some(k) = c.get(5) {
        chain += &format!(
            ".{}({x} => {})",
            if c.get(6).is_some() {
                "OrderByDescending"
            } else {
                "OrderBy"
            },
            k.as_str().trim()
        );
    }
    if sel.trim() != x {
        chain += &format!(".Select({x} => {})", sel.trim());
    }
    let start = c.get(0).unwrap().start();
    format!("{}{chain}{rest}", &e[..start])
}

/// グループ内の LINQ(g.Where(..) など、引数つき)は、グループの要素の Vec の別名 __g_g に対して行う
fn galias(e: &str) -> String {
    let mut e = query(e);
    for (g, _) in GROUPS.with(|v| v.borrow().clone()) {
        e = crate::util::rxc(&format!(r"\b{}\.(Where|Select|OrderBy|OrderByDescending|Distinct|Take|Skip|First|Any|All|ToList|ToArray|Sum|Max|Min|Count)\(\s*(\w)", regex::escape(&g))).unwrap()
            .replace_all(&e, format!("__g_{g}.$1($2")).to_string();
    }
    e
}

fn expr(e: &str) -> String {
    let mut e = linq(&galias(e));
    // グループ変数: g.Key → g.0、g.Count() → 要素数、g.Sum()/Max()/Min() → 要素の集計
    for (g, et) in GROUPS.with(|v| v.borrow().clone()) {
        let gq = regex::escape(&g);
        e = crate::util::rxc(&format!(r"\b{gq}\.Key\b"))
            .unwrap()
            .replace_all(&e, format!("{g}.0"))
            .to_string();
        e = crate::util::rxc(&format!(r"\b{gq}\.Count\(\s*\)"))
            .unwrap()
            .replace_all(&e, format!("({g}.1.len() as i32)"))
            .to_string();
        e = crate::util::rxc(&format!(r"\b{gq}\.Sum\(\s*\)"))
            .unwrap()
            .replace_all(&e, format!("{g}.1.iter().copied().sum::<{et}>()"))
            .to_string();
        e = crate::util::rxc(&format!(r"\b{gq}\.Max\(\s*\)"))
            .unwrap()
            .replace_all(
                &e,
                format!(
                    "{g}.1.iter().copied().fold({g}.1[0], |a, b| if b > a {{ b }} else {{ a }})"
                ),
            )
            .to_string();
        e = crate::util::rxc(&format!(r"\b{gq}\.Min\(\s*\)"))
            .unwrap()
            .replace_all(
                &e,
                format!(
                    "{g}.1.iter().copied().fold({g}.1[0], |a, b| if b < a {{ b }} else {{ a }})"
                ),
            )
            .to_string();
    }
    // string.Join("区切り", リスト) → 要素を文字列にしてつなぐ
    e = crate::util::rxc(r#"\b[sS]tring\.Join\(\s*("(?:[^"\\]|\\.)*")\s*,\s*(\w+)\s*\)"#)
        .unwrap()
        .replace_all(
            &e,
            "$2.iter().map(|x| x.to_string()).collect::<Vec<String>>().join($1)",
        )
        .to_string();
    e = e.replace("Console.ReadLine()", "__read_line().unwrap_or_default()");
    // Convert.ToInt32 / ToDouble / ToString(文字列は解析、小数は偶数丸め、それ以外は変換)
    let conv = crate::util::rxc(r"\bConvert\.(ToInt32|ToInt64|ToDouble|ToString)\(((?:[^()]|\([^()]*(?:\([^()]*\))?[^()]*\))*)\)").unwrap();
    for _ in 0..3 {
        e = conv
            .replace_all(&e, |m: &regex::Captures| {
                let a = m[2].trim();
                let is_s = a.starts_with('"') || a.contains("__read_line") || is_str(a);
                let is_f = FLOATS.with(|f| f.borrow().iter().any(|x| x == a))
                    || a.contains('.') && a.chars().all(|c| c.is_ascii_digit() || c == '.');
                match (&m[1], is_s, is_f) {
                    ("ToInt32", true, _) => format!("({a}).trim().parse::<i32>().unwrap()"),
                    ("ToInt64", true, _) => format!("({a}).trim().parse::<i64>().unwrap()"),
                    ("ToDouble", true, _) => format!("({a}).trim().parse::<f64>().unwrap()"),
                    ("ToInt32", false, true) => format!("(({a}).round_ties_even() as i32)"),
                    ("ToInt64", false, true) => format!("(({a}).round_ties_even() as i64)"),
                    ("ToInt32", false, false) => format!("(({a}) as i32)"),
                    ("ToInt64", false, false) => format!("(({a}) as i64)"),
                    ("ToDouble", false, _) => format!("(({a}) as f64)"),
                    _ => format!("({a}).to_string()"),
                }
            })
            .into_owned();
    }
    for (ty_name, rust) in [
        ("int", "i32"),
        ("long", "i64"),
        ("double", "f64"),
        ("float", "f32"),
    ] {
        let r = crate::util::rxc(&format!(
            r"\b{ty_name}\.Parse\(((?:[^()]|\([^()]*(?:\([^()]*\))?[^()]*\))*)\)"
        ))
        .unwrap();
        for _ in 0..3 {
            e = r
                .replace_all(
                    &e,
                    format!("(${{1}}).trim().parse::<{rust}>().unwrap()").as_str(),
                )
                .into_owned();
        }
    }
    for n in VECS.with(|v| v.borrow().clone()) {
        e = e.replace(
            &format!("{n}.Sort()"),
            &format!("{n}.sort_by(|a, b| a.partial_cmp(b).unwrap())"),
        );
        e = e.replace(&format!("{n}.Reverse()"), &format!("{n}.reverse()"));
    }
    for (cn, types) in CTORS.with(|c| c.borrow().clone()) {
        let r = crate::util::rxc(&format!(
            r"\b(?:new\s+{c}|{c}::new)\(([^()]*)\)",
            c = regex::escape(&cn)
        ))
        .unwrap();
        e = r
            .replace_all(&e, |m: &regex::Captures| {
                let args: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let float = types.get(i).is_some_and(|t| t == "f64" || t == "f32");
                        if float && !a.is_empty() && a.chars().all(|c| c.is_ascii_digit()) {
                            format!("{a}.0")
                        } else {
                            a
                        }
                    })
                    .collect();
                format!("{cn}::new({})", args.join(", "))
            })
            .into_owned();
    }
    for v in OWNED.with(|c| c.borrow().clone()) {
        let r = crate::util::rxc(&format!(r"([(,]\s*){}(\s*[,)])", regex::escape(&v))).unwrap();
        for _ in 0..2 {
            e = r
                .replace_all(&e, format!("${{1}}&mut {v}${{2}}").as_str())
                .into_owned();
        }
    }
    for v in CATCHES.with(|c| c.borrow().clone()) {
        e = e.replace(&format!("{v}.Message"), &format!("{v}.clone()"));
    }
    for c in CLASSES.with(|c| c.borrow().clone()) {
        e = e.replace(&format!("new {c}("), &format!("{c}::new("));
    }
    for (fnm, idxs) in REFFNS.with(|r| r.borrow().clone()) {
        let r = crate::util::rxc(&format!(
            r"\b{}\(((?:[^()]|\([^()]*\))*)\)",
            regex::escape(&fnm)
        ))
        .unwrap();
        e = r
            .replace_all(&e, |m: &regex::Captures| {
                let args: Vec<String> = split_args(&m[1])
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        if idxs.contains(&i)
                            && crate::util::rxc(r"^\w+::new\(.*\)$").unwrap().is_match(&a)
                        {
                            format!("&mut {a}")
                        } else {
                            a
                        }
                    })
                    .collect();
                format!("{fnm}({})", args.join(", "))
            })
            .into_owned();
    }
    for n in DICTS.with(|d| d.borrow().clone()) {
        let r = crate::util::rxc(&format!(r"\b{}\[([^\[\]]+)\]", regex::escape(&n))).unwrap();
        e = r
            .replace_all(
                &e,
                format!("{n}.get(&($1)).copied().expect(\"KeyNotFoundException\")").as_str(),
            )
            .into_owned();
        let c = crate::util::rxc(&format!(
            r#"\b{}\.ContainsKey\(([^()]+)\)"#,
            regex::escape(&n)
        ))
        .unwrap();
        e = c
            .replace_all(&e, format!("{n}.contains_key(&($1))").as_str())
            .into_owned();
    }
    let mut e = e
        .replace("Math.PI", "std::f64::consts::PI")
        .replace("double.NaN", "f64::NAN");
    let math =
        crate::util::rxc(r"Math\.(Sqrt|Abs|Floor|Ceiling|Pow|Max|Min|Round|Truncate)\(([^()]*)\)")
            .unwrap();
    for _ in 0..4 {
        let n = math.replace_all(&e, |m: &regex::Captures| {
            let a = split_args(&m[2]);
            match (&m[1], a.len()) {
                ("Sqrt", 1) => format!("(({}) as f64).sqrt()", a[0]),
                ("Floor", 1) => format!("(({}) as f64).floor()", a[0]),
                ("Ceiling", 1) => format!("(({}) as f64).ceil()", a[0]),
                ("Abs", 1) => {
                    let t = a[0].trim();
                    let num = t.trim_start_matches('-');
                    if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit() || c == '.') {
                        let suffix = if num.contains('.') { "_f64" } else { "_i32" };
                        format!("({t}{suffix}).abs()")
                    } else {
                        format!("({t}).abs()")
                    }
                }
                ("Round", 1) => format!("(({}) as f64).round_ties_even()", a[0]),
                ("Truncate", 1) => format!("(({}) as f64).trunc()", a[0]),
                ("Pow", 2) => format!("(({}) as f64).powf(({}) as f64)", a[0], a[1]),
                ("Max", 2) => format!("({}).max({})", a[0], a[1]),
                ("Min", 2) => format!("({}).min({})", a[0], a[1]),
                _ => m[0].to_string(),
            }
        });
        if n == e {
            break;
        }
        e = n.into_owned();
    }
    let e = e.as_str();
    let lc = crate::util::rxc(r"\b(\w+)\.(Length|Count)\b").unwrap();
    let e = lc
        .replace_all(e, |m: &regex::Captures| {
            let n = m[1].to_string();
            let known = VECS.with(|v| v.borrow().contains(&n)) || is_dict(&n) || is_str(&n);
            if known {
                format!("({n}.len() as i32)")
            } else {
                m[0].to_string()
            }
        })
        .into_owned();
    let e = e
        .replace(".ToUpper()", ".to_uppercase()")
        .replace(".ToLower()", ".to_lowercase()")
        .replace(".Trim()", ".trim()")
        .replace(".Contains(", ".contains(")
        .replace(".StartsWith(", ".starts_with(")
        .replace(".EndsWith(", ".ends_with(")
        .replace(".Key ", ".0 ")
        .replace(".Value ", ".1 ");
    let e = crate::util::rxc(r"\.Key\b")
        .unwrap()
        .replace_all(&e, ".0")
        .into_owned();
    let e = crate::util::rxc(r"\.Value\b")
        .unwrap()
        .replace_all(&e, ".1")
        .into_owned();
    let e = crate::util::rxc(r"\b(\w+)\.Length\b")
        .unwrap()
        .replace_all(&e, "($1.len() as i32)")
        .into_owned();
    let e = crate::util::rxc(r"\b(\w+)\.IndexOf\(([^()]*)\)")
        .unwrap()
        .replace_all(&e, "($1.find($2).map(|i| i as i32).unwrap_or(-1))")
        .into_owned();
    let e = crate::util::rxc(r"\b(\w+)\.Substring\(([^(),]+),\s*([^(),]+)\)")
        .unwrap()
        .replace_all(
            &e,
            "$1.get(($2) as usize..(($2) + ($3)) as usize).unwrap_or_default()",
        )
        .into_owned();
    let e = crate::util::rxc(r"\b(\w+)\.Substring\(([^(),]+)\)")
        .unwrap()
        .replace_all(&e, "$1.get(($2) as usize..).unwrap_or_default()")
        .into_owned();
    let e = e.replace(".Replace(", ".replace(");
    let ix = crate::util::rxc(r"\b(\w+)\[([^\[\]]+)\]").unwrap();
    let e = ix.replace_all(&e, "$1[($2) as usize]").into_owned();
    let mut e = e;
    for n in VECS.with(|v| v.borrow().clone()) {
        let r = crate::util::rxc(&format!(r"([(,]\s*){}\s*([,)])", regex::escape(&n))).unwrap();
        for _ in 0..2 {
            e = r
                .replace_all(&e, format!("${{1}}&{n}${{2}}").as_str())
                .into_owned();
        }
    }
    let e = e.as_str();
    let cast = crate::util::rxc(r"\((int|long|double|float)\)\s*(\w+|\([^()]*\))").unwrap();
    let mut s = e.trim().to_string();
    for _ in 0..4 {
        let n = cast.replace_all(&s, |m: &regex::Captures| {
            format!("({} as {})", &m[2], ty(&m[1]).unwrap_or("i64"))
        });
        if n == s {
            break;
        }
        s = n.into_owned();
    }
    floatify(&s)
}

/// 外側の括弧を1組だけ外す(`(f(x))` → `f(x)`)。
fn strip_one_paren(c: &str) -> &str {
    c.strip_prefix('(')
        .and_then(|x| x.strip_suffix(')'))
        .unwrap_or(c)
}

fn split_args(a: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth, mut q) = (Vec::new(), String::new(), 0i32, false);
    for ch in a.chars() {
        match ch {
            '"' => {
                q = !q;
                cur.push(ch)
            }
            '(' | '[' | '{' if !q => {
                depth += 1;
                cur.push(ch)
            }
            ')' | ']' | '}' if !q => {
                depth -= 1;
                cur.push(ch)
            }
            ',' if !q && depth == 0 => out.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// `$"x={x:F2}"` を `("x={:.2}", [x])` に直す。
fn interp(lit: &str) -> Option<(String, Vec<String>)> {
    let body = lit.strip_prefix("$\"")?.strip_suffix('"')?;
    let hole = crate::util::rxc(r"\{([^{}:]+)(?::([A-Za-z])(\d*))?\}").unwrap();
    let mut args = Vec::new();
    let f = hole.replace_all(body, |m: &regex::Captures| {
        args.push(show(&m[1]));
        match (m.get(2).map(|x| x.as_str()), m.get(3).map(|x| x.as_str())) {
            (Some("F") | Some("f"), Some(d)) if !d.is_empty() => format!("{{:.{d}}}"),
            (Some(_), _) => "{}".to_string(),
            _ => "{}".to_string(),
        }
    });
    Some((f.into_owned(), args))
}

/// `"a" + x + "b"` のような文字列連結を書式つきの出力にする(各項は文字列リテラルか単純な式)。
fn concat_call(arg: &str, m: &str) -> Option<String> {
    let (mut parts, mut cur, mut depth, mut q) = (Vec::new(), String::new(), 0i32, false);
    for ch in arg.chars() {
        match ch {
            '"' => {
                q = !q;
                cur.push(ch)
            }
            '(' if !q => {
                depth += 1;
                cur.push(ch)
            }
            ')' if !q => {
                depth -= 1;
                cur.push(ch)
            }
            '+' if !q && depth == 0 => parts.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    parts.push(cur.trim().to_string());
    let mut fmt = String::new();
    let mut args = Vec::new();
    for p in parts {
        if p.len() >= 2 && p.starts_with('"') && p.ends_with('"') && p.matches('"').count() == 2 {
            fmt.push_str(&p[1..p.len() - 1].replace('{', "{{").replace('}', "}}"));
        } else if p.is_empty() || (p.contains('"') && !p.contains('[') && !p.contains('(')) {
            return None;
        } else {
            fmt.push_str("{}");
            args.push(show(&p));
        }
    }
    let tail = if args.is_empty() {
        String::new()
    } else {
        format!(", {}", args.join(", "))
    };
    Some(format!("{m}!(\"{fmt}\"{tail});"))
}

fn write_call(arg: &str, newline: bool) -> Option<String> {
    let m = if newline { "println" } else { "print" };
    let arg = arg.trim();
    if arg.is_empty() {
        return Some(format!("{m}!();"));
    }
    if arg.starts_with("$\"") {
        let (f, a) = interp(arg)?;
        let tail = if a.is_empty() {
            String::new()
        } else {
            format!(", {}", a.join(", "))
        };
        return Some(format!("{m}!(\"{f}\"{tail});"));
    }
    if arg.starts_with('"') && arg.ends_with('"') && arg.matches('"').count() == 2 {
        return Some(format!("{m}!(\"{{}}\", {arg});"));
    }
    if arg.contains('"') {
        return concat_call(arg, m);
    }
    Some(format!("{m}!(\"{{}}\", {});", show(arg)))
}

/// 波括弧の対応から、`start` 行目(`{` を含む行か、次の行が `{`)のブロックの本体行と終了行を返す。
fn block(lines: &[&str], start: usize) -> Option<(Vec<String>, usize)> {
    let mut depth = 0i32;
    let mut opened = false;
    let mut body = Vec::new();
    for (i, l) in lines.iter().enumerate().skip(start) {
        let t = l.trim();
        for ch in t.chars() {
            if ch == '{' {
                depth += 1;
                opened = true;
            } else if ch == '}' {
                depth -= 1;
            }
        }
        if opened && depth == 0 {
            return Some((body, i));
        }
        if opened && i > start || (opened && !t.starts_with('{') && !t.ends_with('{') && t != "{") {
            body.push(t.to_string());
        } else if opened && i == start && !t.ends_with('{') && !t.starts_with('{') {
            body.push(t.to_string());
        }
    }
    None
}

/// インスタンスを持つクラス(Main を含まないもの)を `struct` + `impl` に直し、元のソースから取り除く。
fn extract_classes(src: &str, name: &str, rep: &mut Vec<String>) -> (String, String, Vec<String>) {
    let lines: Vec<&str> = src.lines().collect();
    let class_re =
        crate::util::rxc(r"^(?:public\s+|internal\s+)?class\s+(\w+)(?:\s*:\s*([\w\s,]+?))?\s*\{?$")
            .unwrap();
    let iface_re =
        crate::util::rxc(r"^(?:public\s+|internal\s+)?interface\s+(\w+)\s*\{?$").unwrap();
    let isig_re = crate::util::rxc(r"^(\w+)\s+(\w+)\((.*)\);$").unwrap();
    if lines.iter().any(|l| iface_re.is_match(l.trim())) {
        IFACES.with(|v| v.borrow_mut().clear());
    }
    let mut iface_sigs: Vec<(String, Vec<(String, String, String)>)> = Vec::new();
    for (k, l) in lines.iter().enumerate() {
        if let Some(c) = iface_re.captures(l.trim()) {
            IFACES.with(|v| v.borrow_mut().push(c[1].to_string()));
            let sigs = block(&lines, k)
                .map(|(b, _)| {
                    b.iter()
                        .filter_map(|x| {
                            isig_re
                                .captures(x.trim())
                                .map(|m| (m[2].to_string(), m[3].to_string(), m[1].to_string()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            iface_sigs.push((c[1].to_string(), sigs));
        }
    }
    {
        let mut ref_types: Vec<String> = IFACES.with(|v| v.borrow().clone());
        ref_types.extend(
            lines
                .iter()
                .filter_map(|l| class_re.captures(l.trim()).map(|c| c[1].to_string())),
        );
        let sig = crate::util::rxc(r"static\s+\w+\s+(\w+)\(([^()]*)\)").unwrap();
        let mut fns: Vec<(String, Vec<usize>)> = Vec::new();
        for c in sig.captures_iter(src) {
            let idxs: Vec<usize> = split_args(&c[2])
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.split_whitespace()
                        .next()
                        .is_some_and(|t| ref_types.iter().any(|r| r == t))
                })
                .map(|(i, _)| i)
                .collect();
            if !idxs.is_empty() && &c[1] != "Main" {
                fns.push((c[1].to_string(), idxs));
            }
        }
        // メソッド本体の変換でも extract_classes が呼ばれるので、空で上書きしない
        if !fns.is_empty() {
            REFFNS.with(|r| *r.borrow_mut() = fns);
        }
    }
    let field_re = crate::util::rxc(r"^(?:public\s+|private\s+|internal\s+|protected\s+)?(int|long|double|float|bool|string)\s+(\w+)\s*(?:=\s*(.+))?;$").unwrap();
    let prop_re = crate::util::rxc(r"^(?:public\s+|private\s+|internal\s+)?(int|long|double|float|bool|string)\s+(\w+)\s*\{\s*get;\s*(?:private\s+)?set;\s*\}$").unwrap();
    let mut out_src = String::new();
    let mut rust = String::new();
    let mut names = Vec::new();
    let mut i = 0;
    // 先にクラス名を集める(メソッド本体の `new C(..)` の変換に使う)
    for l in &lines {
        if let Some(c) = class_re.captures(l.trim()) {
            let text = src;
            if !text.contains(&format!("class {} ", &c[1])) && text.contains("static void Main")
                || true
            {
                names.push(c[1].to_string());
            }
        }
    }
    names.retain(|n| {
        // Main を持つクラスと、メソッド変換用の一時クラス(__W)は対象外
        if n.starts_with("__") {
            return false;
        }
        let start = lines
            .iter()
            .position(|l| class_re.captures(l.trim()).is_some_and(|c| &c[1] == n))
            .unwrap_or(0);
        block(&lines, start).is_some_and(|(b, _)| !b.iter().any(|x| x.contains("static void Main")))
    });
    if names.is_empty() {
        return (String::new(), src.to_string(), names);
    }
    CLASSES.with(|c| *c.borrow_mut() = names.clone());
    while i < lines.len() {
        let l = lines[i].trim();
        if let Some(c) = iface_re.captures(l) {
            if let Some((_, end)) = block(&lines, i) {
                let sigs = iface_sigs
                    .iter()
                    .find(|x| x.0 == c[1])
                    .map(|x| x.1.clone())
                    .unwrap_or_default();
                rust.push_str(&format!("trait {} {{\n", &c[1]));
                for (m, params, ret) in &sigs {
                    let ps: Vec<String> = split_args(params)
                        .iter()
                        .filter_map(|p| {
                            let parts: Vec<&str> = p.split_whitespace().collect();
                            (parts.len() == 2)
                                .then(|| ty(parts[0]).map(|t| format!("{}: {t}", parts[1])))
                                .flatten()
                        })
                        .collect();
                    let r = if ret == "void" {
                        String::new()
                    } else {
                        ty(ret)
                            .map(|t| format!(" -> {}", if t == "&str" { "String" } else { t }))
                            .unwrap_or_default()
                    };
                    let sep = if ps.is_empty() {
                        String::new()
                    } else {
                        format!(", {}", ps.join(", "))
                    };
                    let recv = if m.starts_with("Set_") {
                        "&mut self"
                    } else {
                        "&self"
                    };
                    rust.push_str(&format!("fn {m}({recv}{sep}){r};\n"));
                }
                rust.push_str("}\n");
                i = end + 1;
                continue;
            }
        }
        let Some(c) = class_re.captures(l) else {
            out_src.push_str(lines[i]);
            out_src.push('\n');
            i += 1;
            continue;
        };
        let cname = c[1].to_string();
        let bases: Vec<String> = c
            .get(2)
            .map(|m| {
                m.as_str()
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let Some((body, end)) = block(&lines, i) else {
            out_src.push_str(lines[i]);
            out_src.push('\n');
            i += 1;
            continue;
        };
        if !names.contains(&cname) {
            for k in i..=end {
                out_src.push_str(lines[k]);
                out_src.push('\n');
            }
            i = end + 1;
            continue;
        }
        i = end + 1;
        // メンバーを分類する
        let mut fields: Vec<(String, &'static str, Option<String>)> = Vec::new();
        let mut ctor: Option<(String, Vec<String>)> = None;
        let mut methods: Vec<(String, String, String, Vec<String>)> = Vec::new(); // (戻り値の型, 名前, 引数, 本体)
        let bl: Vec<&str> = body.iter().map(|x| x.as_str()).collect();
        let method_re =
            crate::util::rxc(r"^(?:public\s+|private\s+|internal\s+)?(\w+)\s+(\w+)\((.*)\)\s*\{?$")
                .unwrap();
        let ctor_re = crate::util::rxc(&format!(
            r"^(?:public\s+|internal\s+)?{}\((.*)\)\s*\{{?$",
            regex::escape(&cname)
        ))
        .unwrap();
        let mut k = 0;
        while k < bl.len() {
            let t = bl[k].trim();
            if t.is_empty() || t == "{" || t == "}" || t.starts_with("//") {
                k += 1;
                continue;
            }
            if let Some(f) = field_re.captures(t).or_else(|| prop_re.captures(t)) {
                fields.push((
                    f[2].to_string(),
                    ty(&f[1]).unwrap_or("i32"),
                    f.get(3).map(|m| m.as_str().to_string()),
                ));
                k += 1;
                continue;
            }
            if let Some(m) = ctor_re.captures(t) {
                if let Some((b, e)) = block(&bl, k) {
                    ctor = Some((m[1].to_string(), b));
                    k = e + 1;
                    continue;
                }
            }
            if !t.contains("static ") {
                if let Some(m) = method_re.captures(t) {
                    if let Some((b, e)) = block(&bl, k) {
                        methods.push((m[1].to_string(), m[2].to_string(), m[3].to_string(), b));
                        k = e + 1;
                        continue;
                    }
                }
            }
            rep.push(format!(
                "{name}: TODO(cs2rust) クラス {cname} の対応外のメンバー: {t}"
            ));
            k += 1;
        }
        let fnames: Vec<String> = fields.iter().map(|f| f.0.clone()).collect();
        INTS.with(|v| {
            *v.borrow_mut() = fields
                .iter()
                .filter(|x| x.1 == "i32" || x.1 == "i64")
                .map(|x| format!("self.{}", x.0))
                .collect()
        });
        FFLOATS.with(|f| {
            *f.borrow_mut() = fields
                .iter()
                .filter(|x| x.1 == "f64" || x.1 == "f32")
                .map(|x| x.0.clone())
                .collect()
        });
        rust.push_str(&format!("#[derive(Clone, Debug)]\nstruct {cname} {{\n"));
        for (n, t, _) in &fields {
            let t = if *t == "&str" { "String" } else { t };
            rust.push_str(&format!("    {n}: {t},\n"));
        }
        rust.push_str("}\n");
        rust.push_str(&format!("impl {cname} {{\n"));
        // フィールド名を `self.` つきに直す
        let selfify = |text: &str| -> String {
            let mut t = text.replace("this.", "self.");
            for f in &fnames {
                let r = crate::util::rxc(&format!(r"(^|[^\w\.]){}\b", regex::escape(f))).unwrap();
                t = r
                    .replace_all(&t, format!("${{1}}self.{f}").as_str())
                    .into_owned();
            }
            for m in &methods {
                let r =
                    crate::util::rxc(&format!(r"(^|[^\w\.]){}\(", regex::escape(&m.1))).unwrap();
                t = r
                    .replace_all(&t, format!("${{1}}self.{}(", m.1).as_str())
                    .into_owned();
            }
            t
        };
        if let Some((params, cbody)) = &ctor {
            let mut ps = Vec::new();
            let mut ptypes = Vec::new();
            for p in split_args(params) {
                let parts: Vec<&str> = p.split_whitespace().collect();
                if parts.len() == 2 && ty(parts[0]).is_some() {
                    ps.push(format!("{}: {}", parts[1], ty(parts[0]).unwrap()));
                    ptypes.push(ty(parts[0]).unwrap().to_string());
                }
            }
            CTORS.with(|c| c.borrow_mut().push((cname.clone(), ptypes)));
            let inits: Vec<String> = fields
                .iter()
                .map(|(n, t, d)| {
                    let z = match *t {
                        "f64" | "f32" => "0.0".to_string(),
                        "bool" => "false".to_string(),
                        "&str" => "String::new()".to_string(),
                        _ => "0".to_string(),
                    };
                    format!("{n}: {}", d.as_ref().map(|x| expr(x)).unwrap_or(z))
                })
                .collect();
            rust.push_str(&format!(
                "fn new({}) -> {cname} {{\nlet mut self_ = {cname} {{ {} }};\n",
                ps.join(", "),
                inits.join(", ")
            ));
            for b in cbody {
                let b = b.trim();
                if b.is_empty() || b == "{" || b == "}" {
                    continue;
                }
                let b = b.replace("this.", "self_.");
                match crate::util::rxc(r"^(\w+(?:\.\w+)?)\s*=\s*(.+);$")
                    .unwrap()
                    .captures(&b)
                {
                    Some(m) => {
                        let lhs = if m[1].contains('.') {
                            m[1].to_string()
                        } else {
                            format!("self_.{}", &m[1])
                        };
                        let fname = lhs.rsplit('.').next().unwrap_or("");
                        let is_str = fields.iter().any(|f| f.0 == fname && f.1 == "&str");
                        let rhs = if is_str && !m[2].trim().starts_with('"') {
                            format!("{}.to_string()", expr(&m[2]))
                        } else if is_str {
                            format!("{}.to_string()", expr(&m[2]))
                        } else {
                            expr(&m[2])
                        };
                        rust.push_str(&format!("{lhs} = {rhs};\n"));
                    }
                    None => rep.push(format!(
                        "{name}: TODO(cs2rust) コンストラクターの対応外の文: {b}"
                    )),
                }
            }
            rust.push_str("self_\n}\n");
        } else {
            let inits: Vec<String> = fields
                .iter()
                .map(|(n, t, d)| {
                    let z = match *t {
                        "f64" | "f32" => "0.0",
                        "bool" => "false",
                        "&str" => "String::new()",
                        _ => "0",
                    };
                    format!(
                        "{n}: {}",
                        d.as_ref().map(|x| expr(x)).unwrap_or_else(|| z.to_string())
                    )
                })
                .collect();
            rust.push_str(&format!(
                "fn new() -> {cname} {{\n{cname} {{ {} }}\n}}\n",
                inits.join(", ")
            ));
        }
        for (ret, mname, params, mbody) in &methods {
            let text = selfify(&mbody.join("\n"));
            let mutating = crate::util::rxc(r"self\.\w+\s*(\+\+|--|[+\-*/%]?=)[^=]")
                .unwrap()
                .is_match(&text);
            let wrapper = format!(
                "class __W\n{{\n    static {ret} {mname}({params})\n    {{\n{text}\n    }}\n}}\n"
            );
            let mut sub = Vec::new();
            let conv = convert(&wrapper, name, &mut sub);
            rep.extend(sub);
            let code = conv.first().map(|x| x.1.clone()).unwrap_or_default();
            let code = code
                .lines()
                .filter(|l| !l.starts_with("#![allow"))
                .collect::<Vec<_>>()
                .join("\n");
            let selfp = if mutating { "&mut self" } else { "&self" };
            let code = code.replacen(
                &format!("fn {mname}("),
                &format!(
                    "fn {mname}({selfp}{}",
                    if params.trim().is_empty() { "" } else { ", " }
                ),
                1,
            );
            rust.push_str(&code);
            rust.push('\n');
        }
        rust.push_str("}\n");
        for b in &bases {
            let Some((_, sigs)) = iface_sigs.iter().find(|x| &x.0 == b) else {
                rep.push(format!(
                    "{name}: TODO(cs2rust) クラス {cname} の継承 {b}(クラスの継承は未対応)"
                ));
                continue;
            };
            rust.push_str(&format!("impl {b} for {cname} {{\n"));
            for (m, params, ret) in sigs {
                let mut ps = Vec::new();
                let mut an = Vec::new();
                for (k, p) in split_args(params).iter().enumerate() {
                    let parts: Vec<&str> = p.split_whitespace().collect();
                    if let Some(t) = parts.first().and_then(|t| ty(t)) {
                        ps.push(format!("p{k}: {t}"));
                        an.push(format!("p{k}"));
                    }
                }
                let r = if ret == "void" {
                    String::new()
                } else {
                    ty(ret)
                        .map(|t| format!(" -> {}", if t == "&str" { "String" } else { t }))
                        .unwrap_or_default()
                };
                let sep = if ps.is_empty() {
                    String::new()
                } else {
                    format!(", {}", ps.join(", "))
                };
                let args = if an.is_empty() {
                    String::new()
                } else {
                    format!(", {}", an.join(", "))
                };
                let recv = if m.starts_with("Set_") {
                    "&mut self"
                } else {
                    "&self"
                };
                rust.push_str(&format!(
                    "fn {m}({recv}{sep}){r} {{ {cname}::{m}(self{args}) }}\n"
                ));
            }
            rust.push_str("}\n");
        }
    }
    FFLOATS.with(|f| f.borrow_mut().clear());
    INTS.with(|v| v.borrow_mut().clear());
    (rust, out_src, names)
}

/// 1行にまとめたメソッド・コンストラクター `public void Add(int d) { N += d; }` を複数行に開く。
fn expand_one_line_members(src: &str) -> String {
    let re = crate::util::rxc(r"^(\s*(?:(?:public|private|internal|protected|static)\s+)*(?:\w+\s+)?\w+\([^()]*\))\s*\{\s*(.+?)\s*\}\s*$").unwrap();
    let mut out = String::new();
    for line in src.lines() {
        if let Some(c) = re.captures(line) {
            let head = c[1].trim_start();
            let kw = head
                .split(|ch: char| ch == '(' || ch.is_whitespace())
                .next()
                .unwrap_or("");
            let body = &c[2];
            if !body.contains('{')
                && !body.contains('}')
                && !matches!(kw, "if" | "while" | "for" | "foreach" | "switch" | "catch")
            {
                out.push_str(&format!("{}\n{{\n", &c[1]));
                for st in split_args_semi(body) {
                    out.push_str(&format!("{st};\n"));
                }
                out.push_str("}\n");
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn split_args_semi(body: &str) -> Vec<String> {
    crate::js2rust::split_args(body, ';')
        .into_iter()
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect()
}

/// 基底クラス型の変数・引数・リスト(`Shape x`・`List<Shape>`)が使われているとき、基底クラスの `virtual` メソッドから
/// インターフェース `IShape` を作り、基底クラスと派生クラスにそれを実装させ、型の使用箇所を `IShape` に置き換える。
/// (継承は別に平坦化されているので、ここでは平坦化後のソース `flat` を書き換える。)
fn interfaceize_bases(pre: &str, flat: &str) -> String {
    let derived = crate::util::rxc(
        r"(?m)^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+(\w+)\s*:\s*(\w+)\s*\{?\s*$",
    )
    .unwrap();
    let virt =
        crate::util::rxc(r"(?m)^\s*public\s+(?:virtual|abstract)\s+(\w+)\s+(\w+)\(([^()]*)\)")
            .unwrap();
    let mut out = flat.to_string();
    let mut bases: Vec<String> = derived
        .captures_iter(pre)
        .map(|c| c[2].to_string())
        .collect();
    bases.sort();
    bases.dedup();
    for b in bases {
        // 基底クラスの本体(次の `class` の手前まで)から virtual のシグネチャを集める
        let Some(start) = crate::util::rxc(&format!(
            r"(?m)^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+{}\b",
            regex::escape(&b)
        ))
        .unwrap()
        .find(pre)
        .map(|m| m.start()) else {
            continue;
        };
        let body_end =
            crate::util::rxc(r"(?m)^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+\w+")
                .unwrap()
                .find_at(pre, start + 6)
                .map(|m| m.start())
                .unwrap_or(pre.len());
        let sigs: Vec<String> = virt
            .captures_iter(&pre[start..body_end])
            .map(|c| format!("    {} {}({});", &c[1], &c[2], &c[3]))
            .collect();
        let used = crate::util::rxc(&format!(r"(?m)List<{b}>|\(\s*{b}\s+\w+|,\s*{b}\s+\w+|^\s*{b}\s+\w+\s*=|foreach\s*\(\s*{b}\s+|^\s*(?:(?:public|private|internal)\s+)?static\s+{b}\s+\w+\s*\(", b = regex::escape(&b))).unwrap();
        if sigs.is_empty() || !used.is_match(&out) {
            continue;
        }
        let iname = format!("I{b}");
        // 基底クラスの公開フィールドは、トレイトに出せないのでゲッターのメソッド(`Get_X`)にする
        let fld =
            crate::util::rxc(r"(?m)^\s*public\s+(int|long|double|float|bool|string)\s+(\w+)\s*;")
                .unwrap();
        let fields: Vec<(String, String)> = fld
            .captures_iter(&pre[start..body_end])
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect();
        let mut sigs = sigs;
        for (ft, fnm) in &fields {
            sigs.push(format!("    {ft} Get_{fnm}();"));
            sigs.push(format!("    void Set_{fnm}({ft} v);"));
        }
        let mut family: Vec<String> = derived
            .captures_iter(pre)
            .filter(|c| c[2] == b)
            .map(|c| c[1].to_string())
            .collect();
        family.push(b.clone());
        for cn in &family {
            let head = crate::util::rxc(&format!(r"(?m)^(\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+{})([ \t]*\{{?)[ \t]*$", regex::escape(cn))).unwrap();
            out = head
                .replace(&out, format!("${{1}} : {iname}${{2}}").as_str())
                .into_owned();
        }
        out = crate::util::rxc(&format!(r"\bList<{}>", regex::escape(&b)))
            .unwrap()
            .replace_all(&out, format!("List<{iname}>").as_str())
            .into_owned();
        out = crate::util::rxc(&format!(
            r"(\(\s*|,\s*|foreach\s*\(\s*|(?m)^\s*){}(\s+\w+)",
            regex::escape(&b)
        ))
        .unwrap()
        .replace_all(&out, format!("${{1}}{iname}${{2}}").as_str())
        .into_owned();
        for cn in &family {
            let head = crate::util::rxc(&format!(
                r"(?m)^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+{}\b[^\n]*\n",
                regex::escape(cn)
            ))
            .unwrap();
            if let Some(m) = head.find(&out) {
                if m.as_str().contains('{') {
                    let at = m.end() - 1;
                    let getters: String = fields.iter().map(|(ft, fnm)| format!("\n    public {ft} Get_{fnm}()\n    {{\n        return {fnm};\n    }}\n    public void Set_{fnm}({ft} v)\n    {{\n        {fnm} = v;\n    }}")).collect();
                    out.insert_str(at, &getters);
                    continue;
                }
                let rest = &out[m.end()..];
                if let Some(off) = rest.find('{') {
                    if rest[..off].trim().is_empty() {
                        let at = m.end() + off + 1;
                        let getters: String = fields.iter().map(|(ft, fnm)| format!("\n    public {ft} Get_{fnm}()\n    {{\n        return {fnm};\n    }}\n    public void Set_{fnm}({ft} v)\n    {{\n        {fnm} = v;\n    }}")).collect();
                        out.insert_str(at, &getters);
                    }
                }
            }
        }
        if !fields.is_empty() {
            let lists: Vec<String> =
                crate::util::rxc(&format!(r"List<{}>\s+(\w+)\b", regex::escape(&iname)))
                    .unwrap()
                    .captures_iter(&out)
                    .map(|c| c[1].to_string())
                    .collect();
            for l in lists {
                for (ft, fnm) in &fields {
                    out = crate::util::rxc(&format!(
                        r"\b{}\[([^\[\]]+)\]\.{}(\+\+|--)\s*;",
                        regex::escape(&l),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, |m: &regex::Captures| {
                        format!(
                            "{ft} __v = {l}[{}].Get_{fnm}() {} 1;\n        {l}[{}].Set_{fnm}(__v);",
                            &m[1],
                            if &m[2] == "++" { "+" } else { "-" },
                            &m[1]
                        )
                    })
                    .into_owned();
                    out = crate::util::rxc(&format!(r"\b{}\[([^\[\]]+)\]\.{}\s*([+\-*/%])=\s*([^;]+);", regex::escape(&l), regex::escape(fnm))).unwrap().replace_all(&out, format!("{ft} __v = {l}[$1].Get_{fnm}() $2 ($3);\n        {l}[$1].Set_{fnm}(__v);").as_str()).into_owned();
                    out = crate::util::rxc(&format!(
                        r"\b{}\[([^\[\]]+)\]\.{}\s*=\s*([^=;][^;]*);",
                        regex::escape(&l),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, format!("{l}[$1].Set_{fnm}($2);").as_str())
                    .into_owned();
                    out = crate::util::rxc(&format!(
                        r"\b{}\[([^\[\]]+)\]\.{}\b(\s*[^=\s(;,)\]]|\s*[;,)\]]|\s*==)",
                        regex::escape(&l),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, format!("{l}[$1].Get_{fnm}()$2").as_str())
                    .into_owned();
                }
            }
            let vars: Vec<String> =
                crate::util::rxc(&format!(r"\b{}\s+(\w+)\b", regex::escape(&iname)))
                    .unwrap()
                    .captures_iter(&out)
                    .map(|c| c[1].to_string())
                    .collect();
            for v in vars {
                for (_, fnm) in &fields {
                    out = crate::util::rxc(&format!(
                        r"\b{}\.{}(\+\+|--)\s*;",
                        regex::escape(&v),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, |m: &regex::Captures| {
                        format!(
                            "{v}.Set_{fnm}({v}.Get_{fnm}() {} 1);",
                            if &m[1] == "++" { "+" } else { "-" }
                        )
                    })
                    .into_owned();
                    out = crate::util::rxc(&format!(
                        r"\b{}\.{}\s*([+\-*/%])=\s*([^;]+);",
                        regex::escape(&v),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(
                        &out,
                        format!("{v}.Set_{fnm}({v}.Get_{fnm}() $1 ($2));").as_str(),
                    )
                    .into_owned();
                    out = crate::util::rxc(&format!(
                        r"\b{}\.{}\s*=\s*([^=;][^;]*);",
                        regex::escape(&v),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, format!("{v}.Set_{fnm}($1);").as_str())
                    .into_owned();
                    out = crate::util::rxc(&format!(
                        r"\b{}\.{}\b",
                        regex::escape(&v),
                        regex::escape(fnm)
                    ))
                    .unwrap()
                    .replace_all(&out, format!("{v}.Get_{fnm}()").as_str())
                    .into_owned();
                }
            }
        }
        out = crate::util::rxc(&format!(
            r"(?m)^(\s*(?:(?:public|private|internal)\s+)?static\s+){}(\s+\w+\s*\()",
            regex::escape(&b)
        ))
        .unwrap()
        .replace_all(&out, format!("${{1}}{iname}${{2}}").as_str())
        .into_owned();
        out = format!("{out}\ninterface {iname} {{\n{}\n}}\n", sigs.join("\n"));
    }
    out
}

/// 継承(`class D : B`)を、基底クラスのメンバーを派生クラスへ写して平らにする(`virtual`/`override` は外す)。
/// 型を基底として扱う多態(`Animal a = new Dog()`)には対応しない。
fn flatten_inheritance(src: &str) -> String {
    let head = crate::util::rxc(
        r"^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+(\w+)\s*:\s*(\w+)\s*\{?\s*$",
    )
    .unwrap();
    let plain =
        crate::util::rxc(r"^\s*(?:public\s+|internal\s+)?(?:abstract\s+)?class\s+(\w+)\s*\{?\s*$")
            .unwrap();
    let lines: Vec<&str> = src.lines().collect();
    // クラスごとの本体(波括弧の内側の行)を集める
    let mut bodies: Vec<(String, Option<String>, usize, usize)> = Vec::new(); // 名前, 基底, 本体の開始行, 終了行(含まない)
    let mut i = 0;
    while i < lines.len() {
        let (n, b) = if let Some(c) = head.captures(lines[i]) {
            (c[1].to_string(), Some(c[2].to_string()))
        } else if let Some(c) = plain.captures(lines[i]) {
            (c[1].to_string(), None)
        } else {
            i += 1;
            continue;
        };
        let mut depth = lines[i].matches('{').count() as i32 - lines[i].matches('}').count() as i32;
        let mut j = i + 1;
        if depth == 0 && j < lines.len() && lines[j].trim() == "{" {
            depth = 1;
            j += 1;
        }
        let start = j;
        while j < lines.len() && depth > 0 {
            depth += lines[j].matches('{').count() as i32 - lines[j].matches('}').count() as i32;
            if depth > 0 {
                j += 1;
            }
        }
        bodies.push((n, b, start, j));
        i = j + 1;
    }
    if !bodies.iter().any(|b| b.1.is_some()) {
        return src.to_string();
    }
    let ctor_re = |c: &str| {
        crate::util::rxc(&format!(r"^\s*(?:public\s+|protected\s+)?{c}\s*\(([^)]*)\)\s*(?::\s*base\(([^)]*)\))?\s*(?:\{{.*\}})?\s*\{{?\s*$")).unwrap()
    };
    let meth = crate::util::rxc(r"^\s*(?:public\s+|protected\s+|internal\s+)?(?:virtual\s+|override\s+)?[\w<>\[\],]+\s+(\w+)\s*\(").unwrap();
    // 本体を「メンバー(複数行のかたまり)」に分ける
    let members = |s: usize, e: usize| -> Vec<Vec<String>> {
        let mut out: Vec<Vec<String>> = Vec::new();
        let mut cur: Vec<String> = Vec::new();
        let mut d = 0i32;
        for l in &lines[s..e] {
            if l.trim().is_empty() {
                continue;
            }
            cur.push(l.to_string());
            d += l.matches('{').count() as i32 - l.matches('}').count() as i32;
            if d == 0 {
                let next_open = lines[s..e]
                    .iter()
                    .skip_while(|x| !std::ptr::eq(*x, l))
                    .nth(1)
                    .is_some_and(|x| x.trim() == "{");
                if !next_open {
                    out.push(std::mem::take(&mut cur));
                }
            }
        }
        out
    };
    let by_name = |n: &str| bodies.iter().find(|b| b.0 == n).cloned();
    let mut repl: Vec<(usize, usize, Vec<String>)> = Vec::new();
    for (name, base, s, e) in &bodies {
        let Some(base) = base else { continue };
        let Some(b) = by_name(base) else { continue };
        let own = members(*s, *e);
        let own_methods: Vec<String> = own
            .iter()
            .filter_map(|m| meth.captures(&m[0]).map(|c| c[1].to_string()))
            .collect();
        let base_members = members(b.2, b.3);
        let mut out: Vec<String> = Vec::new();
        for m in &base_members {
            let first = &m[0];
            if ctor_re(base).is_match(first) {
                continue;
            }
            if let Some(c) = meth.captures(first) {
                if own_methods.contains(&c[1].to_string()) {
                    let n = c[1].to_string();
                    if own
                        .iter()
                        .any(|om| om.iter().any(|l| l.contains(&format!("base.{n}("))))
                    {
                        for (k, l) in m.iter().enumerate() {
                            out.push(if k == 0 {
                                l.replacen(&format!("{n}("), &format!("base_{n}("), 1)
                            } else {
                                l.clone()
                            });
                        }
                    }
                    continue;
                }
            }
            out.extend(m.iter().cloned());
        }
        for m in &own {
            if let Some(c) = ctor_re(name).captures(&m[0]) {
                let args = c.get(2).map(|a| split_top(a.as_str())).unwrap_or_default();
                let sig = crate::util::rxc(r"^(\s*(?:public\s+|protected\s+)?\w+\s*\([^)]*\))")
                    .unwrap()
                    .captures(&m[0])
                    .map(|x| x[1].to_string())
                    .unwrap_or_default();
                // 本体(自分のコンストラクターの波括弧の内側)
                let mut inner: Vec<String> = Vec::new();
                if let Some(one) = crate::util::rxc(r"\{(.*)\}\s*$")
                    .unwrap()
                    .captures(&m[0])
                    .filter(|_| m.len() == 1)
                {
                    if !one[1].trim().is_empty() {
                        inner.push(one[1].trim().to_string());
                    }
                } else {
                    let body: Vec<&String> = m.iter().skip(1).collect();
                    let body: Vec<&String> = body.into_iter().filter(|l| l.trim() != "{").collect();
                    let n = body.len().saturating_sub(1);
                    inner.extend(body.into_iter().take(n).cloned());
                }
                out.push(sig);
                out.push("{".to_string());
                if let Some(bc) = base_members
                    .iter()
                    .find(|bm| ctor_re(base).is_match(&bm[0]))
                {
                    let bp = ctor_re(base)
                        .captures(&bc[0])
                        .map(|x| split_top(&x[1]))
                        .unwrap_or_default();
                    let bbody: Vec<&String> =
                        bc.iter().skip(1).filter(|l| l.trim() != "{").collect();
                    let n = bbody.len().saturating_sub(1);
                    for bl in bbody.into_iter().take(n) {
                        let mut line = bl.to_string();
                        for (k, p) in bp.iter().enumerate() {
                            let pname = p.split_whitespace().last().unwrap_or("");
                            if let Some(a) = args.get(k) {
                                line = crate::util::rxc(&format!(r"\b{}\b", regex::escape(pname)))
                                    .unwrap()
                                    .replace_all(&line, a.as_str())
                                    .into_owned();
                            }
                        }
                        out.push(line);
                    }
                }
                out.extend(inner);
                out.push("}".to_string());
            } else {
                out.extend(m.iter().map(|l| {
                    crate::util::rxc(r"\bbase\.(\w+)\(")
                        .unwrap()
                        .replace_all(l, "base_${1}(")
                        .into_owned()
                }));
            }
        }
        let out = out
            .into_iter()
            .map(|l| l.replace("virtual ", "").replace("override ", ""))
            .collect();
        repl.push((*s, *e, out));
    }
    let mut result: Vec<String> = Vec::new();
    let mut k = 0;
    while k < lines.len() {
        if let Some((_, e, body)) = repl.iter().find(|r| r.0 == k) {
            result.extend(body.iter().cloned());
            k = *e;
            continue;
        }
        let l = lines[k];
        result.push(match head.captures(l) {
            Some(c) if bodies.iter().any(|b| b.0 == c[2]) => l
                .replacen(&format!(": {}", &c[2]), "", 1)
                .replacen(&format!(":{}", &c[2]), "", 1),
            Some(_) => l.to_string(),
            None => l.replace("virtual ", "").replace("override ", ""),
        });
        k += 1;
    }
    result.join("\n") + "\n"
}

fn split_top(s: &str) -> Vec<String> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    s.split(',').map(|x| x.trim().to_string()).collect()
}
/// 文字列の連結(`"a" + x + "b"`)や文字列リテラルを、`String` を作る式にする。
fn string_expr(r: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    let (mut cur, mut q, mut depth) = (String::new(), false, 0i32);
    for ch in r.chars() {
        match ch {
            '"' => {
                q = !q;
                cur.push(ch);
            }
            '(' if !q => {
                depth += 1;
                cur.push(ch);
            }
            ')' if !q => {
                depth -= 1;
                cur.push(ch);
            }
            '+' if !q && depth == 0 => parts.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    parts.push(cur.trim().to_string());
    if parts.len() == 1 {
        let e = expr(&parts[0]);
        return if parts[0].starts_with('"') {
            format!("{e}.to_string()")
        } else {
            e
        };
    }
    let fmt = vec!["{}"; parts.len()].join("");
    format!(
        "format!(\"{fmt}\", {})",
        parts.iter().map(|p| expr(p)).collect::<Vec<_>>().join(", ")
    )
}
/// K&R 形式の `} else {`・`} else if (c) {` を、`}` と `else` を別の行にした形へ直す(変換器は `else` を単独の行として扱う)。
fn split_k_and_r_else(src: &str) -> String {
    let re = crate::util::rxc(r"^(\s*)\}\s*(else(?:\s+if\s*\(.*\))?)\s*\{\s*$").unwrap();
    let mut out = String::new();
    for l in src.lines() {
        if let Some(c) = re.captures(l) {
            out.push_str(&format!("{0}}}\n{0}{1}\n{0}{{\n", &c[1], &c[2]));
        } else {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    SRC.with(|s| *s.borrow_mut() = src.to_string());
    GROUPS.with(|v| v.borrow_mut().clear());
    GVARS.with(|v| v.borrow_mut().clear());
    let method = crate::util::rxc(
        r"^(?:public\s+|private\s+|internal\s+)?static\s+(\w+)\s+(\w+)\((.*)\)\s*(\{)?$",
    )
    .unwrap();
    let pre = expand_one_line_members(&crate::js2rust::expand_one_line_if_only(
        &split_k_and_r_else(src),
    ));
    let expanded = expand_one_line_members(&flatten_inheritance(&pre));
    let expanded = interfaceize_bases(&pre, &expanded);
    if std::env::var("PL2PL_DEBUG_FLAT").is_ok() {
        eprintln!("--- pre ---\n{pre}\n--- flat ---\n{expanded}");
    }
    let (class_rust, src, class_names) = extract_classes(&expanded, name, rep);
    let src = src.as_str();
    let mut decl_names = class_names.clone();
    decl_names.extend(IFACES.with(|v| v.borrow().clone()));
    let class_alt = if decl_names.is_empty() {
        String::new()
    } else {
        format!("|{}", decl_names.join("|"))
    };
    let decl = crate::util::rxc(&format!(
        r"^(int|long|double|float|bool|string|var{class_alt})\s+(\w+)\s*(?:=\s*(.+))?;$"
    ))
    .unwrap();
    let for3 = crate::util::rxc(
        r"^for\s*\(\s*(?:int|long)\s+(\w+)\s*=\s*(.+?);\s*(.+?);\s*(\w+)(\+\+|--)\s*\)\s*(\{)?$",
    )
    .unwrap();
    let wr = crate::util::rxc(r"^Console\.(WriteLine|Write)\((.*)\);$").unwrap();
    let assign = crate::util::rxc(r"^([\w\.]+)\s*([+\-*/%]?=)\s*(.+);$").unwrap();
    let incr = crate::util::rxc(r"^([\w\.]+)(\+\+|--);$").unwrap();
    BOOLFNS.with(|f| {
        let mut f = f.borrow_mut();
        f.clear();
        let r = crate::util::rxc(r"static\s+bool\s+(\w+)\s*\(").unwrap();
        for c in r.captures_iter(src) {
            f.push(c[1].to_string());
        }
    });
    let mut out =
        String::from("#![allow(unused_mut, unused_variables, unused_parens, dead_code)]\n");
    out.push_str(&class_rust);
    // 開き括弧を待っている見出し(Allman 形式の `{` 単独行用)と、閉じるときの後処理の積み上げ
    let mut pending: Option<(String, String)> = None; // (出力する見出し, 閉じるときの後処理)
    let mut stack: Vec<String> = Vec::new();
    // switch の状態: (switch のブロックの深さ, 待機中の case パターン, アームを開いているか, default があるか)
    let mut sw: Vec<(usize, Vec<String>, bool, bool)> = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let l = raw.trim();
        let todo = |rep: &mut Vec<String>, out: &mut String, why: &str| {
            rep.push(format!("{name}:{}: TODO(cs2rust) {why}: {l}", i + 1));
            out.push_str(&format!("// TODO(cs2rust) {why}: {l}\n"));
        };
        if l.is_empty() || l.starts_with("using ") {
            continue;
        }
        if l.starts_with("//") {
            out.push_str(&format!("{l}\n"));
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^throw\s+new\s+\w+\((.*)\);$")
            .unwrap()
            .captures(l)
        {
            let a = c[1].trim();
            out.push_str(&if a.is_empty() {
                "panic!(\"error\");\n".to_string()
            } else {
                format!("panic!(\"{{}}\", {});\n", expr(a))
            });
            continue;
        }
        if l == "try" || l == "try {" {
            let mut depth = 0i32;
            let mut risky = false;
            for later in src.lines().skip(i) {
                let t = later.trim();
                depth += t.matches('{').count() as i32 - t.matches('}').count() as i32;
                if t.starts_with("return") || t == "break;" || t == "continue;" {
                    risky = true;
                }
                if depth <= 0 && t.contains('}') {
                    break;
                }
            }
            if risky {
                todo(rep, &mut out, "try の中の return・break・continue");
                continue;
            }
            let h = "let __r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n"
                .to_string();
            if l == "try {" {
                out.push_str(&h);
                stack.push("\u{1}try".to_string());
            } else {
                pending = Some((h, "\u{1}try".to_string()));
            }
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^(\})?\s*finally\s*(\{)?$")
            .unwrap()
            .captures(l)
        {
            let had_close = c.get(1).is_some();
            let after_catch = if had_close {
                stack.last().is_some_and(|x| x == "\u{1}catch")
            } else {
                !TRY_OPEN.with(|t| *t.borrow())
            };
            if after_catch {
                if had_close {
                    stack.pop();
                    out.push_str("}\n");
                }
                if c.get(2).is_some() {
                    out.push_str("{\n");
                    stack.push(String::new());
                } else {
                    pending = Some(("{\n".to_string(), String::new()));
                }
            } else {
                todo(rep, &mut out, "catch の無い try-finally");
                if had_close {
                    stack.pop();
                    out.push_str("}));\n");
                }
            }
            continue;
        }
        if let Some(c) =
            crate::util::rxc(r"^(\})?\s*catch\s*(?:\(\s*\w+(?:\s+(\w+))?\s*\))?\s*(\{)?$")
                .unwrap()
                .captures(l)
        {
            let had_close = c.get(1).is_some();
            if had_close {
                stack.pop();
                out.push_str("}));\n");
            }
            if had_close || TRY_OPEN.with(|t| std::mem::replace(&mut *t.borrow_mut(), false)) {
                out.push_str("if let Err(__p) = __r {\n");
                if let Some(v) = c.get(2).map(|m| m.as_str().to_string()) {
                    out.push_str(&format!("let {v} = __msg(__p);\n"));
                    CATCHES.with(|x| x.borrow_mut().push(v));
                }
                if c.get(3).is_some() {
                    stack.push("\u{1}catch".to_string());
                } else {
                    pending = Some((String::new(), "\u{1}catch".to_string()));
                }
                continue;
            }
        }
        if let Some(st) = sw.last_mut() {
            if stack.len() == st.0 {
                let close_arm = |st: &mut (usize, Vec<String>, bool, bool), out: &mut String| {
                    if st.2 {
                        out.push_str("}\n");
                        st.2 = false;
                    }
                    st.1.clear();
                };
                if let Some(v) = l.strip_prefix("case ").and_then(|x| x.strip_suffix(':')) {
                    if st.2 {
                        close_arm(st, &mut out);
                    }
                    st.1.push(expr(v));
                    continue;
                }
                if l == "default:" {
                    if st.2 {
                        close_arm(st, &mut out);
                    }
                    st.1.push("_".to_string());
                    st.3 = true;
                    continue;
                }
                if l == "break;" {
                    close_arm(st, &mut out);
                    continue;
                }
                if !st.1.is_empty() && !st.2 && l != "{" && l != "}" {
                    out.push_str(&format!("{} => {{\n", st.1.join(" | ")));
                    st.2 = true;
                }
            }
        }
        let open_here = l.ends_with('{');
        let head = l.trim_end_matches('{').trim();
        if l == "{" {
            if let Some((h, post)) = pending.take() {
                out.push_str(&h);
                if post == "\u{1}switch" {
                    sw.push((stack.len() + 1, Vec::new(), false, false));
                }
                stack.push(post);
            } else {
                stack.push("\u{1}skip".to_string());
            }
            continue;
        }
        if let Some(c) = crate::util::rxc(r"^\}\s*while\s*\((.*)\)\s*;$")
            .unwrap()
            .captures(l)
        {
            if stack.pop().is_some() {
                out.push_str(&format!("if !({}) {{ break; }}\n}}\n", expr(&c[1])));
            }
            continue;
        }
        if l == "}" {
            match stack.pop() {
                Some(p) if p == "\u{1}skip" => {}
                Some(p) if p == "\u{1}try" => {
                    out.push_str("}));\n");
                    TRY_OPEN.with(|t| *t.borrow_mut() = true);
                }
                Some(p) if p == "\u{2}loop" => {
                    out.push_str("}\n");
                }
                Some(p) if p == "\u{1}catch" => {
                    out.push_str("}\n");
                }
                Some(p) if p == "\u{1}switch" => {
                    if let Some(st) = sw.pop() {
                        if st.2 {
                            out.push_str("}\n");
                        }
                        if !st.3 {
                            out.push_str("_ => {}\n");
                        }
                    }
                    out.push_str("}\n");
                }
                Some(p) => {
                    out.push_str(&p);
                    out.push_str("}\n");
                }
                None => {}
            }
            continue;
        }
        // 見出し(メソッド・for・if・while・else・class・namespace)
        let mut header: Option<(String, String)> = None;
        if head.starts_with("class ") || head.starts_with("static class ") || head.starts_with("public class ") || head.starts_with("namespace ") {
            header = Some((String::new(), "\u{1}skip".to_string()));
        } else if let Some(c) = method.captures(l) {
            let mut params = Vec::new();
            let mut ok = true;
            FLOATS.with(|f| f.borrow_mut().clear());
            VECS.with(|v| v.borrow_mut().clear());
            BOOLS.with(|b| b.borrow_mut().clear());
            STRS.with(|v| v.borrow_mut().clear());
            INTS.with(|v| {
                let mut v = v.borrow_mut();
                v.retain(|x| x.starts_with("self."));
            });
            DICTS.with(|d| d.borrow_mut().clear());
            OWNED.with(|d| d.borrow_mut().clear());
            for p in split_args(&c[3]) {
                let parts: Vec<&str> = p.split_whitespace().collect();
                if parts.len() == 2 && elem_ty(parts[0]).is_some() && !parts[0].eq_ignore_ascii_case("string[]") {
                    note_vec(parts[1]);
                    params.push(format!("{}: &[{}]", parts[1], elem_ty(parts[0]).unwrap()));
                } else if parts.len() == 2 && ty(parts[0]).is_some() {
                    if matches!(parts[0], "double" | "float") {
                        note_float(parts[1]);
                    }
                    if parts[0] == "bool" {
                        note_bool(parts[1]);
                    }
                    if matches!(parts[0], "int" | "long") {
                        note_int(parts[1]);
                    }
                    if parts[0] == "string" {
                        STRS.with(|v| v.borrow_mut().push(parts[1].to_string()));
                    }
                    params.push(format!("{}: {}", parts[1], ty(parts[0]).unwrap()));
                } else if parts.len() == 2 && IFACES.with(|k| k.borrow().iter().any(|n| n == parts[0])) {
                    params.push(format!("{}: &dyn {}", parts[1], parts[0]));
                } else if parts.len() == 2 && CLASSES.with(|k| k.borrow().iter().any(|n| n == parts[0])) {
                    params.push(format!("{}: &mut {}", parts[1], parts[0]));
                } else if &c[2] != "Main" {
                    ok = false;
                }
            }
            let ret = if &c[1] == "void" {
                Some(String::new())
            } else if IFACES.with(|k| k.borrow().iter().any(|n| n == &c[1])) {
                Some(format!(" -> Box<dyn {}>", &c[1]))
            } else if CLASSES.with(|k| k.borrow().iter().any(|n| n == &c[1])) {
                Some(format!(" -> {}", &c[1]))
            } else {
                ty(&c[1]).map(|t| format!(" -> {}", if t == "&str" { "String" } else { t }))
            };
            match (ok, ret) {
                (true, Some(r)) if &c[2] == "Main" => {
                    let args_name = crate::util::rxc(r"string\[\]\s+(\w+)").unwrap().captures(&c[3]).map(|m| m[1].to_string());
                    let prelude = args_name.map(|n| format!("let {n}: Vec<String> = std::env::args().skip(1).collect();\n")).unwrap_or_default();
                    header = Some((format!("fn main(){r} {{\n{prelude}"), String::new()))
                }
                (true, Some(r)) => header = Some((format!("fn {}({}){r} {{\n", &c[2], params.join(", ")), String::new())),
                _ => {
                    todo(rep, &mut out, "対応外のメソッド");
                    header = Some(("fn __todo() {\n".to_string(), String::new()));
                }
            }
        } else if let Some(c) = for3.captures(head) {
            let op = if &c[5] == "++" { "+=" } else { "-=" };
            header = Some((
                format!("{{ let mut {} = {}; while {} {{\n", &c[1], expr(&c[2]), expr(&c[3])),
                format!("{} {op} 1;\n}} ", &c[4]),
            ));
        } else if let Some(c) = crate::util::rxc(r"^foreach\s*\(\s*(?:int|long|double|float|bool|string|var)\s+(\w+)\s+in\s+(\w+)\.(Keys|Values)\s*\)$").unwrap().captures(head).filter(|c| is_dict(&c[2])) {
            let m = if &c[3] == "Keys" { "keys" } else { "values" };
            header = Some((format!("for {} in {}.{m}().cloned() {{\n", &c[1], &c[2]), "\u{2}loop".to_string()));
        } else if let Some((g, gs, et)) = crate::util::rxc(r"^foreach\s*\(\s*var\s+(\w+)\s+in\s+(\w+)\s*\)$").unwrap().captures(head)
            .and_then(|c| GVARS.with(|v| v.borrow().iter().find(|(n, _)| n == &c[2]).map(|(_, et)| (c[1].to_string(), c[2].to_string(), et.clone()))))
        {
            // 変数で受けた GroupBy の結果を回す
            GROUPS.with(|v| v.borrow_mut().push((g.clone(), et.clone())));
            note_vec(&format!("__g_{g}"));
            header = Some((format!("for {g} in {gs}.iter().cloned() {{\nlet __g_{g}: Vec<{et}> = {g}.1.clone();\n"), "\u{2}loop".to_string()));
        } else if let Some(c) = crate::util::rxc(r"^foreach\s*\(\s*var\s+(\w+)\s+in\s+(\w+)\.GroupBy\(\s*(\w+)\s*=>\s*(.+)\)\s*\)$").unwrap().captures(head) {
            // GroupBy: キーが最初に出た順のグループ(LINQ と同じ順)を (キー, 要素の Vec) の列で作る
            let (g, xs, p, key) = (&c[1], &c[2], &c[3], expr(&c[4]));
            let et = elem_of(xs);
            GROUPS.with(|v| v.borrow_mut().push((g.to_string(), et.to_string())));
            note_vec(&format!("__g_{g}"));
            header = Some((
                format!("for {g} in {} {{\nlet __g_{g}: Vec<{et}> = {g}.1.clone();\n", group_vec(xs, p, &key, et)),
                "\u{2}loop".to_string(),
            ));
        } else if let Some(c) = crate::util::rxc(r"^foreach\s*\(\s*\w+\s+(\w+)\s+in\s+(\w+)\s*\)$").unwrap().captures(head).filter(|c| DYNLISTS.with(|d| d.borrow().iter().any(|x| x == &c[2]))) {
            header = Some((format!("for {} in {}.iter() {{\n", &c[1], &c[2]), "\u{2}loop".to_string()));
        } else if let Some(c) = crate::util::rxc(r"^foreach\s*\(\s*(?:int|long|double|float|bool|string|var)\s+(\w+)\s+in\s+(\w+)\s*\)$").unwrap().captures(head) {
            if is_dict(&c[2]) {
                header = Some((format!("for {} in {}.iter().map(|(a, b)| (a.clone(), b.clone())) {{\n", &c[1], &c[2]), "\u{2}loop".to_string()));
            } else {
                header = Some((format!("for {} in {}.iter().copied() {{\n", &c[1], &c[2]), "\u{2}loop".to_string()));
            }
        } else if let Some(r) = head.strip_prefix("switch") {
            header = Some((format!("match {} {{\n", expr(strip_one_paren(r.trim()))), "\u{1}switch".to_string()));
        } else if head == "do" {
            header = Some(("loop {\n".to_string(), "\u{2}loop".to_string()));
        } else if let Some(c) = crate::util::rxc(r"^while\s*\(\s*\(\s*(\w+)\s*=\s*Console\.ReadLine\(\)\s*\)\s*!=\s*null\s*\)$").unwrap().captures(head) {
            header = Some((format!("while let Some({}) = __read_line() {{\n", &c[1]), "\u{2}loop".to_string()));
        } else if let Some(r) = head.strip_prefix("while") {
            let cond = strip_one_paren(r.trim());
            header = Some((format!("while {} {{\n", expr(cond)), "\u{2}loop".to_string()));
        } else if let Some(c) = crate::util::rxc(r"^if\s*\(\s*(int|long|double|float)\.TryParse\((.+?),\s*out\s+(?:int|long|double|float)\s+(\w+)\s*\)\s*\)$").unwrap().captures(head) {
            let rust = match &c[1] { "int" => "i32", "long" => "i64", "float" => "f32", _ => "f64" };
            if matches!(&c[1], "double" | "float") {
                note_float(&c[3]);
            } else {
                note_int(&c[3]);
            }
            header = Some((format!("if let Ok({}) = ({}).trim().parse::<{rust}>() {{\n", &c[3], expr(&c[2])), String::new()));
        } else if let Some(c) = crate::util::rxc(r"^if\s*\(\s*!\s*(int|long|double|float)\.TryParse\((.+?),\s*out\s+(?:int|long|double|float)\s+(\w+)\s*\)\s*\)$").unwrap().captures(head) {
            let rust = match &c[1] { "int" => "i32", "long" => "i64", "float" => "f32", _ => "f64" };
            if matches!(&c[1], "double" | "float") {
                note_float(&c[3]);
            } else {
                note_int(&c[3]);
            }
            let zero = if rust.starts_with('f') { "0.0" } else { "0" };
            out.push_str(&format!("let mut {}: {rust} = {zero};\n", &c[3]));
            header = Some((format!("if !(match ({}).trim().parse::<{rust}>() {{ Ok(__v) => {{ {} = __v; true }} Err(_) => false }}) {{\n", expr(&c[2]), &c[3]), String::new()));
        } else if let Some(r) = head.strip_prefix("if") {
            if r.starts_with(' ') || r.starts_with('(') {
                let cond = strip_one_paren(r.trim());
                header = Some((format!("if {} {{\n", expr(cond)), String::new()));
            }
        } else if head == "else" {
            // 直前の `}` で閉じた if に続ける: 直前の出力末尾の "}\n" を "} else {\n" に置き換える
            if out.ends_with("}\n") {
                out.truncate(out.len() - 2);
                header = Some(("} else {\n".to_string(), String::new()));
            }
        } else if let Some(r) = head.strip_prefix("else if") {
            if out.ends_with("}\n") {
                out.truncate(out.len() - 2);
                let cond = strip_one_paren(r.trim());
                header = Some((format!("}} else if {} {{\n", expr(cond)), String::new()));
            }
        }
        if let Some((h, post)) = header {
            if open_here {
                out.push_str(&h);
                if post == "\u{1}switch" {
                    sw.push((stack.len() + 1, Vec::new(), false, false));
                }
                stack.push(post);
            } else {
                pending = Some((h, post));
            }
            continue;
        }
        if let Some(c) = wr.captures(l) {
            match write_call(&c[2], &c[1] == "WriteLine") {
                Some(s) => out.push_str(&format!("{s}\n")),
                None => todo(rep, &mut out, "対応外の出力"),
            }
            continue;
        }
        let dictdecl = crate::util::rxc(r"^(?:Dictionary<(\w+),\s*(\w+)>|var)\s+(\w+)\s*=\s*new\s+Dictionary<(\w+),\s*(\w+)>\s*(?:\(\)\s*)?(?:\{(.*)\})?;$").unwrap();
        if let Some(c) = dictdecl.captures(l) {
            match (ty(&c[4]), ty(&c[5])) {
                (Some(kt), Some(vt)) => {
                    let mut items = Vec::new();
                    if let Some(body) = c.get(6) {
                        let pair = crate::util::rxc(r"\{\s*([^{},]+),\s*([^{}]+?)\s*\}").unwrap();
                        for p in pair.captures_iter(body.as_str()) {
                            items.push(format!("({}, {})", expr(p[1].trim()), expr(p[2].trim())));
                        }
                    }
                    DICTS.with(|d| d.borrow_mut().push(c[3].to_string()));
                    out.push_str(&format!(
                        "let mut {}: std::collections::HashMap<{kt}, {vt}> = std::collections::HashMap::from([{}]);\n",
                        &c[3],
                        items.join(", ")
                    ));
                }
                _ => todo(rep, &mut out, "対応外の Dictionary 型"),
            }
            continue;
        }
        let drm = crate::util::rxc(r"^(\w+)\.Remove\((.+)\);$").unwrap();
        if let Some(c) = drm.captures(l) {
            if is_dict(&c[1]) {
                out.push_str(&format!("{}.remove(&({}));\n", &c[1], expr(&c[2])));
                continue;
            }
        }
        let didx = crate::util::rxc(r"^(\w+)\[(.+?)\]\s*(\+\+|--|[+\-*/%]?=)\s*(.*?);?$").unwrap();
        if let Some(c) = didx.captures(l) {
            if is_dict(&c[1]) {
                let (n, k, op, rhs) = (&c[1], expr(&c[2]), &c[3], c[4].trim());
                match op {
                    "=" => out.push_str(&format!("{n}.insert({k}, {});\n", expr(rhs))),
                    "++" | "--" => {
                        let o = if op == "++" { "+=" } else { "-=" };
                        out.push_str(&format!(
                            "*{n}.get_mut(&({k})).expect(\"KeyNotFoundException\") {o} 1;\n"
                        ));
                    }
                    _ => out.push_str(&format!(
                        "*{n}.get_mut(&({k})).expect(\"KeyNotFoundException\") {op} {};\n",
                        expr(rhs)
                    )),
                }
                continue;
            }
        }
        let arrdecl = crate::util::rxc(r"^(int|long|double|float|bool|string)\[\]\s+(\w+)\s*=\s*(?:new\s+\w+\[\]\s*)?\{(.*)\};$").unwrap();
        if let Some(c) = arrdecl.captures(l) {
            let t = ty(&c[1]).unwrap_or("i32");
            note_vec(&c[2]);
            let items: Vec<String> = split_args(&c[3]).iter().map(|x| expr(x)).collect();
            out.push_str(&format!(
                "let mut {}: Vec<{t}> = vec![{}];\n",
                &c[2],
                items.join(", ")
            ));
            continue;
        }
        let arrnew = crate::util::rxc(
            r"^(int|long|double|float|bool)\[\]\s+(\w+)\s*=\s*new\s+\w+\[(.+)\];$",
        )
        .unwrap();
        if let Some(c) = arrnew.captures(l) {
            let t = ty(&c[1]).unwrap_or("i32");
            let z = match t {
                "f64" | "f32" => "0.0",
                "bool" => "false",
                _ => "0",
            };
            note_vec(&c[2]);
            out.push_str(&format!(
                "let mut {}: Vec<{t}> = vec![{z}; ({}) as usize];\n",
                &c[2],
                expr(&c[3])
            ));
            continue;
        }
        // GroupBy の結果を変数で受ける `var gs = xs.GroupBy(x => キー);`
        if let Some(c) =
            crate::util::rxc(r"^var\s+(\w+)\s*=\s*(\w+)\.GroupBy\(\s*(\w+)\s*=>\s*(.+)\);$")
                .unwrap()
                .captures(l)
        {
            let et = elem_of(&c[2]);
            GVARS.with(|v| v.borrow_mut().push((c[1].to_string(), et.to_string())));
            out.push_str(&format!(
                "let {} = {};\n",
                &c[1],
                group_vec(&c[2], &c[3], &expr(&c[4]), et)
            ));
            continue;
        }
        // LINQ の結果を受け取るリスト `List<int> s = xs.OrderBy(..).ToList();`
        if let Some(c) = crate::util::rxc(r"^(?:List<(int|long|double|string)>|(int|long|double|string)\[\])\s+(\w+)\s*=\s*((?:\w+\.|\(from\s).*\.To(?:List|Array)\(\s*\));$").unwrap().captures(l) {
            let e = linq(&galias(&c[4]));
            if e.contains(".collect::<Vec<") {
                let tn = c.get(1).or(c.get(2)).map(|m| m.as_str()).unwrap_or("int");
                let t = if tn == "string" { "&str" } else { ty(tn).unwrap_or("i32") };
                note_vec(&c[3]);
                out.push_str(&format!("let mut {}: Vec<{t}> = {};\n", &c[3], e));
                continue;
            }
        }
        let listdecl = crate::util::rxc(
            r"^(?:List<(\w+)>|var)\s+(\w+)\s*=\s*new\s+List<(\w+)>\s*(?:\(\)\s*)?(?:\{(.*)\})?;$",
        )
        .unwrap();
        if let Some(c) = listdecl
            .captures(l)
            .filter(|c| IFACES.with(|k| k.borrow().iter().any(|n| n == &c[3])))
        {
            DYNLISTS.with(|d| d.borrow_mut().push(c[2].to_string()));
            note_vec(&c[2]);
            match c.get(4) {
                Some(items) => {
                    let v: Vec<String> = split_args(items.as_str())
                        .iter()
                        .map(|x| format!("Box::new({})", expr(x)))
                        .collect();
                    out.push_str(&format!(
                        "let mut {}: Vec<Box<dyn {}>> = vec![{}];\n",
                        &c[2],
                        &c[3],
                        v.join(", ")
                    ));
                }
                None => out.push_str(&format!(
                    "let mut {}: Vec<Box<dyn {}>> = Vec::new();\n",
                    &c[2], &c[3]
                )),
            }
            continue;
        }
        if let Some(c) = listdecl.captures(l) {
            let t = ty(&c[3]).unwrap_or("i32");
            note_vec(&c[2]);
            match c.get(4) {
                Some(items) => {
                    let v: Vec<String> =
                        split_args(items.as_str()).iter().map(|x| expr(x)).collect();
                    out.push_str(&format!(
                        "let mut {}: Vec<{t}> = vec![{}];\n",
                        &c[2],
                        v.join(", ")
                    ));
                }
                None => out.push_str(&format!("let mut {}: Vec<{t}> = Vec::new();\n", &c[2])),
            }
            continue;
        }
        let add = crate::util::rxc(r"^(\w+)\.Add\((.+)\);$").unwrap();
        if let Some(c) = add
            .captures(l)
            .filter(|c| VECS.with(|v| v.borrow().iter().any(|x| x == &c[1])))
        {
            if DYNLISTS.with(|d| d.borrow().iter().any(|x| x == &c[1])) {
                out.push_str(&format!("{}.push(Box::new({}));\n", &c[1], expr(&c[2])));
                continue;
            }
            out.push_str(&format!("{}.push({});\n", &c[1], expr(&c[2])));
            continue;
        }
        let idx = crate::util::rxc(r"^(\w+)\[(.+?)\]\s*(\+\+|--|[+\-*/%]?=)\s*(.*?);?$").unwrap();
        if let Some(c) = idx.captures(l) {
            let (n, k, op, rhs) = (&c[1], expr(&c[2]), &c[3], c[4].trim());
            match op {
                "++" | "--" => {
                    let o = if op == "++" { "+=" } else { "-=" };
                    out.push_str(&format!("{n}[({k}) as usize] {o} 1;\n"));
                }
                _ => out.push_str(&format!("{n}[({k}) as usize] {op} {};\n", expr(rhs))),
            }
            continue;
        }
        if let Some(c) = decl.captures(l) {
            let is_iface_var = IFACES.with(|k| k.borrow().iter().any(|n| n == &c[1]));
            let t = if &c[1] == "var" || is_iface_var {
                None
            } else {
                ty(&c[1])
            };
            if matches!(&c[1], "double" | "float") {
                note_float(&c[2]);
            }
            if &c[1] == "bool" {
                note_bool(&c[2]);
            }
            if matches!(&c[1], "int" | "long") {
                note_int(&c[2]);
            }
            if &c[1] == "string" {
                STRS.with(|v| v.borrow_mut().push(c[2].to_string()));
            }
            if is_iface_var || CLASSES.with(|k| k.borrow().iter().any(|n| n == &c[1])) {
                OWNED.with(|v| v.borrow_mut().push(c[2].to_string()));
            }
            let is_class_new = c.get(3).is_some_and(|m| {
                let t = m.as_str().trim_start();
                class_names
                    .iter()
                    .any(|n| t.starts_with(&format!("new {n}(")))
            });
            if !is_class_new
                && c.get(3).is_some_and(|m| {
                    m.as_str().contains("new ") || m.as_str().trim_start().starts_with('{')
                })
            {
                todo(rep, &mut out, "対応外の初期化(new・配列)");
                continue;
            }
            let init = c.get(3).map(|m| expr(m.as_str()));
            match (t, init) {
                (Some("&str"), Some(i)) if i.contains("__read_line") => {
                    out.push_str(&format!("let mut {}: String = {i};\n", &c[2]))
                }
                (Some(t), Some(i)) => {
                    let i =
                        if t == "f64" && !i.is_empty() && i.chars().all(|ch| ch.is_ascii_digit()) {
                            format!("{i}.0")
                        } else {
                            i
                        };
                    out.push_str(&format!("let mut {}: {t} = {i};\n", &c[2]))
                }
                (Some(t), None) => {
                    let z = match t {
                        "f64" | "f32" => "0.0",
                        "bool" => "false",
                        "&str" => "\"\"",
                        _ => "0",
                    };
                    out.push_str(&format!("let mut {}: {t} = {z};\n", &c[2]));
                }
                (None, Some(i)) => out.push_str(&format!("let mut {} = {i};\n", &c[2])),
                _ => todo(rep, &mut out, "対応外の宣言"),
            }
            continue;
        }
        if let Some(c) = incr.captures(l) {
            let op = if &c[2] == "++" { "+=" } else { "-=" };
            out.push_str(&format!("{} {op} 1;\n", &c[1]));
            continue;
        }
        if let Some(r) = l.strip_prefix("return") {
            let r = r.trim().trim_end_matches(';').trim();
            if r.is_empty() {
                out.push_str("return;\n");
            } else {
                let is_str_ret = r.starts_with('"') || r.contains("\" +") || r.contains("+ \"");
                if is_str_ret {
                    out.push_str(&format!("return {};\n", string_expr(r)));
                } else {
                    // `double F() { return 0; }` → `return 0.0;`(直近の fn ヘッダーが f64 を返すとき)
                    let ret_dyn = out
                        .lines()
                        .rev()
                        .find(|x| x.starts_with("fn "))
                        .is_some_and(|h| h.contains("-> Box<dyn"));
                    if ret_dyn {
                        out.push_str(&format!("return Box::new({});\n", expr(r)));
                        continue;
                    }
                    let ret_f64 = out
                        .lines()
                        .rev()
                        .find(|x| x.starts_with("fn "))
                        .is_some_and(|h| h.contains("-> f64"));
                    if ret_f64 && !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()) {
                        out.push_str(&format!("return {r}.0;\n"));
                    } else {
                        let e = expr(r);
                        let ret_string = out
                            .lines()
                            .rev()
                            .find(|x| x.starts_with("fn "))
                            .is_some_and(|h| h.contains("-> String"));
                        if ret_string
                            && e.starts_with("self.")
                            && e.chars()
                                .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
                        {
                            out.push_str(&format!("return {e}.clone();\n"));
                        } else {
                            out.push_str(&format!("return {e};\n"));
                        }
                    }
                }
            }
            continue;
        }
        if l == "continue;" {
            // for → while 変換ではカウンターの更新が飛ばないよう、continue の前に更新を入れる
            let inner = stack
                .iter()
                .rev()
                .find(|p| p.as_str() == "\u{2}loop" || p.ends_with("1;\n} "));
            match inner {
                Some(p) if p != "\u{2}loop" => out.push_str(&format!(
                    "{{ {} continue; }}\n",
                    p.trim_end_matches("} ").trim_end()
                )),
                _ => out.push_str("continue;\n"),
            }
            continue;
        }
        if l == "break;" {
            out.push_str("break;\n");
            continue;
        }
        if let Some(c) = assign.captures(l) {
            let rhs = c[3].trim();
            // フィールド(String)へ文字列の引数・変数を入れるときは所有する文字列にする
            if &c[2] == "=" && c[1].starts_with("self.") && is_str(rhs) {
                out.push_str(&format!("{} = {}.to_string();\n", &c[1], rhs));
            } else {
                out.push_str(&format!("{} {} {};\n", &c[1], &c[2], expr(&c[3])));
            }
            continue;
        }
        let call = crate::util::rxc(r"^\w+(?:\[[^\[\]]+\])?(?:\.\w+)*\(.*\);$").unwrap();
        if call.is_match(l) {
            out.push_str(&format!("{}\n", expr(l)));
            continue;
        }
        todo(rep, &mut out, "対応外の文");
    }
    if out.contains("__read_line(") {
        out.push_str("fn __read_line() -> Option<String> {\n    let mut s = String::new();\n    match std::io::stdin().read_line(&mut s) {\n        Ok(0) | Err(_) => None,\n        Ok(_) => Some(s.trim_end_matches(['\\r', '\\n']).to_string()),\n    }\n}\n");
    }
    if out.contains("__msg(") {
        out = out.replacen(
            "fn main() {
",
            "fn main() {
std::panic::set_hook(Box::new(|_| {}));
",
            1,
        );
        out.push_str("fn __msg(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<String>() { s.clone() } else if let Some(s) = p.downcast_ref::<&str>() { s.to_string() } else { String::from(\"error\") }
}
");
    }
    CATCHES.with(|c| c.borrow_mut().clear());
    let rname = name
        .rsplit('/')
        .next()
        .unwrap_or(name)
        .trim_end_matches(".cs")
        .to_string()
        + ".rs";
    vec![(rname, out)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_basics() {
        let src = "using System;\nclass P\n{\n    static int Add(int a, int b)\n    {\n        return a + b;\n    }\n    static void Main()\n    {\n        int x = Add(1, 2);\n        for (int i = 0; i < 3; i++)\n        {\n            x += i;\n        }\n        Console.WriteLine($\"x={x}\");\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "a.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn Add(a: i32, b: i32) -> i32 {"));
        assert!(s.contains("fn main() {"));
        assert!(s.contains("println!(\"x={}\", x);"));
    }

    #[test]
    fn unsupported_is_reported() {
        let mut rep = Vec::new();
        convert("class P\n{\n    static void Main()\n    {\n        var q = new Queue<int>();\n    }\n}\n", "b.cs", &mut rep);
        assert!(!rep.is_empty());
    }
}

#[cfg(test)]
mod concat_tests {
    use super::*;
    #[test]
    fn string_concatenation() {
        assert_eq!(
            write_call("\"n=\" + n + \" r\"", true).unwrap(),
            "println!(\"n={} r\", n);"
        );
        assert_eq!(
            write_call("\"{}\" + n", false).unwrap(),
            "print!(\"{{}}{}\", n);"
        );
    }
}

#[cfg(test)]
mod array_tests {
    use super::*;
    #[test]
    fn arrays_lists_and_foreach() {
        let src = "class P\n{\n    static int S(int[] xs)\n    {\n        int t = 0;\n        foreach (int v in xs)\n        {\n            t += v;\n        }\n        return t;\n    }\n    static void Main()\n    {\n        int[] a = { 1, 2 };\n        List<int> l = new List<int>();\n        l.Add(a[0]);\n        a[1] += 3;\n        int n = S(a) + l.Count;\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "g.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("fn S(xs: &[i32]) -> i32 {"));
        assert!(s.contains("for v in xs.iter().copied() {"));
        assert!(s.contains("let mut a: Vec<i32> = vec![1, 2];"));
        assert!(s.contains("l.push(a[(0) as usize]);"));
        assert!(s.contains("S(&a)"));
        assert!(s.contains("(l.len() as i32)"));
    }
}

#[cfg(test)]
mod dict_tests {
    use super::*;
    #[test]
    fn dictionary_basics() {
        let src = "class P\n{\n    static void Main()\n    {\n        var d = new Dictionary<string, int> { { \"a\", 1 } };\n        d[\"b\"] = 2;\n        d[\"a\"]++;\n        d.Remove(\"b\");\n        if (d.ContainsKey(\"a\"))\n        {\n            int n = d[\"a\"];\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "h.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("HashMap::from([(\"a\", 1)])"));
        assert!(s.contains("d.insert(\"b\", 2);"));
        assert!(s.contains("*d.get_mut(&(\"a\")).expect(\"KeyNotFoundException\") += 1;"));
        assert!(s.contains("if d.contains_key(&(\"a\")) {"));
    }
}

#[cfg(test)]
mod bool_tests {
    use super::*;
    #[test]
    fn bool_is_shown_like_csharp() {
        let src = "class P\n{\n    static bool Ev(int n)\n    {\n        return n % 2 == 0;\n    }\n    static void Main()\n    {\n        bool f = true;\n        Console.WriteLine(f);\n        Console.WriteLine(\"e=\" + Ev(2));\n        Console.WriteLine($\"x={1 < 2}\");\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "i.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("println!(\"{}\", (if f { \"True\" } else { \"False\" }));"));
        assert!(s.contains("(if Ev(2) { \"True\" } else { \"False\" })"));
        assert!(s.contains("(if 1 < 2 { \"True\" } else { \"False\" })"));
    }
}

#[cfg(test)]
mod math_tests {
    use super::*;
    #[test]
    fn math_functions() {
        assert_eq!(expr("Math.Sqrt(x)"), "((x) as f64).sqrt()");
        assert_eq!(expr("Math.Max(a, b)"), "(a).max(b)");
        assert_eq!(expr("Math.Abs(-7.5)"), "(-7.5_f64).abs()");
        assert!(expr("Math.Pow(2, 10)").contains(".powf("));
        assert!(expr("Math.Round(x)").contains("round_ties_even"));
        assert!(expr("Math.Truncate(x)").contains(".trunc()"));
    }
}

#[cfg(test)]
mod class_tests {
    use super::*;
    #[test]
    fn class_becomes_struct_and_impl() {
        let src = "class C\n{\n    public int N;\n    public C(int n)\n    {\n        N = n;\n    }\n    public int Twice()\n    {\n        return N * 2;\n    }\n    public void Inc()\n    {\n        N++;\n    }\n}\nclass Program\n{\n    static void Main()\n    {\n        C c = new C(3);\n        c.Inc();\n        int t = c.Twice();\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "k.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("struct C {\n    N: i32,\n}"));
        assert!(s.contains("fn new(n: i32) -> C {"));
        assert!(s.contains("fn Twice(&self) -> i32 {"));
        assert!(s.contains("fn Inc(&mut self) {"));
        assert!(s.contains("let mut c = C::new(3);"));
        assert!(s.contains("c.Inc();"));
    }
}

#[cfg(test)]
mod dowhile_string_tests {
    use super::*;
    #[test]
    fn do_while_and_string_methods() {
        let src = "class P\n{\n    static void Main()\n    {\n        int i = 0;\n        do\n        {\n            i += 2;\n        } while (i < 7);\n        string s = \"ab\";\n        int n = s.Length;\n        Console.WriteLine(s.ToUpper() + s.Contains(\"a\"));\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "m.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("loop {\ni += 2;\nif !(i < 7) { break; }\n}"));
        assert!(s.contains("(s.len() as i32)"));
        assert!(s.contains("s.to_uppercase()"));
        assert!(s.contains("(if s.contains(\"a\") { \"True\" } else { \"False\" })"));
    }
}

#[cfg(test)]
mod switch_tests {
    use super::*;
    #[test]
    fn switch_becomes_match() {
        let src = "class P\n{\n    static void Main()\n    {\n        int k = 2;\n        switch (k)\n        {\n            case 1:\n            case 2:\n                Console.WriteLine(\"a\");\n                break;\n            default:\n                Console.WriteLine(\"b\");\n                break;\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "n.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        assert!(s.contains("match k {\n1 | 2 => {\nprintln!(\"{}\", \"a\");\n}\n_ => {\nprintln!(\"{}\", \"b\");\n}\n}"), "{s}");
    }

    #[test]
    fn switch_without_default_gets_wildcard() {
        let src = "class P\n{\n    static void Main()\n    {\n        int k = 1;\n        switch (k)\n        {\n            case 1:\n                k = 2;\n                break;\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "o.cs", &mut rep);
        assert!(o[0].1.contains("_ => {}\n}"));
    }
}

#[cfg(test)]
mod exception_tests {
    use super::*;
    #[test]
    fn throw_and_try_catch() {
        let src = "class P\n{\n    static int Div(int a, int b)\n    {\n        if (b == 0) { throw new Exception(\"zero\"); }\n        return a / b;\n    }\n    static void Main()\n    {\n        try\n        {\n            Console.WriteLine(Div(1, 0));\n        }\n        catch (Exception e)\n        {\n            Console.WriteLine(\"caught \" + e.Message);\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "x.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("panic!(\"{}\", \"zero\");")
                && s.contains("catch_unwind")
                && s.contains("let e = __msg(__p);")
                && s.contains("e.clone()")
        );
    }
}

#[cfg(test)]
mod class_param_tests {
    use super::*;
    #[test]
    fn class_as_parameter_and_one_line_members() {
        let src = "class Counter\n{\n    public int N;\n    public Counter(int n) { N = n; }\n    public void Add(int d) { N += d; }\n    public int Get() { return N; }\n}\nclass P\n{\n    static void Bump(Counter c, int d)\n    {\n        c.Add(d);\n    }\n    static void Main()\n    {\n        Counter c = new Counter(5);\n        Bump(c, 3);\n        Console.WriteLine(c.Get());\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "k.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn Bump(c: &mut Counter, d: i32)")
                && s.contains("Bump(&mut c, 3);")
                && s.contains("c.Add(d);")
        );
    }
}

#[cfg(test)]
mod class_return_tests {
    use super::*;
    #[test]
    fn function_returning_class() {
        let src = "class Counter\n{\n    public int N;\n    public Counter(int n)\n    {\n        N = n;\n    }\n}\nclass P\n{\n    static Counter Make(int n)\n    {\n        return new Counter(n * 2);\n    }\n    static void Main()\n    {\n        Counter c = Make(4);\n        Console.WriteLine(c.N);\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "l.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        assert!(o[0].1.contains("fn Make(n: i32) -> Counter {"));
    }
}

#[cfg(test)]
mod finally_tests {
    use super::*;
    #[test]
    fn try_catch_finally() {
        let src = "class P\n{\n    static void Main()\n    {\n        try {\n            Console.WriteLine(1);\n        } catch (Exception e) {\n            Console.WriteLine(2);\n        } finally {\n            Console.WriteLine(3);\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "f.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        let s = &o[0].1;
        let a = s.find("if let Err(__p)").unwrap();
        assert!(s[a..].contains("}\n{\nprintln!(\"{}\", 3);\n}\n"), "{s}");
    }
    #[test]
    fn try_finally_without_catch_is_reported() {
        let src = "class P\n{\n    static void Main()\n    {\n        try {\n            Console.WriteLine(1);\n        } finally {\n            Console.WriteLine(3);\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        convert(src, "f.cs", &mut rep);
        assert_eq!(rep.len(), 1);
    }
}

#[cfg(test)]
mod iface_tests {
    use super::*;
    #[test]
    fn interface_becomes_trait() {
        let src = "interface IShape\n{\n    double Area();\n}\nclass Rect : IShape\n{\n    public double W;\n    public double Area()\n    {\n        return W * W;\n    }\n}\nclass P\n{\n    static double Total(IShape a, IShape b)\n    {\n        return a.Area() + b.Area();\n    }\n    static void Main()\n    {\n        Rect r = new Rect();\n        Console.WriteLine(Total(r, r));\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "n.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("trait IShape {\nfn Area(&self) -> f64;\n}")
                && s.contains("impl IShape for Rect {")
                && s.contains("fn Total(a: &dyn IShape, b: &dyn IShape) -> f64 {"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod linq_tests {
    use super::*;
    #[test]
    fn linq_calls_become_iterators() {
        let src = "class P\n{\n    static void Main()\n    {\n        List<int> xs = new List<int> { 5, 3, 8, 1 };\n        int total = xs.Sum();\n        int big = xs.Where(x => x > 2).Count();\n        int mx = xs.Max();\n        bool any = xs.Any(x => x > 7);\n        Console.WriteLine(total + \" \" + big + \" \" + mx);\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "o.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("xs.iter().copied().reduce(|a, b| a + b).unwrap_or_default()")
                && s.contains(".filter(|&x| x > 2).count() as i32")
                && s.contains(".any(|x| x > 7)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod inherit_tests {
    use super::*;
    #[test]
    fn base_members_are_copied_into_derived() {
        let src = "class Animal\n{\n    public string Name;\n    public Animal(string name)\n    {\n        Name = name;\n    }\n    public virtual string Speak()\n    {\n        return \"...\";\n    }\n    public string Hello()\n    {\n        return \"I am \" + Name;\n    }\n}\nclass Dog : Animal\n{\n    public Dog(string name) : base(name)\n    {\n    }\n    public override string Speak()\n    {\n        return \"Woof\";\n    }\n}\nclass P\n{\n    static void Main()\n    {\n        Dog d = new Dog(\"Rex\");\n        Console.WriteLine(d.Hello() + d.Speak());\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "n.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("struct Dog {\n    Name: String,")
                && s.contains("self_.Name = name.to_string();")
                && s.contains("return \"Woof\".to_string();")
                && s.contains("format!(\"{}{}\", \"I am \", self.Name)"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod poly_tests {
    use super::*;
    #[test]
    fn int_return_in_double_method_and_base_typed_variable() {
        let src = "using System;\nclass Shape {\n    public virtual double Area() { return 0; }\n}\nclass Sq : Shape {\n    double s;\n    public Sq(double s) { this.s = s; }\n    public override double Area() { return s * s; }\n}\nclass Program {\n    static void Main() {\n        Shape a = new Sq(3);\n        Console.WriteLine(a.Area());\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(
            s.contains("return 0.0;") && s.contains("let mut a = Sq::new(3.0);"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod iface_poly_tests {
    use super::*;
    #[test]
    fn interface_typed_variables_and_direct_new_arguments() {
        let src = "using System;\ninterface IShape {\n    double Area();\n}\nclass Sq : IShape {\n    double s;\n    public Sq(double s) { this.s = s; }\n    public double Area() { return s * s; }\n}\nclass Program {\n    static void Show(IShape x) {\n        Console.WriteLine(x.Area());\n    }\n    static void Main() {\n        IShape a = new Sq(3);\n        Show(a);\n        Show(new Sq(2));\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("let mut a = Sq::new(3.0);")
                && s.contains("Show(&mut a);")
                && s.contains("Show(&mut Sq::new(2.0));"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod dyn_list_tests {
    use super::*;
    #[test]
    fn list_of_interface_becomes_boxed_trait_objects() {
        let src = "using System;\nusing System.Collections.Generic;\ninterface IShape {\n    double Area();\n}\nclass Sq : IShape {\n    double s;\n    public Sq(double s) { this.s = s; }\n    public double Area() { return s * s; }\n}\nclass Program {\n    static void Main() {\n        List<IShape> shapes = new List<IShape>();\n        shapes.Add(new Sq(3));\n        double total = 0;\n        foreach (IShape s in shapes) {\n            total += s.Area();\n        }\n        Console.WriteLine(total);\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        let src2 = src.replace(
            "new List<IShape>();",
            "new List<IShape> { new Sq(1), new Sq(2) };",
        );
        let out2 = convert(&src2, "p.cs", &mut Vec::new());
        assert!(
            out2[0]
                .1
                .contains("vec![Box::new(Sq::new(1.0)), Box::new(Sq::new(2.0))]"),
            "{}",
            out2[0].1
        );
        assert!(
            s.contains("Vec<Box<dyn IShape>>")
                && s.contains("shapes.push(Box::new(Sq::new(3.0)));")
                && s.contains("for s in shapes.iter() {")
                && s.contains("let mut total: f64 = 0.0;"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod base_class_poly_tests {
    use super::*;
    #[test]
    fn base_class_lists_and_parameters_become_interfaces() {
        let src = "using System;\nusing System.Collections.Generic;\nclass Shape {\n    public virtual double Area() { return 0; }\n}\nclass Sq : Shape {\n    double s;\n    public Sq(double s) { this.s = s; }\n    public override double Area() { return s * s; }\n}\nclass Program {\n    static void Show(Shape x) {\n        Console.WriteLine(x.Area());\n    }\n    static void Main() {\n        List<Shape> shapes = new List<Shape>();\n        shapes.Add(new Sq(3));\n        foreach (Shape s in shapes) {\n            Show(s);\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("trait IShape")
                && s.contains("Vec<Box<dyn IShape>>")
                && s.contains("x: &dyn IShape")
                && s.contains("impl IShape for Sq"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod console_input_tests {
    use super::*;
    #[test]
    fn readline_parse_and_args() {
        let src = "using System;\nclass Program {\n    static void Main(string[] args) {\n        Console.WriteLine(args.Length);\n        string line = Console.ReadLine();\n        int n = int.Parse(line);\n        double x = double.Parse(Console.ReadLine());\n        string rest;\n        while ((rest = Console.ReadLine()) != null) {\n            Console.WriteLine(rest.Trim());\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("std::env::args().skip(1)")
                && s.contains("let mut line: String = __read_line()")
                && s.contains(".parse::<i32>().unwrap()")
                && s.contains("while let Some(rest) = __read_line()")
                && s.contains("fn __read_line()"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod tryparse_tests {
    use super::*;
    #[test]
    fn try_parse_in_if_condition() {
        let src = "using System;\nclass Program {\n    static void Main() {\n        string s = \"12\";\n        if (int.TryParse(s, out int n)) {\n            Console.WriteLine(n + 1);\n        } else {\n            Console.WriteLine(\"bad\");\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("if let Ok(n) = (s).trim().parse::<i32>() {"),
            "{s}"
        );
    }
}

#[cfg(test)]
mod convert_class_tests {
    use super::*;
    #[test]
    fn convert_to_numbers() {
        let src = "using System;\nclass Program {\n    static void Main() {\n        string s = \"41\";\n        int a = Convert.ToInt32(s);\n        double d = 2.5;\n        int b = Convert.ToInt32(d);\n        double c = Convert.ToDouble(\"1.5\");\n        Console.WriteLine(a + b);\n        Console.WriteLine(c);\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "p.cs", &mut rep);
        let s = &out[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("(s).trim().parse::<i32>().unwrap()")
                && s.contains("round_ties_even() as i32")
                && s.contains("(\"1.5\").trim().parse::<f64>().unwrap()"),
            "{s}"
        );
    }

    #[test]
    fn negated_tryparse_and_continue_in_for() {
        let src = "using System;\nclass P\n{\n    static void Main()\n    {\n        for (int i = 0; i < 3; i++)\n        {\n            if (!int.TryParse(\"x\", out int n))\n            {\n                continue;\n            }\n            Console.WriteLine(n);\n        }\n    }\n}\n";
        let mut rep = Vec::new();
        let out = convert(src, "t.cs", &mut rep);
        let s = &out[0].1;
        assert!(s.contains("{ i += 1; continue; }"), "{s}");
        assert!(
            s.contains("let mut n: i32 = 0;") && s.contains("if !(match"),
            "{s}"
        );
    }

    #[test]
    fn base_class_return_type_becomes_box_dyn() {
        let src = "using System;\nclass Animal\n{\n    public string Name;\n    public Animal(string name)\n    {\n        Name = name;\n    }\n    public virtual string Speak()\n    {\n        return Name + \" sound\";\n    }\n}\nclass Dog : Animal\n{\n    public Dog(string name) : base(name)\n    {\n    }\n    public override string Speak()\n    {\n        return Name + \" barks\";\n    }\n}\nclass P\n{\n    static Animal Make(bool d)\n    {\n        if (d)\n        {\n            return new Dog(\"Rex\");\n        }\n        return new Animal(\"Cat\");\n    }\n    static void Main()\n    {\n        Console.WriteLine(Make(true).Speak());\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "t.cs", &mut rep);
        let s = &o[0].1;
        assert!(
            s.contains("-> Box<dyn IAnimal>") && s.contains("return Box::new(Dog::new("),
            "{s}"
        );
    }

    #[test]
    fn base_field_read_through_base_variable() {
        let src = "using System;\nclass Animal\n{\n    public int Legs;\n    public Animal(int legs)\n    {\n        Legs = legs;\n    }\n    public virtual string Speak()\n    {\n        return \"a\";\n    }\n}\nclass Dog : Animal\n{\n    public Dog() : base(4)\n    {\n    }\n    public override string Speak()\n    {\n        return \"b\";\n    }\n}\nclass P\n{\n    static void Main()\n    {\n        Animal a = new Dog();\n        Console.WriteLine(a.Legs);\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "t.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn Get_Legs(&self) -> i32;") && s.contains("a.Get_Legs()"),
            "{s}"
        );
    }

    #[test]
    fn base_field_write_through_base_variable() {
        let src = "using System;\nclass Animal\n{\n    public int Legs;\n    public Animal(int legs)\n    {\n        Legs = legs;\n    }\n    public virtual string Speak()\n    {\n        return \"a\";\n    }\n}\nclass Dog : Animal\n{\n    public Dog() : base(4)\n    {\n    }\n    public override string Speak()\n    {\n        return \"b\";\n    }\n}\nclass P\n{\n    static void Main()\n    {\n        Animal a = new Dog();\n        a.Legs = 7;\n        Console.WriteLine(a.Legs);\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "t.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            s.contains("fn Set_Legs(&mut self, v: i32);") && s.contains("a.Set_Legs(7);"),
            "{s}"
        );
        let src2 = src.replace("a.Legs = 7;", "a.Legs += 3;");
        let o2 = convert(&src2, "t.cs", &mut rep);
        assert!(
            o2[0].1.contains("a.Set_Legs(a.Get_Legs() + (3));"),
            "{}",
            o2[0].1
        );
        let src3 = src.replace("a.Legs = 7;", "a.Legs++;");
        let o3 = convert(&src3, "t.cs", &mut rep);
        assert!(
            o3[0].1.contains("a.Set_Legs(a.Get_Legs() + 1);"),
            "{}",
            o3[0].1
        );
    }

    #[test]
    fn base_field_in_foreach_over_list() {
        let src = "using System;\nusing System.Collections.Generic;\nclass Animal\n{\n    public int Legs;\n    public Animal(int legs)\n    {\n        Legs = legs;\n    }\n    public virtual string Speak()\n    {\n        return \"a\";\n    }\n}\nclass Dog : Animal\n{\n    public Dog() : base(4)\n    {\n    }\n    public override string Speak()\n    {\n        return \"b\";\n    }\n}\nclass P\n{\n    static void Main()\n    {\n        List<Animal> zoo = new List<Animal>();\n        zoo.Add(new Dog());\n        int total = 0;\n        foreach (Animal z in zoo)\n        {\n            total += z.Legs;\n        }\n        Console.WriteLine(total);\n    }\n}\n";
        let mut rep = Vec::new();
        let o = convert(src, "t.cs", &mut rep);
        let s = &o[0].1;
        assert!(rep.is_empty(), "{rep:?}");
        assert!(s.contains("z.Get_Legs()"), "{s}");
        let src2 = src.replace(
            "Console.WriteLine(total);",
            "Console.WriteLine(zoo[0].Legs + 1);",
        );
        let o2 = convert(&src2, "t.cs", &mut rep);
        assert!(
            o2[0].1.contains("zoo[(0) as usize].Get_Legs()"),
            "{}",
            o2[0].1
        );
        let src3 = src.replace(
            "Console.WriteLine(total);",
            "zoo[0].Legs = 9;\n        zoo[0].Legs += 1;\n        zoo[0].Legs++;",
        );
        let o3 = convert(&src3, "t.cs", &mut rep);
        assert!(rep.is_empty(), "{rep:?}");
        assert!(
            o3[0].1.contains("zoo[(0) as usize].Set_Legs(9);")
                && o3[0].1.contains("zoo[(0) as usize].Set_Legs(__v);"),
            "{}",
            o3[0].1
        );
    }
}
