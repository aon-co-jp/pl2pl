//! Blade(Laravel のテンプレート)→ Jinja2。FastAPI の `Jinja2Templates` で表示できる形にする。
//! 分からない式・ディレクティブは黙って落とさず `{# TODO(pl2pl): ... #}` として残し、レポートに出す。

/// `users.index` → `users/index.html`
pub fn template_name(view: &str) -> String {
    format!("{}.html", view.trim().replace('.', "/"))
}

/// `resources/views/users/index.blade.php` → `users/index.html`
/// Jinja2 のブロック名は識別子だけ(Blade は `inline-scripts` のような名前も使える)。
fn block_name(arg: &str) -> String {
    unquote(arg)
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

pub fn out_path(rel: &str) -> String {
    let r = rel.replace('\\', "/");
    let r = match r.find("resources/views/") {
        Some(i) => r[i + "resources/views/".len()..].to_string(),
        None => r,
    };
    format!("{}.html", r.trim_end_matches(".blade.php"))
}

fn split_quoted(s: &str) -> Vec<(bool, String)> {
    // (引用符の中か, 文字列)
    let mut v: Vec<(bool, String)> = vec![];
    let mut cur = String::new();
    let mut q: Option<char> = None;
    for ch in s.chars() {
        match q {
            Some(qc) => {
                cur.push(ch);
                if ch == qc {
                    v.push((true, std::mem::take(&mut cur)));
                    q = None;
                }
            }
            None if ch == '\'' || ch == '"' => {
                if !cur.is_empty() {
                    v.push((false, std::mem::take(&mut cur)));
                }
                cur.push(ch);
                q = Some(ch);
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        v.push((q.is_some(), cur));
    }
    v
}

fn find_top(s: &str, pat: &str) -> Option<usize> {
    let (mut depth, mut q) = (0i32, None::<char>);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let ch = b[i] as char;
        if let Some(qc) = q {
            if ch == qc {
                q = None;
            }
        } else if ch == '\'' || ch == '"' {
            q = Some(ch);
        } else if ch == '(' || ch == '[' {
            depth += 1;
        } else if ch == ')' || ch == ']' {
            depth -= 1;
        } else if depth == 0 && s[i..].starts_with(pat) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// 生成アプリの `laravel_helpers.py` が Jinja に用意する関数
const LARAVEL_HELPERS: [&str; 17] = [
    "trans", "__", "trans_choice", "url", "userCan", "user", "auth", "session", "csrf_field",
    "method_field", "old", "setting", "config", "is_null", "in_array", "intval", "str_replace",
];

/// PHP の式を Jinja2 の式へ。できなければ Err(理由)。
pub fn jexpr(e: &str) -> Result<String, String> {
    let e = e.trim();
    if let Some(i) = find_top(e, "??") {
        let (a, b) = (jexpr(&e[..i])?, jexpr(&e[i + 2..])?);
        return Ok(format!("({a} | default({b}))"));
    }
    if let Some(i) = find_top(e, "?") {
        // 三項演算子 a ? b : c(入れ子は非対応)
        if let Some(j) = find_top(&e[i + 1..], ":") {
            // `a ?: b` は「a が真なら a」
            if e[i + 1..i + 1 + j].trim().is_empty() {
                let (c, f) = (jexpr(&e[..i])?, jexpr(&e[i + 2 + j..])?);
                return Ok(format!("({c} or {f})"));
            }
            let (c, t, f) = (
                jexpr(&e[..i])?,
                jexpr(&e[i + 1..i + 1 + j])?,
                jexpr(&e[i + 2 + j..])?,
            );
            return Ok(format!("({t} if {c} else {f})"));
        }
    }
    let parts = split_quoted(e);
    let quoted_at: Vec<bool> = parts.iter().map(|p| p.0).collect();
    let mut s: String = parts
        .into_iter()
        .enumerate()
        .map(|(n, (quoted, mut t))| {
            if quoted {
                return t;
            }
            // 引用符に接する `.` と `.$x` は空白が無くても連結
            if n > 0 && quoted_at[n - 1] && t.starts_with('.') {
                t = format!(" ~ {}", &t[1..]);
            }
            if quoted_at.get(n + 1) == Some(&true) && t.ends_with('.') {
                t.pop();
                t.push_str(" ~ ");
            }
            let t = t.replace(".$", " ~ $");
            // PHP の文字列連結(空白が隣り合う `.`)。`->` を `.` にする前に置き換える
            let mut t = crate::util::rxc(r"\s+\.\s*([^\d.=\s]|$)|\.\s+([^\d.=\s]|$)")
                .unwrap()
                .replace_all(&t, " ~ $1$2")
                .to_string();
            for (a, b) in [
                ("===", "=="),
                ("!==", "!="),
                ("&&", " and "),
                ("||", " or "),
                // 外側のループは `parent_loop`(内側の for の直前で set する)
                ("$loop->parent->iteration", "parent_loop.index"),
                ("$loop->parent->index", "parent_loop.index0"),
                ("$loop->parent->count", "parent_loop.length"),
                ("$loop->parent->remaining", "parent_loop.revindex0"),
                ("$loop->parent->first", "parent_loop.first"),
                ("$loop->parent->last", "parent_loop.last"),
                ("$loop->iteration", "loop.index"),
                ("$loop->index", "loop.index0"),
                ("$loop->count", "loop.length"),
                ("$loop->remaining", "loop.revindex0"),
                ("$loop->even", "(loop.index is even)"),
                ("$loop->odd", "(loop.index is odd)"),
                ("$loop->depth", "loop.depth"),
                ("$loop->first", "loop.first"),
                ("$loop->last", "loop.last"),
                ("->", "."),
                (".total()", ".total"),
            ] {
                t = t.replace(a, b);
            }
            let t = crate::util::rxc(r"!([^=])")
                .unwrap()
                .replace_all(&t, "not $1")
                .to_string();
            let t = crate::util::rxc(r"\$(\w+)")
                .unwrap()
                .replace_all(&t, "$1")
                .to_string();
            crate::util::rxc(r"\btrue\b")
                .unwrap()
                .replace_all(
                    &crate::util::rxc(r"\bfalse\b").unwrap().replace_all(
                        &crate::util::rxc(r"\bnull\b").unwrap().replace_all(&t, "none"),
                        "False",
                    ),
                    "True",
                )
                .to_string()
        })
        .collect();
    let fns: [(&str, &str); 14] = [
        (r#"\brequest\.route\(('[^']*'|"[^"]*")\)"#, "request.path_params.get($1)"),
        (r"\b([A-Za-z_][\w.]*)\.count\(\)", "(($1)|length)"),
        (r"\bcount\(([^()]+)\)", "(($1)|length)"),
        (r"(^|[^.\w])isset\(([^()]+)\)", "$1($2 is defined and $2 is not none)"),
        (r"(^|[^.\w])empty\(([^()]+)\)", "$1(not $2)"),
        (r#"\brequest\(\)\.(?:input|query|get)\(('[^']*'|"[^"]*")\)"#, "request.query_params.get($1)"),
        (r"\bStr::limit\(([^(),]+),\s*(\d+)\)", "($1|truncate($2, True, '...', 0))"),
        (r"\burlencode\(([^()]*)\)", "(($1)|urlencode)"),
        (r"\bstrtoupper\(([^()]*)\)", "(($1)|upper)"),
        (r"\bstrtolower\(([^()]*)\)", "(($1)|lower)"),
        (r"\bucfirst\(([^()]*)\)", "(($1)|capitalize)"),
        (r"\bstrlen\(([^()]*)\)", "(($1)|length)"),
        (r"\be\(([^()]*)\)", "($1)"),
        (r"\basset\(\s*'([^']*)'\s*\)", "'/static/$1'"),
    ];
    for _ in 0..4 {
        for (re, rep) in fns {
            s = crate::util::rxc(re).unwrap().replace_all(&s, rep).to_string();
        }
    }
    // 単純な名前を包んだ余分な括弧は外す
    s = crate::util::rxc(r"\(\(([\w.]+)\)\|length\)").unwrap().replace_all(&s, "($1|length)").to_string();
    for m in crate::util::rxc(r"(?:^|[^.\w])(\w+)\(")
        .unwrap()
        .captures_iter(&s)
    {
        if !["default", "range", "super", "truncate"].contains(&&m[1])
            && !LARAVEL_HELPERS.contains(&&m[1])
        {
            return Err(format!("関数 `{}()` は未対応", &m[1]));
        }
    }
    s = php_dicts(&s);
    // Jinja に無い書き方が残ったら、壊れたテンプレートにせず TODO にする
    let bare: String = split_quoted(&s).into_iter().filter(|(q, _)| !q).map(|(_, t)| t).collect();
    if bare.contains('?') || bare.contains('\\') || bare.contains("instanceof") || bare.contains("new ")
        || crate::util::rxc(r"\((?:object|int|string|bool|array|float)\)\s*[\w$]").unwrap().is_match(&bare)
    {
        return Err("`?`・名前空間・`instanceof`・`new` を含む式は未対応".into());
    }
    // 代入(`=`)と連想配列の `=>` も Jinja の式には書けない
    let ops = bare.replace("==", "").replace("!=", "").replace("<=", "").replace(">=", "");
    if ops.contains('=') {
        return Err("代入や `=>` を含む式は未対応".into());
    }
    if s.contains("::") || s.contains('$') {
        return Err("`::` や未対応の `$` を含む式は未対応".into());
    }
    Ok(crate::util::rxc(r" {2,}")
        .unwrap()
        .replace_all(s.trim(), " ")
        .to_string())
}

/// 引用符の外の `['k' => v]` を `{'k': v}` にする(キーの無い要素は PHP と同じく 0, 1, … を振る)
fn php_dicts(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut c: Vec<String> = chars.iter().map(|x| x.to_string()).collect();
    // (開き括弧, その位置, 要素ごとの(始まり, `=>` の位置))
    let mut open: Vec<(char, usize, Vec<(usize, Option<usize>)>)> = vec![];
    let mut q = None::<char>;
    for (i, &ch) in chars.iter().enumerate() {
        if let Some(qc) = q {
            if ch == qc && chars[i - 1] != '\\' {
                q = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => q = Some(ch),
            '[' | '(' | '{' => open.push((ch, i, vec![(i + 1, None)])),
            ',' => {
                if let Some(top) = open.last_mut() {
                    top.2.push((i + 1, None));
                }
            }
            '=' if chars.get(i + 1) == Some(&'>') => {
                if let Some(item) = open.last_mut().and_then(|t| t.2.last_mut()) {
                    item.1 = Some(i);
                }
            }
            ']' | ')' | '}' => {
                let Some((kind, start, items)) = open.pop() else {
                    continue;
                };
                if kind != '[' || items.iter().all(|x| x.1.is_none()) {
                    continue;
                }
                c[start] = "{".into();
                c[i] = "}".into();
                let mut next = 0;
                for (from, arrow) in items {
                    match arrow {
                        Some(a) => {
                            c[a] = ":".into();
                            c[a + 1] = String::new();
                        }
                        None => {
                            let first = (from..i).find(|&k| !chars[k].is_whitespace());
                            if let Some(k) = first {
                                c[k] = format!("{next}: {}", c[k]);
                                next += 1;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    c.concat().replace(" :", ":")
}

#[cfg(test)]
mod dict_tests {
    #[test]
    fn php_arrays_become_dicts_or_stay_lists() {
        let f = super::php_dicts;
        assert_eq!(f("['a' => 1, 'b' => [x, y]]"), "{'a': 1, 'b': [x, y]}");
        assert_eq!(f("[book, f(a, b) => 1, ]"), "{0: book, f(a, b): 1, }");
        assert_eq!(f("['=>', z]"), "['=>', z]");
    }
}

fn line_of(src: &str, at: usize) -> usize {
    src[..at.min(src.len())].matches('\n').count() + 1
}

fn matching_paren(s: &str, open: usize) -> Option<usize> {
    let (mut depth, mut q) = (0i32, None::<char>);
    for (off, ch) in s[open..].char_indices() {
        if let Some(qc) = q {
            if ch == qc {
                q = None;
            }
        } else if ch == '\'' || ch == '"' {
            q = Some(ch);
        } else if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(open + off);
            }
        }
    }
    None
}

fn split_top_commas(s: &str) -> Vec<String> {
    let (mut v, mut cur, mut depth, mut q) = (vec![], String::new(), 0i32, None::<char>);
    for ch in s.chars() {
        if let Some(qc) = q {
            cur.push(ch);
            if ch == qc {
                q = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => {
                q = Some(ch);
                cur.push(ch);
            }
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(ch);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(ch);
            }
            ',' if depth == 0 => v.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

fn unquote(s: &str) -> String {
    s.trim().trim_matches(|c| c == '\'' || c == '"').to_string()
}

/// `['a' => $x, 'b' => 2]` → Jinja の `with a=x, b=2` 用の `a=x, b=2`
fn with_pairs(arr: &str) -> Result<String, String> {
    let a = arr.trim();
    let inner = a
        .strip_prefix('[')
        .and_then(|x| x.strip_suffix(']'))
        .ok_or("配列でない")?;
    let mut parts = vec![];
    for it in split_top_commas(inner) {
        let (k, v) = it.split_once("=>").ok_or("キー付きでない配列")?;
        parts.push(format!("{}={}", unquote(k), jexpr(v)?));
    }
    Ok(parts.join(", "))
}

/// 無名の Blade コンポーネント `<x-alert type="error">本文</x-alert>` → `{% with %}{% set slot %}..{% endset %}{% include %}{% endwith %}`
fn convert_components(src: &str, name: &str, warn: &mut Vec<String>) -> String {
    let attr = crate::util::rxc(r#"(:?)([\w-]+)\s*=\s*"([^"]*)""#).unwrap();
    let tag = crate::util::rxc(r"(?s)<x-([\w.-]+)((?:\s+[^<>]*?)?)\s*(/>|>)").unwrap();
    let slot =
        crate::util::rxc(r#"(?s)<x-slot(?::(\w+)|\s+name="(\w+)")\s*>(.*?)</x-slot(?::\w+)?>"#).unwrap();
    let mut s = src.to_string();
    for _ in 0..50 {
        let Some(m) = tag.captures(&s) else { break };
        let whole = m.get(0).unwrap();
        let cname = m[1].to_string();
        if cname == "slot" {
            break;
        }
        let selfclose = &m[3] == "/>";
        let mut pairs: Vec<String> = vec![];
        let mut attrs: Vec<String> = vec![];
        let mut failed: Option<String> = None;
        for a in attr.captures_iter(&m[2]) {
            let key = a[2].replace('-', "_");
            let val = a[3].trim();
            let v = if &a[1] == ":" {
                match jexpr(val) {
                    Ok(j) => Some(j),
                    Err(e) => {
                        failed = Some(e);
                        None
                    }
                }
            } else if val.starts_with("{{") && val.ends_with("}}") && val.matches("{{").count() == 1
            {
                Some(val[2..val.len() - 2].trim().to_string())
            } else {
                Some(format!("{:?}", val))
            };
            if let Some(v) = v {
                attrs.push(format!("{:?}: {v}", &a[2]));
                pairs.push(format!("{key}={v}"));
            }
        }
        let line = line_of(&s, whole.start());
        let (start, wend) = (whole.start(), whole.end());
        let (end, body) = if selfclose {
            (wend, String::new())
        } else {
            let close = format!("</x-{cname}>");
            match s[wend..].find(&close) {
                Some(c) => (wend + c + close.len(), s[wend..wend + c].to_string()),
                None => {
                    warn.push(format!("{name}:{line} <x-{cname}>: 閉じタグが無い"));
                    s.replace_range(start..wend, &format!("{{# TODO(pl2pl): <x-{cname}> #}}"));
                    continue;
                }
            }
        };
        if let Some(why) = failed {
            warn.push(format!("{name}:{line} <x-{cname}>: {why}"));
            s.replace_range(start..end, &format!("{{# TODO(pl2pl): <x-{cname}> #}}"));
            continue;
        }
        let mut sets = String::new();
        let mut rest = body.clone();
        for sl in slot.captures_iter(&body) {
            let n = sl.get(1).or(sl.get(2)).map(|x| x.as_str()).unwrap_or("");
            sets.push_str(&format!("{{% set {n} %}}{}{{% endset %}}", &sl[3]));
            rest = rest.replace(sl.get(0).unwrap().as_str(), "");
        }
        if !selfclose {
            sets.push_str(&format!("{{% set slot %}}{}{{% endset %}}", rest.trim()));
        }
        let t = format!("components/{}.html", cname.replace('.', "/"));
        if !attrs.is_empty() {
            pairs.push(format!("attributes={{{}}}", attrs.join(", ")));
        }
        let with = if pairs.is_empty() {
            String::new()
        } else {
            format!("{} ", pairs.join(", "))
        };
        s.replace_range(
            start..end,
            &format!("{{% with {with}%}}{sets}{{% include \"{t}\" %}}{{% endwith %}}"),
        );
    }
    s
}

/// `$a = 1; $b = $a + 1; $i++; $s .= 'x';` → `{% set a = 1 %}{% set b = a + 1 %}{% set i = i + 1 %}{% set s = s ~ 'x' %}`。
/// 代入と `++` `--` `+=` `-=` `*=` `/=` `.=` 以外の文が1つでもあれば None(全体を TODO にする)。
fn php_sets(code: &str) -> Option<String> {
    let assign = crate::util::rxc(r"(?s)^\$(\w+)\s*=\s*(.+)$").unwrap();
    let step = crate::util::rxc(r"^\$(\w+)\s*(\+\+|--)$").unwrap();
    let compound = crate::util::rxc(r"(?s)^\$(\w+)\s*([-+*/.])=\s*(.+)$").unwrap();
    let mut out = String::new();
    for st in code.split(';').map(|x| x.trim()).filter(|x| !x.is_empty()) {
        if let Some(c) = step.captures(st) {
            out.push_str(&format!(
                "{{% set {0} = {0} {1} 1 %}}",
                &c[1],
                if &c[2] == "++" { "+" } else { "-" }
            ));
        } else if let Some(c) = compound.captures(st) {
            let op = if &c[2] == "." { "~" } else { &c[2] };
            out.push_str(&format!(
                "{{% set {0} = {0} {op} ({1}) %}}",
                &c[1],
                jexpr(&c[3]).ok()?
            ));
        } else {
            let c = assign.captures(st)?;
            out.push_str(&format!("{{% set {} = {} %}}", &c[1], jexpr(&c[2]).ok()?));
        }
    }
    Some(out)
}

/// クラスで作る Blade の部品(`app/View/Components/Alert.php`)の、画面に効く部分。
#[derive(Debug, Clone, PartialEq)]
pub struct ClassComp {
    pub class: String,
    /// 部品のテンプレートの置き場所(`components/alert.html`、`render()` が `view('x.y')` を返すなら `x/y.html`)
    pub template: String,
    /// コンストラクタの引数(名前, Jinja2 の既定値。既定値が無い/変換できないときは None)
    pub props: Vec<(String, Option<String>)>,
}

fn kebab(s: &str) -> String {
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            o.push('-');
        }
        o.extend(c.to_lowercase());
    }
    o
}

/// PHP のファイルから、`View/Components/` の下にある `extends Component` のクラスを集める。
pub fn collect_class_components(
    files: &[(String, String)],
    warn: &mut Vec<String>,
) -> Vec<ClassComp> {
    let cls = crate::util::rxc(r"class\s+(\w+)\s+extends\s+Component\b").unwrap();
    let ctor = crate::util::rxc(r"function\s+__construct\s*\(([^)]*)\)").unwrap();
    let render_view =
        crate::util::rxc(r#"function\s+render\s*\([^)]*\)[^{]*\{[^}]*?view\(\s*['"]([\w.\-]+)['"]"#)
            .unwrap();
    let mut out = vec![];
    for (path, src) in files {
        let p = path.replace('\\', "/");
        let Some(i) = p.find("View/Components/") else {
            continue;
        };
        let Some(c) = cls.captures(src) else { continue };
        let rel = p[i + "View/Components/".len()..].trim_end_matches(".php");
        let tag = rel.split('/').map(kebab).collect::<Vec<_>>().join(".");
        let template = match render_view.captures(src) {
            Some(r) => format!("{}.html", r[1].replace('.', "/")),
            None => format!("components/{}.html", tag.replace('.', "/")),
        };
        let mut props = vec![];
        if let Some(k) = ctor.captures(src) {
            for prm in split_top_commas(&k[1])
                .iter()
                .filter(|x| !x.trim().is_empty())
            {
                let (decl, def) = match prm.split_once('=') {
                    Some((a, b)) => (a.to_string(), Some(b.trim().to_string())),
                    None => (prm.clone(), None),
                };
                let Some(v) = crate::util::rxc(r"\$(\w+)").unwrap().captures(&decl) else {
                    continue;
                };
                let dj = def.and_then(|d| jexpr(&d).ok());
                props.push((v[1].to_string(), dj));
            }
        }
        let methods = crate::util::rxc(r"public\s+function\s+(\w+)\s*\(")
            .unwrap()
            .captures_iter(src)
            .map(|m| m[1].to_string())
            .filter(|m| m != "__construct" && m != "render")
            .count();
        if methods > 0 {
            warn.push(format!("{path}: クラス部品 {} の公開メソッド {methods} 個は変換していません(テンプレートの `{{{{ $メソッド() }}}}` は TODO のまま)", &c[1]));
        }
        out.push(ClassComp {
            class: c[1].to_string(),
            template,
            props,
        });
    }
    out
}

/// クラス部品の引数を、テンプレートの先頭に `_props`(属性として出さない名前)と既定値として足す。
pub fn apply_class_component(text: &str, cc: &ClassComp) -> String {
    if cc.props.is_empty() {
        return text.to_string();
    }
    let names: Vec<String> = cc.props.iter().map(|(n, _)| format!("{n:?}")).collect();
    let mut head = String::new();
    if !text.contains("{% set _props") {
        head.push_str(&format!("{{% set _props = [{}] %}}", names.join(", ")));
    }
    for (n, d) in &cc.props {
        if let Some(d) = d {
            head.push_str(&format!("{{% set {n} = {n}|default({d}) %}}"));
        }
    }
    format!("{head}{text}")
}

/// `$attributes` の使い方を Jinja2 へ(呼び出し側が渡した `attributes` 辞書を使う)。`@props`/クラス部品に宣言した名前(`_props`)は属性として出さない。
/// 対応: `{{ $attributes }}`、`->merge([...])`(class は呼び出し側の値と空白でつなぐ。ほかは呼び出し側に無いときだけ既定値。値は文字列か、変換できる式)、
/// `->class([...])`(class だけ。文字列の並び)、`->only([...])`、`->except([...])`。それ以外の形は触らず、あとの処理が TODO として残す。
fn convert_attributes(src: &str) -> String {
    let plain = crate::util::rxc(r"\{\{\s*\$attributes\s*\}\}").unwrap();
    let call =
        crate::util::rxc(r"(?s)\{\{\s*\$attributes->(merge|class|only|except)\(\s*\[(.*?)\]\s*\)\s*\}\}")
            .unwrap();
    let pair = crate::util::rxc(r#"(?s)^\s*['"]([\w-]+)['"]\s*=>\s*(.+?)\s*$"#).unwrap();
    let quoted = crate::util::rxc(r#"^['"]([^'"{}]*)['"]$"#).unwrap();
    let key_list = |raw: &str| -> Option<Vec<String>> {
        let ks: Vec<String> = split_top_commas(raw)
            .iter()
            .filter(|x| !x.trim().is_empty())
            .map(|x| x.trim().trim_matches(|c| c == '\'' || c == '"').to_string())
            .collect();
        if ks
            .iter()
            .all(|k| crate::util::rxc(r"^[\w-]+$").unwrap().is_match(k))
        {
            Some(ks)
        } else {
            None
        }
    };
    // 属性を出すループ。`only` は指定した名前だけ、それ以外は _props と `skip`(別に出した名前)を除く
    let rest_loop = |only: Option<&[String]>, skip: &[String]| {
        let mut cond = String::new();
        match only {
            Some(ks) => cond.push_str(&format!(
                " if k in [{}]",
                ks.iter()
                    .map(|k| format!("'{k}'"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            None => {
                cond.push_str(" if k not in (_props|default([]))");
                for k in skip {
                    cond.push_str(&format!(" and k != '{k}'"));
                }
            }
        }
        format!("{{% for k, v in (attributes|default({{}})).items(){cond} %}} {{{{ k }}}}=\"{{{{ v }}}}\"{{% endfor %}}")
    };
    let s = plain
        .replace_all(src, |_: &regex::Captures| rest_loop(None, &[]))
        .to_string();
    call.replace_all(&s, |c: &regex::Captures| {
        let (kind, inner) = (&c[1], &c[2]);
        match kind {
            "only" | "except" => match key_list(inner) {
                Some(ks) if kind == "only" => rest_loop(Some(&ks), &[]),
                Some(ks) => rest_loop(None, &ks),
                None => c[0].to_string(),
            },
            "class" => {
                // class(['a', 'b']) は文字列の並び。キー付き(条件つき)は未対応
                let items: Vec<String> = split_top_commas(inner).iter().filter(|x| !x.trim().is_empty()).map(|x| x.trim().to_string()).collect();
                if items.is_empty() || !items.iter().all(|x| quoted.is_match(x)) {
                    return c[0].to_string();
                }
                let v = items.iter().map(|x| quoted.captures(x).unwrap()[1].to_string()).collect::<Vec<_>>().join(" ");
                format!(" class=\"{v}{{% if (attributes|default({{}})).get('class') %}} {{{{ attributes.class }}}}{{% endif %}}\"{}", rest_loop(None, &["class".to_string()]))
            }
            _ => {
                // merge: 値は文字列か、jexpr で変換できる式
                let mut out = String::new();
                let mut skip: Vec<String> = vec![];
                for it in split_top_commas(inner).iter().filter(|x| !x.trim().is_empty()) {
                    let Some(p) = pair.captures(it) else { return c[0].to_string() };
                    let (k, rhs) = (p[1].to_string(), p[2].trim().to_string());
                    let dv = match quoted.captures(&rhs) {
                        Some(q) => q[1].to_string(),
                        None => match jexpr(&rhs) {
                            Ok(j) => format!("{{{{ {j} }}}}"),
                            Err(_) => return c[0].to_string(),
                        },
                    };
                    if k == "class" {
                        out.push_str(&format!(" class=\"{dv}{{% if (attributes|default({{}})).get('class') %}} {{{{ attributes.class }}}}{{% endif %}}\""));
                    } else {
                        out.push_str(&format!("{{% if '{k}' in (attributes|default({{}})) %}} {k}=\"{{{{ attributes['{k}'] }}}}\"{{% else %}} {k}=\"{dv}\"{{% endif %}}"));
                    }
                    skip.push(k);
                }
                out.push_str(&rest_loop(None, &skip));
                out
            }
        }
    })
    .to_string()
}

pub fn convert(src: &str, name: &str, warn: &mut Vec<String>) -> String {
    // `@verbatim` の中身は一切変換しない(`{% raw %}` にする)
    let mut raw: Vec<String> = vec![];
    let src = crate::util::rxc(r"(?s)@verbatim\b(.*?)@endverbatim\b")
        .unwrap()
        .replace_all(src, |c: &regex::Captures| {
            raw.push(c[1].to_string());
            format!("\u{1}raw{}\u{1}", raw.len() - 1)
        })
        .to_string();
    // `@{{ … }}` は画面(JavaScript)側の波括弧、`@@name` は文字の `@name`。どちらも変換しない
    let src = crate::util::rxc(r"(?s)@(\{\{.*?\}\}|\{!!.*?!!\})")
        .unwrap()
        .replace_all(&src, |c: &regex::Captures| {
            raw.push(c[1].to_string());
            format!("\u{1}raw{}\u{1}", raw.len() - 1)
        })
        .to_string();
    let src = crate::util::rxc(r"@@(\w+)")
        .unwrap()
        .replace_all(&src, "\u{2}$1")
        .to_string();
    let src = &convert_attributes(&src);
    // 1) コメント・出力
    let s = crate::util::rxc(r"(?s)\{\{--(.*?)--\}\}")
        .unwrap()
        .replace_all(src, "{#$1#}")
        .to_string();
    let echo_raw = crate::util::rxc(r"(?s)\{!!(.*?)!!\}").unwrap();
    let mut errs: Vec<(usize, String)> = vec![];
    let s2 = echo_raw
        .replace_all(&s, |c: &regex::Captures| match jexpr(&c[1]) {
            Ok(j) => format!("{{{{ {j}|safe }}}}"),
            Err(why) => {
                errs.push((0, format!("{{!! {} !!}}: {why}", c[1].trim())));
                format!("{{# TODO(pl2pl): {{!! {} !!}} #}}", c[1].trim())
            }
        })
        .to_string();
    let echo = crate::util::rxc(r"(?s)\{\{([^#].*?)\}\}").unwrap();
    let s3 = echo
        .replace_all(&s2, |c: &regex::Captures| {
            let inner = &c[1];
            if inner.trim_start().starts_with('-') {
                return c[0].to_string();
            }
            match jexpr(inner) {
                Ok(j) => format!("{{{{ {j} }}}}"),
                Err(why) => {
                    errs.push((0, format!("{{{{ {} }}}}: {why}", inner.trim())));
                    format!("{{# TODO(pl2pl): {{{{ {} }}}} #}}", inner.trim())
                }
            }
        })
        .to_string();
    for (_, e) in &errs {
        warn.push(format!("{name}: {e}"));
    }
    // 2) ディレクティブ
    let s3 = convert_components(&s3, name, warn);
    let known = crate::util::rxc(r"@(\w+)").unwrap();
    let todo_names = [
        "php",
        "endphp",
        "can",
        "endcan",
        "cannot",
        "endcannot",
        "component",
        "endcomponent",
        "slot",
        "endslot",
        "livewire",
        "dd",
        "dump",
        "use",
        "inject",
        "while",
        "endwhile",
        "csrf",
        "method",
        "vite",
    ];
    let mut out = String::new();
    let mut i = 0;
    let mut stack: Vec<&str> = vec![]; // "forelse" / "other"
    let mut pushed: std::collections::HashSet<String> = std::collections::HashSet::new();
    while i < s3.len() {
        let Some(m) = known.find_at(&s3, i) else {
            out.push_str(&s3[i..]);
            break;
        };
        // メールアドレス(直前が英数字)や `@@` は対象外
        let prev = s3[..m.start()].chars().last();
        let dname = m.as_str()[1..].to_string();
        if prev
            .map(|c| c.is_alphanumeric() || c == '@' || c == '.')
            .unwrap_or(false)
        {
            out.push_str(&s3[i..m.end()]);
            i = m.end();
            continue;
        }
        out.push_str(&s3[i..m.start()]);
        let after = m.end();
        // `@if (条件)` のように空白を空けて書ける(引数を取る命令だけ)
        let takes_arg = matches!(
            dname.as_str(),
            "if" | "elseif" | "unless" | "foreach" | "forelse" | "for" | "isset" | "empty"
                | "include" | "section" | "yield" | "push" | "prepend" | "stack" | "extends"
                | "switch" | "case" | "can" | "lang" | "class" | "selected" | "checked" | "style"
                | "required" | "readonly" | "disabled" | "error" | "each" | "env" | "choice"
                | "includeWhen" | "includeUnless" | "includeIf" | "includeFirst" | "pushIf" | "pushOnce" | "session"
                | "hasSection" | "sectionMissing" | "continue" | "break" | "hasstack" | "hasStack"
        );
        let gap = if takes_arg {
            s3[after..].len() - s3[after..].trim_start_matches([' ', '\t']).len()
        } else {
            0
        };
        let has_paren = s3[after + gap..].starts_with('(');
        let after = if has_paren { after + gap } else { after };
        let (arg, mut end) = if has_paren {
            match matching_paren(&s3, after) {
                Some(c) => (s3[after + 1..c].to_string(), c + 1),
                None => (String::new(), after),
            }
        } else {
            (String::new(), after)
        };
        let line = line_of(&s3, m.start());
        macro_rules! fail {
            ($why:expr) => {{
                warn.push(format!("{name}:{line} @{dname}: {}", $why));
                out.push_str(&format!("{{# TODO(pl2pl): @{dname}({}) #}}", arg.trim()));
            }};
        }
        match dname.as_str() {
            "if" | "elseif" | "unless" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&match dname.as_str() {
                        "if" => format!("{{% if {j} %}}"),
                        "elseif" => format!("{{% elif {j} %}}"),
                        _ => format!("{{% if not ({j}) %}}"),
                    });
                    if dname != "elseif" {
                        stack.push("other");
                    }
                }
                Err(why) => {
                    fail!(&why);
                    // 条件が変換できなくても @else / @endif と対になる形は保つ(中身は出さない側に倒す)
                    out.push_str(if dname == "elseif" {
                        "{% elif false %}"
                    } else {
                        "{% if false %}"
                    });
                    if dname != "elseif" {
                        stack.push("other");
                    }
                }
            },
            "else" => out.push_str("{% else %}"),
            "endif" | "endunless" | "endisset" | "endempty" => {
                stack.pop();
                out.push_str("{% endif %}");
            }
            "isset" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&format!("{{% if {j} is defined and {j} is not none %}}"));
                    stack.push("other");
                }
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% if false %}");
                    stack.push("other");
                }
            },
            "foreach" | "forelse" => {
                if stack.iter().any(|k| *k == "for" || *k == "forelse") {
                    out.push_str("{% set parent_loop = loop %}");
                }
                let re = crate::util::rxc(r"^\s*(.+?)\s+as\s+\$(\w+)(?:\s*=>\s*\$(\w+))?\s*$").unwrap();
                match re.captures(&arg).map(|c| {
                    (
                        jexpr(&c[1]),
                        c[2].to_string(),
                        c.get(3).map(|x| x.as_str().to_string()),
                    )
                }) {
                    Some((Ok(list), a, None)) => {
                        out.push_str(&format!("{{% for {a} in {list} %}}"))
                    }
                    Some((Ok(list), k, Some(v))) => {
                        out.push_str(&format!("{{% for {k}, {v} in {list}.items() %}}"))
                    }
                    Some((Err(why), _, _)) => {
                        fail!(&why);
                        // @endforeach / @empty と対になる形は保つ(中身は出さない)
                        out.push_str("{% for _ in [] %}");
                        continue_with(&mut stack, if dname == "forelse" { "forelse" } else { "other" });
                        i = end;
                        continue;
                    }
                    None => {
                        fail!("`$配列 as $要素` の形でない");
                        // @endforeach / @empty と対になる形は保つ(中身は出さない)
                        out.push_str("{% for _ in [] %}");
                        continue_with(&mut stack, if dname == "forelse" { "forelse" } else { "other" });
                        i = end;
                        continue;
                    }
                }
                stack.push(if dname == "forelse" {
                    "forelse"
                } else {
                    "for"
                });
            }
            "empty" if !has_paren && stack.last() == Some(&"forelse") => out.push_str("{% else %}"),
            "empty" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&format!("{{% if not {j} %}}"));
                    stack.push("other");
                }
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% if false %}");
                    stack.push("other");
                }
            },
            "endforeach" | "endforelse" | "endfor" => {
                stack.pop();
                out.push_str("{% endfor %}");
            }
            "for" => {
                let re = crate::util::rxc(r"^\s*\$(\w+)\s*=\s*(\d+)\s*;\s*\$(\w+)\s*(<|<=)\s*([^;]+?)\s*;\s*\$(\w+)\+\+\s*$").unwrap();
                match re.captures(&arg) {
                    Some(c) if c[1] == c[3] && c[1] == c[6] => match jexpr(&c[5]) {
                        Ok(hi) => {
                            let hi = if &c[4] == "<=" {
                                format!("({hi}) + 1")
                            } else {
                                hi
                            };
                            out.push_str(&format!(
                                "{{% for {} in range({}, {}) %}}",
                                &c[1], &c[2], hi
                            ));
                            stack.push("other");
                        }
                        Err(why) => {
                            fail!(&why);
                            out.push_str("{% for _ in [] %}");
                            stack.push("other");
                        }
                    },
                    _ => {
                        fail!("単純な `for ($i = 0; $i < n; $i++)` 以外は未対応");
                        out.push_str("{% for _ in [] %}");
                        stack.push("other");
                    }
                }
            }
            "extends" => out.push_str(&format!(
                "{{% extends \"{}\" %}}",
                template_name(&unquote(&arg))
            )),
            "include" | "includeIf" => {
                let parts = split_top_commas(&arg);
                let t = template_name(&unquote(parts.first().map(|x| x.as_str()).unwrap_or("")));
                match parts.get(1).map(|a| with_pairs(a)) {
                    None => out.push_str(&format!("{{% include \"{t}\" %}}")),
                    Some(Ok(p)) => out.push_str(&format!(
                        "{{% with {p} %}}{{% include \"{t}\" %}}{{% endwith %}}"
                    )),
                    Some(Err(why)) => fail!(&why),
                }
            }
            "section" => {
                let parts = split_top_commas(&arg);
                if parts.len() == 2 {
                    match jexpr(&parts[1]) {
                        Ok(v) => out.push_str(&format!(
                            "{{% block {} %}}{{{{ {v} }}}}{{% endblock %}}",
                            block_name(&parts[0])
                        )),
                        Err(why) => fail!(&why),
                    }
                } else {
                    out.push_str(&format!("{{% block {} %}}", block_name(&arg)));
                }
            }
            "endsection" | "show" | "stop" | "append" => out.push_str("{% endblock %}"),
            "yield" => {
                let parts = split_top_commas(&arg);
                let def = parts
                    .get(1)
                    .map(|d| {
                        jexpr(d)
                            .map(|j| format!("{{{{ {j} }}}}"))
                            .unwrap_or_default()
                    })
                    .unwrap_or_default();
                out.push_str(&format!(
                    "{{% block {} %}}{def}{{% endblock %}}",
                    block_name(parts.first().map(|x| x.as_str()).unwrap_or(""))
                ));
            }
            "parent" => out.push_str("{{ super() }}"),
            "props" => {
                let inner = arg
                    .trim()
                    .strip_prefix('[')
                    .and_then(|x| x.strip_suffix(']'))
                    .unwrap_or("");
                let names: Vec<String> = split_top_commas(inner)
                    .iter()
                    .map(|it| {
                        format!(
                            "{:?}",
                            unquote(it.split_once("=>").map(|x| x.0).unwrap_or(it))
                        )
                    })
                    .collect();
                out.push_str(&format!("{{% set _props = [{}] %}}", names.join(", ")));
                for it in split_top_commas(inner) {
                    if let Some((k, v)) = it.split_once("=>") {
                        match jexpr(v) {
                            Ok(j) => out.push_str(&format!(
                                "{{% set {k} = {k}|default({j}) %}}",
                                k = unquote(k)
                            )),
                            Err(why) => fail!(&why),
                        }
                    }
                }
            }
            "stack" => out.push_str(&format!(
                "{{% block stack_{} %}}{{% endblock %}}",
                block_name(&arg)
            )),
            "push" | "prepend" | "pushOnce" => {
                let parts = split_top_commas(&arg);
                let n = block_name(parts.first().map(|x| x.as_str()).unwrap_or(""));
                // `@push('name', 値)` は1行で閉じる
                if parts.len() == 2 && pushed.insert(n.clone()) {
                    let v = match jexpr(&parts[1]) {
                        Ok(v) => format!("{{{{ {v} }}}}"),
                        Err(why) => {
                            fail!(&why);
                            String::new()
                        }
                    };
                    out.push_str(&format!("{{% block stack_{n} %}}{{{{ super() }}}}{v}{{% endblock %}}"));
                } else if pushed.insert(n.clone()) {
                    out.push_str(&format!("{{% block stack_{n} %}}{{{{ super() }}}}"));
                } else {
                    fail!(
                        "同じスタックへの2回目の @push は未対応(Jinja2 のブロックは名前が1つだけ)"
                    );
                    out.push_str("{% block stack_dup_unsupported %}");
                }
            }
            "endpush" | "endprepend" => out.push_str("{% endblock %}"),
            "auth" | "guest" => {
                warn.push(format!("{name}:{line} @{dname}: 簡易判定(Authorization ヘッダーの有無)。本物の認証へ差し替えること"));
                let c = if dname == "auth" {
                    "request.headers.get('authorization')"
                } else {
                    "not request.headers.get('authorization')"
                };
                out.push_str(&format!("{{% if {c} %}}"));
                stack.push("other");
            }
            "can" | "cannot" | "canany" => {
                // 権限判定は本物の認可(Gate/Policy)の代わりに request.state.abilities(文字列の一覧)を見る。無ければ全て拒否。
                let names: Vec<String> = crate::util::rxc(r#"['"]([^'"]+)['"]"#)
                    .unwrap()
                    .captures_iter(&arg)
                    .map(|c| c[1].to_string())
                    .collect();
                let names = if dname == "canany" {
                    names
                } else {
                    names.into_iter().take(1).collect()
                };
                if names.is_empty() {
                    fail!("権限名が文字列でないため変換できません");
                    out.push_str("{% if false %}");
                } else {
                    warn.push(format!("{name}:{line} @{dname}: 簡易判定(request.state.abilities に権限名の一覧を入れる。無ければ全て拒否)。Gate/Policy へ差し替えること"));
                    let has: Vec<String> = names
                        .iter()
                        .map(|n| format!("'{n}' in request.state.abilities"))
                        .collect();
                    let c = if dname == "cannot" {
                        format!("not ({})", has.join(" or "))
                    } else {
                        has.join(" or ")
                    };
                    out.push_str(&format!("{{% if {c} %}}"));
                }
                stack.push("other");
            }
            "endauth" | "endguest" | "endswitch" | "endcan" | "endcannot" | "endcanany" => {
                stack.pop();
                out.push_str("{% endif %}");
            }
            "switch" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&format!("{{% set _sw = {j} %}}{{% if false %}}"));
                    stack.push("switch");
                }
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% if false %}");
                    stack.push("other");
                }
            },
            "case" => match jexpr(&arg) {
                Ok(j) => out.push_str(&format!("{{% elif _sw == {j} %}}")),
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% elif false %}");
                }
            },
            "default" => out.push_str("{% else %}"),
            "break" | "continue" => {
                // switch の `@break` は不要。ループの中なら Jinja の loopcontrols を使う
                let in_switch = stack.iter().rev().find(|k| **k != "other") == Some(&"switch");
                if dname == "break" && in_switch {
                } else if arg.trim().is_empty() {
                    out.push_str(&format!("{{% {dname} %}}"));
                } else {
                    match jexpr(&arg) {
                        Ok(j) => out.push_str(&format!("{{% if {j} %}}{{% {dname} %}}{{% endif %}}")),
                        Err(why) => fail!(&why),
                    }
                }
            }
            "error" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&format!("{{% if errors.has({j}) %}}{{% set message = errors.first({j}) %}}"));
                    stack.push("other");
                }
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% if false %}");
                    stack.push("other");
                }
            },
            "session" => match jexpr(&arg) {
                Ok(j) => {
                    out.push_str(&format!("{{% if session().has({j}) %}}{{% set value = session().get({j}) %}}"));
                    stack.push("other");
                }
                Err(why) => {
                    fail!(&why);
                    out.push_str("{% if false %}");
                    stack.push("other");
                }
            },
            "env" | "production" => {
                let want = if dname == "production" { Ok("'production'".to_string()) } else { jexpr(&arg) };
                match want {
                    Ok(j) => out.push_str(&format!("{{% if app_env({j}) %}}")),
                    Err(why) => {
                        fail!(&why);
                        out.push_str("{% if false %}");
                    }
                }
                stack.push("other");
            }
            "enderror" | "endsession" | "endenv" | "endproduction" => {
                stack.pop();
                out.push_str("{% endif %}");
            }
            // Jinja は同じ部品を何度読んでもよいので、囲みだけ外す
            "once" | "endonce" => {}
            "hasSection" | "sectionMissing" => {
                let not = if dname == "sectionMissing" { "not " } else { "" };
                out.push_str(&format!("{{% if {not}(self.{} is defined) %}}", block_name(&arg)));
                stack.push("other");
            }
            "hasstack" | "hasStack" => {
                let name = block_name(&format!("'stack_{}'", arg.trim().trim_matches(['\'', '"'])));
                out.push_str(&format!("{{% if self.{name} is defined and self.{name}()|trim %}}"));
                stack.push("other");
            }
            "class" | "style" => match jexpr(&arg) {
                Ok(j) => out.push_str(&format!("{{{{ blade_{dname}({j}) }}}}")),
                Err(why) => fail!(&why),
            },
            "lang" | "choice" => {
                let args: Result<Vec<String>, String> = split_top_commas(&arg).iter().map(|a| jexpr(a)).collect();
                let f = if dname == "lang" { "trans" } else { "trans_choice" };
                match args {
                    Ok(a) => out.push_str(&format!("{{{{ {f}({}) }}}}", a.join(", "))),
                    Err(why) => fail!(&why),
                }
            }
            "each" => {
                let p = split_top_commas(&arg);
                match (p.get(1).map(|x| jexpr(x)), p.len()) {
                    (Some(Ok(list)), 3 | 4) => {
                        let t = template_name(&unquote(&p[0]));
                        let item = unquote(&p[2]);
                        let other = p.get(3).map(|v| format!("{{% else %}}{{% include \"{}\" %}}", template_name(&unquote(v)))).unwrap_or_default();
                        out.push_str(&format!("{{% for {item} in {list} %}}{{% include \"{t}\" %}}{other}{{% endfor %}}"));
                    }
                    _ => fail!("`@each(画面, 一覧, 名前)` の形でない"),
                }
            }
            "includeFirst" => {
                // Jinja の include は一覧を渡すと最初に見つかったものを使う
                let p = split_top_commas(&arg);
                let names: Vec<String> = crate::util::rxc(r#"['"]([^'"]+)['"]"#)
                    .unwrap()
                    .captures_iter(p.first().map(|x| x.as_str()).unwrap_or(""))
                    .map(|c| format!("\"{}\"", template_name(&c[1])))
                    .collect();
                match p.get(1).map(|a| with_pairs(a)) {
                    None if !names.is_empty() => out.push_str(&format!("{{% include [{}] %}}", names.join(", "))),
                    Some(Ok(d)) if !names.is_empty() => out.push_str(&format!(
                        "{{% with {d} %}}{{% include [{}] %}}{{% endwith %}}",
                        names.join(", ")
                    )),
                    _ => fail!("`@includeFirst([画面…], 値)` の形でない"),
                }
            }
            "includeWhen" | "includeUnless" => {
                let p = split_top_commas(&arg);
                let cond = p.first().map(|x| jexpr(x));
                let data = p.get(2).map(|a| with_pairs(a));
                match (cond, data) {
                    (Some(Ok(c)), data) if p.len() >= 2 && !matches!(data, Some(Err(_))) => {
                        let c = if dname == "includeUnless" { format!("not ({c})") } else { c };
                        let inc = format!("{{% include \"{}\" %}}", template_name(&unquote(&p[1])));
                        let inc = match data {
                            Some(Ok(d)) => format!("{{% with {d} %}}{inc}{{% endwith %}}"),
                            _ => inc,
                        };
                        out.push_str(&format!("{{% if {c} %}}{inc}{{% endif %}}"));
                    }
                    _ => fail!("条件か値が変換できません"),
                }
            }
            "pushIf" => {
                let p = split_top_commas(&arg);
                let c = p.first().map(|x| jexpr(x)).and_then(Result::ok).unwrap_or_else(|| {
                    fail!("条件が変換できないので中身は出さない");
                    "false".to_string()
                });
                let n = block_name(p.get(1).map(|x| x.as_str()).unwrap_or(""));
                out.push_str(&format!("{{% block stack_{n} %}}{{{{ super() }}}}{{% if {c} %}}"));
                pushed.insert(n);
            }
            "endPushIf" => out.push_str("{% endif %}{% endblock %}"),
            "endPushOnce" => out.push_str("{% endblock %}"),
            "checked" | "selected" | "disabled" | "required" | "readonly" => match jexpr(&arg) {
                Ok(j) => out.push_str(&format!("{{{{ '{dname}' if {j} else '' }}}}")),
                Err(why) => fail!(&why),
            },
            "json" => match jexpr(&arg) {
                Ok(j) => out.push_str(&format!("{{{{ {j}|tojson }}}}")),
                Err(why) => fail!(&why),
            },
            "csrf" | "method" => {
                warn.push(format!("{name}:{line} @{dname}: FastAPI に CSRF/メソッド偽装の仕組みは無いため出力しない(必要なら別途実装)"));
                out.push_str(&format!("{{# pl2pl: @{dname} は出力しない #}}"));
            }
            "php" => {
                // `@php($x = 1)` / `@php $a = 1; $b = $a + 1; @endphp`。代入だけなら `{% set %}` にする
                let (code, new_end) = if has_paren {
                    (arg.clone(), end)
                } else {
                    match s3[end..].find("@endphp") {
                        Some(k) => (s3[end..end + k].to_string(), end + k + "@endphp".len()),
                        None => (String::new(), end),
                    }
                };
                match php_sets(&code) {
                    Some(sets) if !code.trim().is_empty() => {
                        out.push_str(&sets);
                        end = new_end;
                    }
                    _ => {
                        fail!("代入以外の PHP コードは変換できません");
                        // PHP のコードを画面の文字として出さない(ブロックごと飛ばす)
                        end = new_end;
                    }
                }
            }
            n if todo_names.contains(&n) => fail!("未対応のディレクティブ"),
            _ => {
                // @media など Blade でないもの
                out.push_str(&s3[m.start()..end.max(m.end())]);
            }
        }
        i = end.max(m.end());
    }
    for (n, r) in raw.iter().enumerate() {
        out = out.replace(&format!("\u{1}raw{n}\u{1}"), &format!("{{% raw %}}{r}{{% endraw %}}"));
    }
    out.replace('\u{2}', "@")
}

fn continue_with(stack: &mut Vec<&'static str>, kind: &'static str) {
    // 変換に失敗した開始ディレクティブでも、対応する終了を数え違えないように積んでおく
    stack.push(kind);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacks_auth_switch() {
        let mut w = vec![];
        let o = convert("@push('js')<a>@endpush @stack('js') @auth yes @endauth @switch($n) @case(1) one @break @default other @endswitch <i @checked($on)> @json($x)", "t", &mut w);
        assert!(
            o.contains("{% block stack_js %}{{ super() }}<a>{% endblock %}"),
            "{o}"
        );
        assert!(o.contains("{% block stack_js %}{% endblock %}"), "{o}");
        assert!(
            o.contains("{% if request.headers.get('authorization') %} yes {% endif %}"),
            "{o}"
        );
        assert!(
            o.contains("{% set _sw = n %}{% if false %}")
                && o.contains("{% elif _sw == 1 %}")
                && o.contains("{% else %}"),
            "{o}"
        );
        assert!(
            o.contains("{{ 'checked' if on else '' }}") && o.contains("{{ x|tojson }}"),
            "{o}"
        );
        let mut w2 = vec![];
        convert("@push('a')x@endpush @push('a')y@endpush", "t", &mut w2);
        assert!(w2.iter().any(|x| x.contains("2回目")), "{w2:?}");
    }

    #[test]
    fn can_family() {
        let mut w = vec![];
        let o = convert(
            "@can('edit', $p) a @endcan @cannot('x') b @endcannot @canany(['p','q']) c @endcanany",
            "t",
            &mut w,
        );
        assert!(
            o.contains("{% if 'edit' in request.state.abilities %} a {% endif %}"),
            "{o}"
        );
        assert!(
            o.contains("not ('x' in request.state.abilities)")
                && o.contains("'p' in request.state.abilities or 'q' in request.state.abilities"),
            "{o}"
        );
    }

    #[test]
    fn components() {
        let mut w = vec![];
        let o = convert("<x-alert type=\"error\" :n=\"$count\" label=\"{{ $l }}\">Hi <b>x</b></x-alert><x-forms.input name=\"a\" />", "t", &mut w);
        assert!(o.contains("{% with type=\"error\", n=count, label=l, attributes={\"type\": \"error\", \"n\": count, \"label\": l} %}{% set slot %}Hi <b>x</b>{% endset %}{% include \"components/alert.html\" %}{% endwith %}"), "{o}");
        assert!(o.contains("{% with name=\"a\", attributes={\"name\": \"a\"} %}{% include \"components/forms/input.html\" %}{% endwith %}"), "{o}");
        let p = convert(
            "@props(['type' => 'info'])<p class=\"{{ $type }}\">{{ $slot }}</p>",
            "c",
            &mut w,
        );
        assert!(
            p.contains("{% set type = type|default('info') %}")
                && p.contains("{{ slot }}")
                && p.contains("{% set _props = [\"type\"] %}"),
            "{p}"
        );
        let a = convert("@props(['type'])<div {{ $attributes->merge(['class' => 'box', 'role' => 'x']) }}>{{ $attributes }}</div>", "c", &mut w);
        assert!(a.contains("class=\"box{% if (attributes|default({})).get('class') %} {{ attributes.class }}{% endif %}\"") && a.contains("{% if 'role' in (attributes|default({})) %}") && a.contains("k not in (_props|default([]))") && !a.contains("TODO"), "{a}");
        let o2 = convert("<i {{ $attributes->only(['id']) }}></i><b {{ $attributes->except(['id']) }}></b><u {{ $attributes->class(['p', 'q']) }}></u><s {{ $attributes->merge(['title' => $t]) }}></s>", "c", &mut w);
        assert!(
            o2.contains("if k in ['id']")
                && o2.contains("k != 'id'")
                && o2.contains("class=\"p q{% if")
                && o2.contains("title=\"{{ t }}\"")
                && !o2.contains("TODO"),
            "{o2}"
        );
    }

    #[test]
    fn basic_blade() {
        let mut w = vec![];
        let src = "@extends('layouts.app')\n@section('content')\n<h1>{{ $title }}</h1>\n@foreach($users as $u)\n<p>{{ $u->name }} {!! $u->bio !!}</p>\n@endforeach\n@if(count($users) > 0 && $show)\nyes\n@else\nno\n@endif\n@endsection\n";
        let o = convert(src, "x.blade.php", &mut w);
        assert!(o.contains("{% extends \"layouts/app.html\" %}"), "{o}");
        assert!(o.contains("{% block content %}") && o.contains("{% endblock %}"));
        assert!(
            o.contains("{{ title }}")
                && o.contains("{{ u.name }}")
                && o.contains("{{ u.bio|safe }}")
        );
        assert!(o.contains("{% for u in users %}") && o.contains("{% endfor %}"));
        assert!(o.contains("{% if (users|length) > 0 and show %}"), "{o}");
        assert!(w.is_empty(), "{w:?}");
    }
    #[test]
    fn forelse_and_todo() {
        let mut w = vec![];
        let o = convert(
            "@forelse($a as $k => $v){{ $k }}@empty none @endforelse @php echo 1; @endphp a@b.com",
            "y",
            &mut w,
        );
        assert!(
            o.contains("{% for k, v in a.items() %}")
                && o.contains("{% else %}")
                && o.contains("{% endfor %}"),
            "{o}"
        );
        assert!(o.contains("TODO(pl2pl): @php") && o.contains("a@b.com"));
        let ph = convert(
            "@php $a = 1; $b = $a + 2; @endphp{{ $b }} @php($c = 'x'){{ $c }}",
            "p",
            &mut w,
        );
        assert!(
            ph.contains("{% set a = 1 %}{% set b = a + 2 %}")
                && ph.contains("{% set c = 'x' %}")
                && !ph.contains("TODO"),
            "{ph}"
        );
        let pc = convert(
            "@php $i = 1; $i++; $i += 4; $s = 'a'; $s .= 'b'; @endphp",
            "p",
            &mut w,
        );
        assert!(
            pc.contains("{% set i = i + 1 %}{% set i = i + (4) %}")
                && pc.contains("{% set s = s ~ ('b') %}")
                && !pc.contains("TODO"),
            "{pc}"
        );
        assert!(!w.is_empty());
        assert_eq!(
            out_path("resources/views/users/index.blade.php"),
            "users/index.html"
        );
    }

    #[test]
    fn spaced_if_hyphen_block_and_collection_count() {
        let mut w = vec![];
        let o = convert("@if ($errors->count() > 1) a @endif\n@stack('inline-scripts')", "t", &mut w);
        assert!(o.contains("{% if (errors|length) > 1 %} a {% endif %}"), "{o}");
        assert!(o.contains("{% block stack_inline_scripts %}{% endblock %}"), "{o}");
        let o = convert("@if (Route::has('login')) a @else b @endif", "t", &mut w);
        assert!(o.contains("{% if false %} a {% else %}") && o.contains("{% endif %}"), "{o}");
    }
}

#[cfg(test)]
mod balance_tests {
    #[test]
    fn failed_or_inline_directives_stay_balanced() {
        let mut w = vec![];
        let src = "@push('body-class', 'x ')\n@foreach(Foo::all() as $a)\n@endforeach\n@isset(Foo::x())\ny\n@endisset\n@if($a instanceof \\A\\B)\n@endif\n@if($a?->b())\n@endif";
        let o = super::convert(src, "t", &mut w);
        for (a, b) in [("{% block", "{% endblock"), ("{% for", "{% endfor"), ("{% if", "{% endif")] {
            assert_eq!(o.matches(a).count(), o.matches(b).count(), "{a}: {o}");
        }
        assert!(!o.contains("instanceof \\A\\B %}") && !o.contains("?."), "{o}");
    }
}

#[cfg(test)]
mod directive_tests {
    #[test]
    fn documented_blade_directives_convert() {
        let src = "@verbatim {{ n }} @if @endverbatim\n@error('e') {{ $message }} @enderror\n@foreach($a as $b) @continue($b) @break($b > 1) @endforeach\n@class(['p', 'b' => $a])\n@includeWhen($a, 'v.x', ['k' => 1])\n@each('v.i', $jobs, 'job')\n@env('local') x @endenv\n@lang('m.w') @required($a)\n@pushIf($a, 's') z @endPushIf";
        let mut w = vec![];
        let o = super::convert(src, "t", &mut w);
        assert!(!o.contains("TODO") && !o.contains('@') || o.contains("{% raw %} {{ n }} @if {% endraw %}"), "{o} {w:?}");
        assert!(!o.contains("TODO"), "{o}");
    }
}

#[cfg(test)]
mod php_block_tests {
    #[test]
    fn untranslatable_php_is_not_printed_and_loop_props_map() {
        let mut w = vec![];
        let o = super::convert("@php\n  secret_call($k);\n@endphp\n@foreach($a as $b) {{ $loop->count }} {{ $loop->even }} @endforeach", "t", &mut w);
        assert!(!o.contains("secret_call($k);\n") && !o.contains("@endphp"), "{o}");
        assert!(o.contains("{{ loop.length }}") && o.contains("(loop.index is even)"), "{o}");
    }
}

#[cfg(test)]
mod docs_tests {
    #[test]
    fn blade_docs_escapes_loops_and_include_first() {
        let mut w = vec![];
        let src = "@@if(x) @{{ name }}\n@foreach($a as $x)@foreach($x as $y){{ $loop->parent->index }}@endforeach@endforeach\n@includeFirst(['a.b', 'c'])\n@empty($q) e @endempty";
        let o = super::convert(src, "t", &mut w);
        assert!(o.contains("@if(x) {% raw %}{{ name }}{% endraw %}"), "{o}");
        assert!(o.contains("{% set parent_loop = loop %}{% for y in x %}{{ parent_loop.index0 }}"), "{o}");
        assert!(o.contains("{% include [\"a/b.html\", \"c.html\"] %}"), "{o} {w:?}");
        assert!(o.ends_with("{% if not q %} e {% endif %}"), "{o}");
        assert_eq!(super::jexpr("'a:'.$u->slug.'}'").unwrap(), "'a:' ~ u.slug ~ '}'");
    }
}
