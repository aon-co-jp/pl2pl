//! 共通の中間表現(IR)の試作(サーバー側・ルートだけ)。
//! 入力側(フロントエンド)は言語ごとにルートを `Endpoint` に直し、出力側(バックエンド)は `Endpoint` から書き出す。
//! こうすると、入力 N 種 × 出力 M 種の組み合わせを N+M 個の部品で作れる。いまの入力は PHP、出力は JSON と OpenAPI。
use crate::php::Route;

#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub verb: String,
    pub path: String,
    pub name: String,
    pub middleware: Vec<String>,
    pub source: String,
    pub line: usize,
    /// 型つきの引数("id: int" の形)。空なら パスから推測する
    pub params: Vec<String>,
    /// FastAPI の `dependencies=[Depends(..)]` に入れる名前
    pub deps: Vec<String>,
    /// 関数の本体
    pub body: Body,
}

/// モデル(テーブル・列・リレーション)。入力側(Eloquent 等)が作り、出力側(SQLAlchemy 等)が書き出す。
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub name: String,
    pub table: String,
    pub cols: Vec<(String, &'static str)>,
    pub rels: Vec<Relation>,
}

/// リレーション。kind は hasMany / hasOne / belongsTo / belongsToMany / morphMany / morphOne / morphTo / morphToMany。
#[derive(Debug, Clone, PartialEq)]
pub struct Relation {
    pub name: String,
    pub kind: String,
    pub related: String,
    pub fk: String, // hasMany/hasOne: 相手側の列、belongsTo: 自分側の列、belongsToMany: 中間表の自分側の列
    pub other_fk: String, // belongsToMany: 中間表の相手側の列
    pub pivot: String,
    pub type_col: String, // morphToMany: 中間表の「型」列(例 taggable_type)。それ以外は空
    pub type_val: String, // morphToMany: 保存する型の値(持ち主のクラス名)
}

/// テンプレート(画面)。入力側(Blade)が `name`(論理名: users/index.html)と中身を作り、出力側が書き出す。
/// 中身は変換済みの Jinja2 で、分からない所は `{# TODO(pl2pl): ... #}` として残る(ノード木までは作っていない)。
#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub name: String,
    pub source: String,
    pub text: String,
}

/// 入力側: Blade(`*.blade.php`)
pub fn from_blade(
    files: &[(String, String)],
    classes: &[crate::blade::ClassComp],
    warn: &mut Vec<String>,
) -> Vec<Template> {
    files
        .iter()
        .map(|(n, src)| {
            let name = crate::blade::out_path(n);
            let mut text = crate::blade::convert(src, n, warn);
            if let Some(cc) = classes.iter().find(|c| c.template == name) {
                text = crate::blade::apply_class_component(&text, cc);
            }
            Template {
                name,
                source: n.clone(),
                text,
            }
        })
        .collect()
}

/// ミドルウェア(FastAPI の `Depends` にする依存)。コードは変換済みの Python。
#[derive(Debug, Clone, PartialEq)]
pub struct Middleware {
    pub name: String,
    pub code: String,
}

/// 関数の本体。変換できたら Python の行、できなければ理由つきの TODO(黙って落とさない)。
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    Todo(String),
    Python(Vec<String>),
}

/// 入力側: PHP(Laravel / Symfony)
pub fn from_php(routes: &[Route]) -> Vec<Endpoint> {
    routes
        .iter()
        .map(|r| Endpoint {
            verb: r.verb.to_lowercase(),
            path: r.path.clone(),
            name: r.handler.clone(),
            middleware: r.mw.clone(),
            source: r.src.clone(),
            line: r.line,
            params: vec![],
            deps: vec![],
            body: Body::Todo(format!("{}:{}", r.src, r.line)),
        })
        .collect()
}

pub(crate) fn ep(verb: &str, path: &str, name: &str, src: &str, line: usize) -> Endpoint {
    Endpoint {
        verb: verb.to_lowercase(),
        path: path.to_string(),
        name: name.to_string(),
        middleware: vec![],
        source: src.to_string(),
        line,
        params: vec![],
        deps: vec![],
        body: Body::Todo(format!("{src}:{line}")),
    }
}

fn line_of(text: &str, pos: usize) -> usize {
    text[..pos].matches('\n').count() + 1
}

/// 入力側: Python(Flask の `@app.route` / `@bp.route`、FastAPI の `@app.get` など)
pub fn from_python(files: &[(String, String)]) -> Vec<Endpoint> {
    let re = regex::Regex::new(
        r#"@\w+\.(route|get|post|put|patch|delete)\(\s*['"]([^'"]+)['"]([^)]*)\)\s*
\s*(?:async\s+)?def\s+(\w+)"#,
    )
    .unwrap();
    let methods = regex::Regex::new(r#"methods\s*=\s*\[([^\]]*)\]"#).unwrap();
    let mut v = vec![];
    for (name, t) in files.iter().filter(|(n, _)| n.ends_with(".py")) {
        for c in re.captures_iter(t) {
            let line = line_of(t, c.get(0).unwrap().start());
            let path = c[2].replace('<', "{").replace('>', "}");
            if &c[1] == "route" {
                let ms: Vec<String> = methods
                    .captures(&c[3])
                    .map(|m| {
                        m[1].split(',')
                            .map(|x| {
                                x.trim()
                                    .trim_matches(|ch| ch == '\'' || ch == '"')
                                    .to_string()
                            })
                            .filter(|x| !x.is_empty())
                            .collect()
                    })
                    .unwrap_or_else(|| vec!["GET".into()]);
                for m in ms {
                    v.push(ep(&m, &path, &c[4], name, line));
                }
            } else {
                v.push(ep(&c[1], &path, &c[4], name, line));
            }
        }
    }
    v
}

/// 入力側: Java(Spring の `@GetMapping("/x")` など、クラスの `@RequestMapping("/base")` を前に付ける)
pub fn from_java(files: &[(String, String)]) -> Vec<Endpoint> {
    let base_re = regex::Regex::new(r#"@RequestMapping\(\s*(?:value\s*=\s*)?"([^"]*)"[^)]*\)\s*(?:@\w+(?:\([^)]*\))?\s*)*(?:public\s+)?class"#).unwrap();
    let re = regex::Regex::new(r#"@(Get|Post|Put|Patch|Delete)Mapping(?:\(\s*(?:value\s*=\s*|path\s*=\s*)?"([^"]*)"[^)]*\))?\s*(?:@\w+(?:\([^)]*\))?\s*)*public\s+[\w<>\[\], ?]+\s+(\w+)\s*\("#).unwrap();
    let mut v = vec![];
    for (name, t) in files.iter().filter(|(n, _)| n.ends_with(".java")) {
        let base = base_re
            .captures(t)
            .map(|c| c[1].trim_end_matches('/').to_string())
            .unwrap_or_default();
        for c in re.captures_iter(t) {
            let sub = c.get(2).map(|m| m.as_str()).unwrap_or("");
            let path = format!(
                "{}{}{}",
                base,
                if sub.is_empty() || sub.starts_with('/') {
                    ""
                } else {
                    "/"
                },
                sub
            );
            let path = if path.is_empty() {
                "/".to_string()
            } else {
                path
            };
            v.push(ep(
                &c[1],
                &path,
                &c[3],
                name,
                line_of(t, c.get(0).unwrap().start()),
            ));
        }
    }
    v
}

/// 入力側: Java の JAX-RS(`@Path` + `@GET` など)・Servlet(`@WebServlet` + `doGet` など)・Spark(`get("/x", ...)`)
pub fn from_java_other(files: &[(String, String)]) -> Vec<Endpoint> {
    let class_path = regex::Regex::new(
        r#"@Path\(\s*"([^"]*)"\s*\)\s*(?:@\w+(?:\([^)]*\))?\s*)*(?:public\s+)?(?:class|interface)"#,
    )
    .unwrap();
    let jaxrs = regex::Regex::new(r#"@(GET|POST|PUT|PATCH|DELETE)\s*(?:@Path\(\s*"([^"]*)"\s*\)\s*)?(?:@\w+(?:\([^)]*\))?\s*)*public\s+[\w<>\[\], ?.]+\s+(\w+)\s*\("#).unwrap();
    let jaxrs_rev = regex::Regex::new(r#"@Path\(\s*"([^"]*)"\s*\)\s*@(GET|POST|PUT|PATCH|DELETE)\s*(?:@\w+(?:\([^)]*\))?\s*)*public\s+[\w<>\[\], ?.]+\s+(\w+)\s*\("#).unwrap();
    let servlet =
        regex::Regex::new(r#"@WebServlet\(\s*(?:urlPatterns\s*=\s*|value\s*=\s*)?\{?\s*"([^"]*)""#)
            .unwrap();
    let do_m = regex::Regex::new(r#"void\s+do(Get|Post|Put|Delete|Patch)\s*\("#).unwrap();
    let spark =
        regex::Regex::new(r#"(?m)^\s*(get|post|put|patch|delete)\(\s*"([^"]+)"\s*,"#).unwrap();
    let join = |base: &str, sub: &str| {
        let s = sub.trim_matches('/');
        let p = format!(
            "{}{}{}",
            base.trim_end_matches('/'),
            if s.is_empty() { "" } else { "/" },
            s
        );
        if p.is_empty() {
            "/".to_string()
        } else if p.starts_with('/') {
            p
        } else {
            format!("/{p}")
        }
    };
    let mut v = vec![];
    for (name, t) in files.iter().filter(|(n, _)| n.ends_with(".java")) {
        let base = class_path
            .captures(t)
            .map(|c| c[1].to_string())
            .unwrap_or_default();
        let mut seen: Vec<usize> = vec![];
        for c in jaxrs_rev.captures_iter(t) {
            let m = c.get(0).unwrap();
            seen.push(m.start());
            v.push(ep(
                &c[2],
                &join(&base, &c[1]),
                &c[3],
                name,
                line_of(t, m.start()),
            ));
        }
        for c in jaxrs.captures_iter(t) {
            let m = c.get(0).unwrap();
            // `@Path` が先に付いている形は上で拾い済み(同じメソッドを二重に数えない)
            let before = &t[m.start().saturating_sub(80)..m.start()];
            if before.contains("@Path(")
                && before.trim_end().ends_with(')')
                && jaxrs_rev.is_match(&t[m.start().saturating_sub(80)..m.end()])
            {
                continue;
            }
            let sub = c.get(2).map(|x| x.as_str()).unwrap_or("");
            v.push(ep(
                &c[1],
                &join(&base, sub),
                &c[3],
                name,
                line_of(t, m.start()),
            ));
        }
        if let Some(c) = servlet.captures(t) {
            for d in do_m.captures_iter(t) {
                v.push(ep(
                    &d[1],
                    &c[1],
                    &format!("do{}", &d[1]),
                    name,
                    line_of(t, d.get(0).unwrap().start()),
                ));
            }
        }
        for c in spark.captures_iter(t) {
            let p = regex::Regex::new(r":(\w+)")
                .unwrap()
                .replace_all(&c[2], "{$1}")
                .to_string();
            v.push(ep(
                &c[1],
                &p,
                "lambda",
                name,
                line_of(t, c.get(0).unwrap().start()),
            ));
        }
    }
    v
}

/// パスの `{id}` / `{int:id}` / `{id?}` を、きれいなパス(`{id}`)と引数の一覧(名前, 型)に分ける
pub fn split_params(path: &str) -> (String, Vec<(String, &'static str)>) {
    let re = regex::Regex::new(r"\{(?:(int|float|str|string|path|uuid):)?(\w+)\??(?::[^}]*)?\}")
        .unwrap();
    let mut ps = vec![];
    let clean = re.replace_all(path, |c: &regex::Captures| {
        let ty = match c.get(1).map(|m| m.as_str()) {
            Some("int") => "integer",
            Some("float") => "number",
            _ => "string",
        };
        ps.push((c[2].to_string(), ty));
        format!("{{{}}}", &c[2])
    });
    (clean.to_string(), ps)
}

fn q(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// 出力側 1: そのままの JSON
pub fn to_json(eps: &[Endpoint]) -> String {
    let items: Vec<String> = eps
        .iter()
        .map(|e| format!("  {{\"verb\": {}, \"path\": {}, \"name\": {}, \"middleware\": [{}], \"source\": {}, \"line\": {}}}", q(&e.verb), q(&e.path), q(&e.name), e.middleware.iter().map(|m| q(m)).collect::<Vec<_>>().join(", "), q(&e.source), e.line))
        .collect();
    format!("[\n{}\n]\n", items.join(",\n"))
}

/// 出力側 2: OpenAPI 3 の骨組み(`{id}` 形式のパス。本体の型は分からないので説明にだけ元の場所を書く)
pub fn to_openapi(eps: &[Endpoint]) -> String {
    // OpenAPI では、引数の名前や型の書き方だけが違うパスは同じパス。1 つにまとめ、名前は最初のものを使う
    let shape = |p: &str| {
        p.split('/')
            .map(|s| if s.starts_with('{') { "{}" } else { s })
            .collect::<Vec<_>>()
            .join("/")
    };
    let normal = |p: &str| {
        let p = split_params(p).0;
        if p.starts_with('/') {
            p
        } else {
            format!("/{p}")
        }
    };
    let mut paths: Vec<(String, Vec<&Endpoint>)> = vec![];
    for e in eps.iter().filter(|e| {
        ["get", "post", "put", "patch", "delete", "head", "options"].contains(&e.verb.as_str())
    }) {
        let path = normal(&e.path);
        match paths.iter_mut().find(|(p, _)| shape(p) == shape(&path)) {
            Some((_, v)) => v.push(e),
            None => paths.push((path, vec![e])),
        }
    }
    let body: Vec<String> = paths
        .iter()
        .map(|(p, v)| {
            let names: Vec<String> = split_params(p).1.into_iter().map(|x| x.0).collect();
            let mut verbs: Vec<&str> = vec![];
            let mut ops: Vec<String> = vec![];
            for e in v {
                if verbs.contains(&e.verb.as_str()) {
                    continue;
                }
                verbs.push(&e.verb);
                // 同じ操作が複数の場所にあるときは、全部の場所を説明に残す
                let places: Vec<String> = v.iter().filter(|x| x.verb == e.verb).map(|x| format!("{}:{}", x.source, x.line)).collect();
                let types = split_params(&e.path).1;
                let mut done: Vec<&String> = vec![];
                let mut params: Vec<String> = vec![];
                for (i, n) in names.iter().enumerate() {
                    if !done.contains(&n) {
                        done.push(n);
                        let kind = types.get(i).map(|x| x.1).unwrap_or("string");
                        params.push(format!("{{\"name\": {}, \"in\": \"path\", \"required\": true, \"schema\": {{\"type\": \"{}\"}}}}", q(n), kind));
                    }
                }
                ops.push(format!("      {}: {{\"summary\": {}, \"description\": {}, \"parameters\": [{}], \"responses\": {{\"200\": {{\"description\": \"OK\"}}}}}}", q(&e.verb), q(&e.name), q(&places.join(", ")), params.join(", ")));
            }
            format!("    {}: {{\n{}\n    }}", q(p), ops.join(",\n"))
        })
        .collect();
    format!("{{\n  \"openapi\": \"3.0.3\",\n  \"info\": {{\"title\": \"pl2pl ir\", \"version\": \"0.1.0\"}},\n  \"paths\": {{\n{}\n  }}\n}}\n", body.join(",\n"))
}

/// 関数名にできる形へ直し、予約語・重複を避ける
pub fn unique_name(raw: &str, used: &mut Vec<String>) -> String {
    const KW: &[&str] = &[
        "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class",
        "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
        "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
        "try", "while", "with", "yield",
    ];
    let mut base: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if base.is_empty() || base.starts_with(|c: char| c.is_ascii_digit()) {
        base = format!("route_{base}");
    }
    if KW.contains(&base.as_str()) {
        base.push('_');
    }
    let mut name = base.clone();
    let mut n = 2;
    while used.contains(&name) {
        name = format!("{base}_{n}");
        n += 1;
    }
    used.push(name.clone());
    name
}

/// 出力側 3(共通): 1 本のルートを FastAPI の関数にする。PHP 変換もこれを通る。
pub fn emit_fastapi_route(e: &Endpoint, fname: &str) -> String {
    let ps = split_params(&e.path).1;
    let path = crate::ir_skel::fastapi_path(e);
    let mut args: Vec<String> = if e.params.is_empty() {
        ps.iter()
            .map(|(p, t)| {
                format!(
                    "{p}: {}",
                    match *t {
                        "integer" => "int",
                        "number" => "float",
                        _ => "str",
                    }
                )
            })
            .collect()
    } else {
        e.params.clone()
    };
    if args.is_empty() && e.params.is_empty() {
        args = vec![];
    }
    let deps = if e.deps.is_empty() {
        String::new()
    } else {
        format!(
            ", dependencies=[{}]",
            e.deps
                .iter()
                .map(|d| format!("Depends({d})"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    let body = match &e.body {
        Body::Python(lines) => lines
            .iter()
            .map(|l| {
                format!(
                    "    {l}
"
                )
            })
            .collect::<String>(),
        Body::Todo(why) if why.contains(':') && e.params.is_empty() => format!(
            "    # TODO(pl2pl): 本体は未変換です({why})
    raise NotImplementedError
"
        ),
        Body::Todo(why) => format!(
            "    # PHP: {why} ({} {})
    raise NotImplementedError(\"TODO(pl2pl): {why} を移植する\")
",
            e.verb.to_uppercase(),
            e.path
        ),
    };
    format!(
        "

@app.{}({}{deps})
def {}({}):
{}",
        e.verb,
        q(&path),
        fname,
        args.join(", "),
        body
    )
}

/// 出力側 3: FastAPI の骨組み。本体が IR に無ければ 501 と元の場所を返す(黙って作り話をしない)。
/// 同じ関数名は連番にし、固定のパスを引数つきより先に登録する。
pub fn to_fastapi(eps: &[Endpoint]) -> String {
    // 雛形の中の名前は、ルートの関数名に使わせない
    let mut used: Vec<String> = [
        "app",
        "guard",
        "todo",
        "FastAPI",
        "Request",
        "JSONResponse",
        "MAX_BODY",
    ]
    .map(String::from)
    .to_vec();
    let mut routes: Vec<((bool, usize, usize), String)> = vec![];
    for e in eps
        .iter()
        .filter(|e| ["get", "post", "put", "patch", "delete"].contains(&e.verb.as_str()))
    {
        let name = unique_name(&e.name, &mut used);
        let text = match &e.body {
            Body::Python(_) => emit_fastapi_route(e, &name),
            Body::Todo(why) => {
                let ps = split_params(&e.path).1;
                let path = crate::ir_skel::fastapi_path(e);
                // Python の引数名にできないパス引数は、関数の引数にしない
                let args: Vec<String> = ps
                    .iter()
                    .filter(|(p, _)| unique_name(p, &mut vec![]) == *p)
                    .map(|(p, t)| {
                        format!(
                            "{p}: {}",
                            match *t {
                                "integer" => "int",
                                "number" => "float",
                                _ => "str",
                            }
                        )
                    })
                    .collect();
                let place: String = format!("{}:{}", e.source, e.line)
                    .chars()
                    .filter(|c| !c.is_control())
                    .collect();
                let why: String = why.chars().filter(|c| !c.is_control()).collect();
                format!("\n\n@app.{}({})\ndef {name}({}):\n    # TODO(pl2pl): 本体は未変換です({why})\n    return todo({})\n", e.verb, q(&path), args.join(", "), q(&place))
            }
        };
        // 複数の区切りに一致するルートは最後に登録する
        let path = crate::ir_skel::fastapi_path(e);
        routes.push((crate::ir_skel::route_order(&path), text));
    }
    routes.sort_by_key(|r| r.0);
    include_str!("templates/fastapi_ir.py").to_string()
        + &routes.into_iter().map(|r| r.1).collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn python_and_java_frontends() {
        let py = vec![(
            "app.py".to_string(),
            "@app.route('/u/<int:id>', methods=['GET', 'POST'])
def u(id):
    pass
@app.post('/x')
async def x():
    pass
"
            .to_string(),
        )];
        let e = from_python(&py);
        assert_eq!(e.len(), 3, "{e:?}");
        assert!(
            e.iter()
                .any(|x| x.verb == "post" && x.path == "/u/{int:id}"),
            "{e:?}"
        );
        let jv = vec![(
            "C.java".to_string(),
            "@RestController
@RequestMapping(\"/api/users\")
public class C {
  @GetMapping(\"/{id}\")
  public User get(@PathVariable Long id) { return null; }
  @PostMapping
  public User add() { return null; }
}
"
            .to_string(),
        )];
        let e = from_java(&jv);
        assert!(
            e.iter()
                .any(|x| x.verb == "get" && x.path == "/api/users/{id}"),
            "{e:?}"
        );
        assert!(
            e.iter().any(|x| x.verb == "post" && x.path == "/api/users"),
            "{e:?}"
        );
    }

    #[test]
    fn java_jaxrs_servlet_spark() {
        let f = |n: &str, t: &str| vec![(n.to_string(), t.to_string())];
        let e = from_java_other(&f(
            "R.java",
            "@Path(\"/items\")
public class R {
 @GET
 @Path(\"{id}\")
 public String one(int id) { return \"\"; }
 @POST
 public int add(String b) { return 1; }
}
",
        ));
        assert!(
            e.iter().any(|x| x.verb == "get" && x.path == "/items/{id}"),
            "{e:?}"
        );
        assert!(
            e.iter().any(|x| x.verb == "post" && x.path == "/items"),
            "{e:?}"
        );
        assert_eq!(e.len(), 2, "{e:?}");
        let e = from_java_other(&f(
            "S.java",
            "@WebServlet(\"/hello\")
public class S extends HttpServlet {
 protected void doGet(HttpServletRequest a, HttpServletResponse b) {}
 protected void doPost(HttpServletRequest a, HttpServletResponse b) {}
}
",
        ));
        assert!(
            e.iter().any(|x| x.verb == "get" && x.path == "/hello")
                && e.iter().any(|x| x.verb == "post"),
            "{e:?}"
        );
        let e = from_java_other(&f(
            "A.java",
            "class A { void m() {
  get(\"/hi/:name\", (req, res) -> \"x\");
  post(\"/add\", (req, res) -> 1);
}}
",
        ));
        assert!(
            e.iter().any(|x| x.path == "/hi/{name}")
                && e.iter().any(|x| x.verb == "post" && x.path == "/add"),
            "{e:?}"
        );
    }

    #[test]
    fn fastapi_backend() {
        let eps = vec![
            ep("get", "/u/{int:id}", "show", "a.py", 3),
            ep("post", "/u", "show", "a.py", 9),
            ep("delete", "/x", "9bad-name", "a.py", 12),
            ep("get", "/l", "lambda", "a.py", 15),
        ];
        let f = to_fastapi(&eps);
        assert!(
            f.find("@app.get(\"/l\")").unwrap() < f.find("@app.get(\"/u/{id:int}\")").unwrap()
                && f.contains("return todo(\"a.py:3\")"),
            "{f}"
        );
        assert!(
            f.contains("@app.get(\"/u/{id:int}\")")
                && f.contains("def show(id: int):")
                && f.contains("def show_2():")
                && f.contains("def route_9bad_name():")
                && f.contains("def lambda_():"),
            "{f}"
        );
    }

    #[test]
    fn openapi_merges_same_paths() {
        let o = to_openapi(&[
            ep("get", "/u/{int:id}", "a", "a.py", 1),
            ep("get", "/u/{n}", "b", "a.py", 4),
            ep("post", "/u/{id}", "c", "a.py", 7),
        ]);
        assert_eq!(o.matches("\"/u/{id}\"").count(), 1, "{o}");
        assert!(
            o.contains("a.py:1, a.py:4") && !o.contains("\"{n}\"") && !o.contains("\"n\""),
            "{o}"
        );
    }

    #[test]
    fn path_params() {
        let (p, ps) = split_params("/u/{int:id}/p/{slug}/{opt?}");
        assert_eq!(p, "/u/{id}/p/{slug}/{opt}");
        assert_eq!(
            ps,
            vec![
                ("id".to_string(), "integer"),
                ("slug".to_string(), "string"),
                ("opt".to_string(), "string")
            ]
        );
        let o = to_openapi(&[ep("get", "/u/{int:id}", "u", "a.py", 1)]);
        assert!(
            o.contains("\"/u/{id}\"")
                && o.contains("\"in\": \"path\"")
                && o.contains("\"integer\""),
            "{o}"
        );
    }

    #[test]
    fn php_to_ir_to_openapi() {
        let files = vec![("routes/web.php".to_string(), "<?php\nRoute::get('/users/{id}', fn($id) => $id);\nRoute::post('/users', fn() => 1);\n".to_string())];
        let mut w = vec![];
        let eps = from_php(&crate::php::extract(&files, &mut w));
        assert!(
            eps.iter()
                .any(|e| e.verb == "get" && e.path.contains("{id}")),
            "{eps:?}"
        );
        let j = to_json(&eps);
        assert!(j.contains("\"verb\": \"post\""), "{j}");
        let o = to_openapi(&eps);
        assert!(
            o.contains("\"openapi\": \"3.0.3\"") && o.contains("\"post\""),
            "{o}"
        );
    }
}
