//! `pl2pl ir` の入力側(追加分): Ruby(Rails / Sinatra)・Perl(Mojolicious::Lite / Dancer2)・
//! Node.js(Express / NestJS)・Go(Gin / Echo / Fiber / chi / net/http)・Rust(axum / Actix / Rocket / Poem)・
//! C#(ASP.NET Core)・F#(Giraffe / Saturn / Falco)・C++ と VC++(Crow / Drogon / Oat++ / cpp-httplib)・
//! Mojo / RMojo(デコレーター形式)・Django の `urls.py`・React Router・Next.js・Reaxt・Connect / gRPC の `.proto`
//! (RPoem / RPoRea の呼び出し)。取り出すのは**ルート(メソッドとパス)だけ**で、本体は TODO。
//! 行単位の正規表現による検出なので、動的に組み立てるルートは拾えない。読めないと分かる書き方は警告にする。
use crate::ir::{ep, Endpoint};
use regex::Regex;

/// 対象の拡張子。
pub const EXTENSIONS: &[&str] = &[
    "rb", "pl", "pm", "js", "mjs", "cjs", "ts", "jsx", "tsx", "vue", "go", "rs", "cs", "fs", "cpp",
    "cc", "cxx", "hpp", "h", "mojo", "🔥", "proto",
];

pub fn from_files(files: &[(String, String)], warn: &mut Vec<String>) -> Vec<Endpoint> {
    let mut v = vec![];
    for (name, text) in files {
        let slashed = format!("/{name}");
        if slashed.contains("/vendor/") || name.ends_with(".d.ts") || name.ends_with(".min.js") {
            continue;
        }
        match name.rsplit('.').next().unwrap_or("") {
            "rb" => ruby(name, text, &mut v, warn),
            "pl" | "pm" => perl(name, text, &mut v, warn),
            "vue" => {
                nuxt_file(name, &mut v);
                jquery_calls(name, text, &mut v);
            }
            "js" | "mjs" | "cjs" | "ts" | "jsx" | "tsx" => {
                jquery_calls(name, text, &mut v);
                if !nuxt_server(name, text, &mut v, warn) && !next_file(name, text, &mut v, warn) {
                    node(name, text, &mut v, warn);
                    react_router(name, text, &mut v, warn);
                }
            }
            "fs" => fsharp(name, text, &mut v, warn),
            "cpp" | "cc" | "cxx" | "hpp" | "h" => cxx(name, text, &mut v, warn),
            "mojo" | "🔥" => mojo(name, text, &mut v),
            "proto" => proto(name, text, &mut v, warn),
            "py" => django(name, text, &mut v, warn),
            "go" => go(name, text, &mut v, warn),
            "rs" => {
                rust(name, text, &mut v, warn);
                reaxt(name, text, &mut v);
            }
            "cs" => csharp(name, text, &mut v, warn),
            _ => {}
        }
    }
    v
}

/// `:id` と `*rest` を `{id}` の形にする。
fn colon_params(path: &str) -> String {
    let re = Regex::new(r":([A-Za-z_]\w*)\??").unwrap();
    let path = re.replace_all(path, "{$1}").into_owned();
    // `*name` と `{*name}` は複数の区切りに一致する引数なので、`{path:name}` にして残す
    let star = Regex::new(r"\{\*{1,2}([A-Za-z_]\w*)\??\}|\*([A-Za-z_]\w*)\??").unwrap();
    star.replace_all(&path, "{path:$1$2}").into_owned()
}

fn join(base: &str, sub: &str) -> String {
    let mut p = String::new();
    for part in [base, sub] {
        let part = part.trim_matches('/');
        if !part.is_empty() {
            p.push('/');
            p.push_str(part);
        }
    }
    if p.is_empty() {
        p.push('/');
    }
    p
}

/// パスから関数名のもとを作る。
fn name_of(verb: &str, path: &str) -> String {
    let words: Vec<&str> = path
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .collect();
    format!(
        "{}_{}",
        verb.to_lowercase(),
        if words.is_empty() {
            "root".to_string()
        } else {
            words.join("_")
        }
    )
}

fn push(v: &mut Vec<Endpoint>, verb: &str, path: &str, file: &str, line: usize) {
    let verb = match verb.to_lowercase().as_str() {
        "del" => "delete".to_string(),
        other => other.to_string(),
    };
    v.push(ep(&verb, path, &name_of(&verb, path), file, line));
}

fn ruby(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let rails = text.contains("routes.draw");
    if !rails && !text.contains("sinatra") && !text.contains("Sinatra") {
        return;
    }
    if !rails {
        let route =
            Regex::new(r#"^\s*(get|post|put|patch|delete)[ \t(]+['"](/[^'"]*)['"].*(\bdo\b|\{)"#)
                .unwrap();
        for (i, l) in text.lines().enumerate() {
            if let Some(c) = route.captures(l) {
                push(v, &c[1], &colon_params(&c[2]), file, i + 1);
            }
        }
        return;
    }
    let verb = Regex::new(r#"^\s*(get|post|put|patch|delete)[ \t(]+['"]/?([^'"]*)['"]"#).unwrap();
    let root = Regex::new(r#"^\s*root[ \t(]"#).unwrap();
    let namespace = Regex::new(r#"^\s*namespace[ \t(]+:(\w+).*\bdo\b"#).unwrap();
    let resources = Regex::new(r#"^\s*(resources|resource)[ \t(]+:(\w+)(.*)$"#).unwrap();
    let symbols = Regex::new(r"\b(only|except):\s*(?:%i)?\[([^\]]*)\]").unwrap();
    let opens = Regex::new(r"\bdo\b\s*(?:\|[^|]*\|)?\s*(?:#.*)?$").unwrap();
    // `do` ごとの、その中で前に付けるパス
    let mut blocks: Vec<String> = vec![];
    for (i, l) in text.lines().enumerate() {
        let line = i + 1;
        let t = l.trim();
        if t.starts_with('#') {
            continue;
        }
        if t == "end" {
            blocks.pop();
            continue;
        }
        if t.contains("routes.draw") {
            blocks.push(String::new());
            continue;
        }
        let base = blocks.last().cloned().unwrap_or_default();
        if let Some(c) = namespace.captures(l) {
            blocks.push(join(&base, &c[1]));
            continue;
        }
        if let Some(c) = resources.captures(l) {
            let (plural, name, rest) = (&c[1] == "resources", &c[2], &c[3]);
            let mut actions: Vec<&str> = vec![
                "index", "create", "new", "show", "edit", "update", "destroy",
            ];
            if !plural {
                actions.retain(|a| *a != "index");
            }
            if let Some(s) = symbols.captures(rest) {
                let listed: Vec<String> = s[2]
                    .split([',', ' '])
                    .map(|x| x.trim().trim_start_matches(':').to_string())
                    .filter(|x| !x.is_empty())
                    .collect();
                let only = &s[1] == "only";
                actions.retain(|a| listed.iter().any(|x| x == a) == only);
            }
            let list = join(&base, name);
            let item = if plural {
                join(&list, "{id}")
            } else {
                list.clone()
            };
            for a in actions {
                let (verbs, path): (&[&str], String) = match a {
                    "index" => (&["get"], list.clone()),
                    "create" => (&["post"], list.clone()),
                    "new" => (&["get"], join(&list, "new")),
                    "show" => (&["get"], item.clone()),
                    "edit" => (&["get"], join(&item, "edit")),
                    "update" => (&["patch", "put"], item.clone()),
                    _ => (&["delete"], item.clone()),
                };
                for m in verbs {
                    push(v, m, &path, file, line);
                }
            }
            if opens.is_match(l) {
                let nested = if plural {
                    join(
                        &list,
                        &format!("{{{}_id}}", name.strip_suffix('s').unwrap_or(name)),
                    )
                } else {
                    list
                };
                blocks.push(nested);
            }
            continue;
        }
        if let Some(c) = verb.captures(l) {
            push(v, &c[1], &join(&base, &colon_params(&c[2])), file, line);
        } else if root.is_match(l) {
            push(v, "get", &join(&base, ""), file, line);
        } else if [
            "scope",
            "member",
            "collection",
            "match",
            "mount",
            "draw",
            "concerns",
        ]
        .iter()
        .any(|k| t.split([' ', '(']).next() == Some(*k))
        {
            warn.push(format!(
                "{file}:{line}: Rails の `{t}` は未対応(中のルートのパスは確かめてください)"
            ));
        }
        if opens.is_match(l) {
            blocks.push(base);
        }
    }
}

fn perl(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    if !text.contains("Mojolicious::Lite") && !text.contains("use Dancer") {
        return;
    }
    let route = Regex::new(
        r#"^\s*(get|post|put|patch|del|delete|any)[ \t(\[]+.*?['"](/[^'"]*)['"]\s*(?:=>|,)"#,
    )
    .unwrap();
    for (i, l) in text.lines().enumerate() {
        if let Some(c) = route.captures(l) {
            if &c[1] == "any" {
                warn.push(format!(
                    "{file}:{}: `any` のルートはメソッドが決まらないので未対応",
                    i + 1
                ));
                continue;
            }
            push(v, &c[1], &colon_params(&c[2]), file, i + 1);
        } else if l.trim_start().starts_with("under ") || l.trim_start().starts_with("prefix ") {
            warn.push(format!(
                "{file}:{}: `{}` の前置きは未対応(パスを確かめてください)",
                i + 1,
                l.trim()
            ));
        }
    }
}

fn node(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    if text.contains("@nestjs/common") {
        let controller = Regex::new(r#"@Controller\(\s*(?:['"`]([^'"`]*)['"`])?"#).unwrap();
        let method =
            Regex::new(r#"@(Get|Post|Put|Patch|Delete)\(\s*(?:['"`]([^'"`]*)['"`])?\s*\)"#)
                .unwrap();
        let mut base = String::new();
        for (i, l) in text.lines().enumerate() {
            if let Some(c) = controller.captures(l) {
                base = c.get(1).map_or("", |m| m.as_str()).to_string();
            }
            if let Some(c) = method.captures(l) {
                push(
                    v,
                    &c[1],
                    &colon_params(&join(&base, c.get(2).map_or("", |m| m.as_str()))),
                    file,
                    i + 1,
                );
            }
        }
        return;
    }
    if !Regex::new(
        r#"(?:require\(\s*|from\s+)['"](?:express|fastify|koa-router|@koa/router|hono)['"]"#,
    )
    .unwrap()
    .is_match(text)
    {
        return;
    }
    let route = Regex::new(r#"\b(?:app|router|server|api|fastify)\.(get|post|put|patch|delete)\(\s*['"`](/[^'"`$]*)['"`]"#).unwrap();
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with("//") {
            continue;
        }
        if let Some(c) = route.captures(l) {
            push(v, &c[1], &colon_params(&c[2]), file, i + 1);
        } else if l.contains(".use('/") || l.contains(".use(\"/") || l.contains(".route(") {
            warn.push(format!(
                "{file}:{}: `{}` の前置き・連結は未対応(パスを確かめてください)",
                i + 1,
                l.trim()
            ));
        }
    }
}

fn go(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let framework = [
        "github.com/gin-gonic/gin",
        "github.com/labstack/echo",
        "github.com/gofiber/fiber",
        "github.com/go-chi/chi",
    ]
    .iter()
    .any(|f| text.contains(f));
    let method = Regex::new(
        r#"\b\w+\.(GET|POST|PUT|PATCH|DELETE|Get|Post|Put|Patch|Delete)\(\s*"(/[^"]*)"\s*,"#,
    )
    .unwrap();
    let handle =
        Regex::new(r#"\bHandle(?:Func)?\(\s*"(GET|POST|PUT|PATCH|DELETE) (/[^"]*)""#).unwrap();
    let any = Regex::new(r#"\bHandle(?:Func)?\(\s*"(/[^"]*)""#).unwrap();
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with("//") {
            continue;
        }
        if let Some(c) = handle.captures(l) {
            push(
                v,
                &c[1],
                &c[2].replace("...}", "}").replace("{$}", ""),
                file,
                i + 1,
            );
        } else if let Some(c) = method.captures(l).filter(|_| framework) {
            push(v, &c[1], &colon_params(&c[2]), file, i + 1);
        } else if any.is_match(l) {
            warn.push(format!(
                "{file}:{}: メソッドを指定しない `Handle` は未対応",
                i + 1
            ));
        } else if framework && (l.contains(".Group(") || l.contains(".Route(")) {
            warn.push(format!(
                "{file}:{}: ルートのグループは未対応(前に付くパスを確かめてください)",
                i + 1
            ));
        }
    }
}

fn rust(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let attribute =
        Regex::new(r##"^\s*#\[(?:\w+::)?(get|post|put|patch|delete)\(\s*"(/[^"?]*)"##).unwrap();
    let chain = Regex::new(r#"\.(?:route|at)\(\s*"(/[^"]*)"\s*,\s*(.*)$"#).unwrap();
    let method = Regex::new(r"\b(get|post|put|patch|delete)\(").unwrap();
    let actix = ["actix_web", "rocket"].iter().any(|f| text.contains(f));
    let builder = ["axum", "poem"].iter().any(|f| text.contains(f));
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with("//") {
            continue;
        }
        if let Some(c) = attribute.captures(l).filter(|_| actix) {
            let path = Regex::new(r"<(\w+)(?:\.\.)?>")
                .unwrap()
                .replace_all(&c[2], "{$1}")
                .into_owned();
            push(v, &c[1], &path, file, i + 1);
        } else if let Some(c) = chain.captures(l).filter(|_| builder) {
            let path = colon_params(&c[1]);
            let found: Vec<String> = method
                .captures_iter(&c[2])
                .map(|m| m[1].to_string())
                .collect();
            if found.is_empty() {
                warn.push(format!(
                    "{file}:{}: ルート {path} のメソッドを読めません",
                    i + 1
                ));
            }
            for m in found {
                push(v, &m, &path, file, i + 1);
            }
        } else if builder && l.contains(".nest(") {
            warn.push(format!(
                "{file}:{}: `nest` の前置きは未対応(パスを確かめてください)",
                i + 1
            ));
        }
    }
}

fn csharp(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let minimal = Regex::new(r#"\.Map(Get|Post|Put|Patch|Delete)\(\s*"(/?[^"]*)""#).unwrap();
    let route = Regex::new(r#"^\s*\[Route\(\s*"([^"]*)""#).unwrap();
    let http =
        Regex::new(r#"\[Http(Get|Post|Put|Patch|Delete)(?:\(\s*"([^"]*)"[^\]]*\))?"#).unwrap();
    let class = Regex::new(r"\bclass\s+(\w+?)(?:Controller)?\b").unwrap();
    let constraint = Regex::new(r"\{(\w+)[:=?][^}]*\}").unwrap();
    let (mut pending, mut base) = (None::<String>, String::new());
    for (i, l) in text.lines().enumerate() {
        if let Some(c) = route.captures(l) {
            pending = Some(c[1].to_string());
        } else if let Some(c) = class.captures(l) {
            base = pending
                .take()
                .unwrap_or_default()
                .replace("[controller]", &c[1].to_lowercase());
        }
        if let Some(c) = minimal.captures(l) {
            push(
                v,
                &c[1],
                &constraint.replace_all(&join("", &c[2]), "{$1}"),
                file,
                i + 1,
            );
        } else if let Some(c) = http.captures(l) {
            let sub = c.get(2).map_or("", |m| m.as_str());
            let path = join(&base, sub);
            if path.contains("[action]") {
                warn.push(format!("{file}:{}: `[action]` を使うルートは未対応", i + 1));
                continue;
            }
            push(
                v,
                &c[1],
                &constraint.replace_all(&path, "{$1}"),
                file,
                i + 1,
            );
        } else if l.contains(".MapGroup(") {
            warn.push(format!(
                "{file}:{}: `MapGroup` の前置きは未対応(パスを確かめてください)",
                i + 1
            ));
        }
    }
}

/// `[id]` と `[...rest]` を `{id}` の形にする(Next.js と Reaxt のファイル名の規約)。
fn bracket_params(path: &str) -> String {
    let re = Regex::new(r"\[{1,2}(?:\.\.\.)?(\w+)\]{1,2}").unwrap();
    re.replace_all(path, "{$1}").into_owned()
}

/// ファイルの場所からパスを作る。`(group)` は含めず、末尾の `index` は除く。
fn file_route(rest: &str) -> String {
    let mut parts: Vec<&str> = rest
        .split('/')
        .filter(|p| !p.is_empty() && !p.starts_with('('))
        .collect();
    if parts.last() == Some(&"index") {
        parts.pop();
    }
    bracket_params(&join("", &parts.join("/")))
}

/// Nuxt のサーバー側のファイル規約(`server/api`・`server/routes` で `defineEventHandler` を使うもの)。
fn nuxt_server(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) -> bool {
    if !text.contains("defineEventHandler") && !text.contains("eventHandler(") {
        return false;
    }
    let slashed = format!("/{file}");
    let Some((stem, _)) = slashed.rsplit_once('.') else {
        return false;
    };
    let rest = if let Some(i) = stem.find("/server/api/") {
        &stem[i + "/server/".len()..]
    } else if let Some(i) = stem.find("/server/routes/") {
        &stem[i + "/server/routes/".len()..]
    } else {
        return false;
    };
    let (rest, verb) = match rest.rsplit_once('.') {
        Some((r, m)) if ["get", "post", "put", "patch", "delete"].contains(&m) => (r, m),
        _ => {
            warn.push(format!(
                "{file}: メソッドがファイル名に無いので、GET として出します"
            ));
            (rest, "get")
        }
    };
    push(v, verb, &file_route(rest), file, 1);
    true
}

/// Nuxt の画面(`pages/**/*.vue`)。
fn nuxt_file(file: &str, v: &mut Vec<Endpoint>) {
    let slashed = format!("/{file}");
    if let Some(i) = slashed.find("/pages/") {
        let rest = slashed[i + 7..].trim_end_matches(".vue");
        push(v, "get", &file_route(rest), file, 1);
    }
}

/// jQuery の `$.get("/x")` などの呼び出し(固定の URL だけ)。サーバーに要るルートとして拾う。
fn jquery_calls(file: &str, text: &str, v: &mut Vec<Endpoint>) {
    let call = Regex::new(r#"(?:\$|jQuery)\.(get|post|getJSON)\(\s*["'](/[^"'?#]*)"#).unwrap();
    for (i, l) in text.lines().enumerate() {
        for c in call.captures_iter(l) {
            let verb = if &c[1] == "post" { "post" } else { "get" };
            push(v, verb, &join("", &c[2]), file, i + 1);
        }
    }
}

/// Next.js のファイル規約。当てはまるファイルなら `true`。
fn next_file(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) -> bool {
    let slashed = format!("/{file}");
    let Some((stem, _)) = slashed.rsplit_once('.') else {
        return false;
    };
    if let Some(i) = stem.find("/app/") {
        let rest = &stem[i + 5..];
        if let Some(dir) = rest
            .strip_suffix("page")
            .filter(|d| d.is_empty() || d.ends_with('/'))
        {
            if text.contains("export default") {
                push(v, "get", &file_route(dir), file, 1);
                return true;
            }
        }
        if let Some(dir) = rest
            .strip_suffix("route")
            .filter(|d| d.is_empty() || d.ends_with('/'))
        {
            let export = Regex::new(
                r"^export\s+(?:async\s+)?(?:function|const)\s+(GET|POST|PUT|PATCH|DELETE)\b",
            )
            .unwrap();
            let before = v.len();
            for (i, l) in text.lines().enumerate() {
                if let Some(c) = export.captures(l) {
                    push(v, &c[1], &file_route(dir), file, i + 1);
                }
            }
            return v.len() > before;
        }
        return false;
    }
    if let Some(i) = stem.find("/pages/") {
        let rest = &stem[i + 7..];
        let name = rest.rsplit('/').next().unwrap_or("");
        if !text.contains("export default") || name.starts_with('_') {
            return false;
        }
        if rest.starts_with("api/") {
            warn.push(format!(
                "{file}: Next.js の `pages/api` はメソッドが本体で決まるので、GET として出します"
            ));
        }
        push(v, "get", &file_route(rest), file, 1);
        return true;
    }
    false
}

fn react_router(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    if !text.contains("react-router") {
        return;
    }
    let route = Regex::new(r#"<Route\s[^>]*\bpath=\{?["']([^"']*)["']|\bpath:\s*["']([^"']*)["']"#)
        .unwrap();
    for (i, l) in text.lines().enumerate() {
        for c in route.captures_iter(l) {
            let path = c.get(1).or_else(|| c.get(2)).map_or("", |m| m.as_str());
            if path.contains('*') {
                warn.push(format!(
                    "{file}:{}: ワイルドカードのルート `{path}` は未対応",
                    i + 1
                ));
                continue;
            }
            if !path.starts_with('/') {
                warn.push(format!(
                    "{file}:{}: 入れ子の相対パス `{path}` は、前に付くパスを確かめてください",
                    i + 1
                ));
            }
            push(v, "get", &colon_params(&join("", path)), file, i + 1);
        }
    }
}

fn reaxt(file: &str, text: &str, v: &mut Vec<Endpoint>) {
    if !text.contains("reaxt") {
        return;
    }
    let page = Regex::new(r#"\.page\(\s*"([^"]+)\.rs""#).unwrap();
    for (i, l) in text.lines().enumerate() {
        if let Some(c) = page.captures(l) {
            push(v, "get", &file_route(&c[1]), file, i + 1);
        }
    }
}

fn proto(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let package = Regex::new(r"^\s*package\s+([\w.]+)\s*;").unwrap();
    let service = Regex::new(r"^\s*service\s+(\w+)").unwrap();
    let rpc = Regex::new(r"^\s*rpc\s+(\w+)\s*\(\s*(stream\s)?[^)]*\)\s*returns\s*\(\s*(stream\s)?")
        .unwrap();
    let (mut pkg, mut svc) = (String::new(), String::new());
    for (i, l) in text.lines().enumerate() {
        if let Some(c) = package.captures(l) {
            pkg = format!("{}.", &c[1]);
        } else if let Some(c) = service.captures(l) {
            svc = c[1].to_string();
        } else if let Some(c) = rpc.captures(l) {
            if c.get(2).is_some() || c.get(3).is_some() {
                warn.push(format!(
                    "{file}:{}: ストリーミングの rpc `{}` は未対応",
                    i + 1,
                    &c[1]
                ));
                continue;
            }
            push(v, "post", &format!("/{pkg}{svc}/{}", &c[1]), file, i + 1);
        }
    }
}

fn django(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    if !text.contains("django.urls") {
        return;
    }
    let path = Regex::new(r#"\bpath\(\s*["']([^"']*)["']\s*,\s*([\w.]+)"#).unwrap();
    let angle = Regex::new(r"<(?:\w+:)?(\w+)>").unwrap();
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with('#') {
            continue;
        }
        if l.contains("include(") || l.contains("re_path(") {
            warn.push(format!(
                "{file}:{}: Django の `include`・`re_path` は未対応",
                i + 1
            ));
        } else if let Some(c) = path.captures(l) {
            warn.push(format!(
                "{file}:{}: Django はメソッドが view で決まるので、GET として出します",
                i + 1
            ));
            push(
                v,
                "get",
                &angle.replace_all(&join("", &c[1]), "{$1}"),
                file,
                i + 1,
            );
        }
    }
}

fn mojo(file: &str, text: &str, v: &mut Vec<Endpoint>) {
    let decorator =
        Regex::new(r#"^\s*@\w+\.(get|post|put|patch|delete)\(\s*["'](/[^"']*)["']"#).unwrap();
    for (i, l) in text.lines().enumerate() {
        if let Some(c) = decorator.captures(l) {
            push(v, &c[1], &colon_params(&c[2]), file, i + 1);
        }
    }
}

fn fsharp(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    if !["Giraffe", "Saturn", "Falco"]
        .iter()
        .any(|f| text.contains(f))
    {
        return;
    }
    // Saturn と Falco: `get "/x" handler`。Giraffe: `GET >=> route "/x"` と `GET [ route "/x" h ]`
    let verb = Regex::new(r#"^\s*\[?\s*(get|post|put|patch|delete)f?\s+"(/[^"]*)""#).unwrap();
    let inline =
        Regex::new(r#"\b(GET|POST|PUT|PATCH|DELETE)\b.*?\broutef?(?:Ci)?\s+"(/[^"]*)""#).unwrap();
    let block =
        Regex::new(r"^\s*(GET|POST|PUT|PATCH|DELETE)\s*(?:>=>)?\s*(?:choose\s*)?\[?\s*$").unwrap();
    let route = Regex::new(r#"\broutef?(?:Ci)?\s+"(/[^"]*)""#).unwrap();
    let format = Regex::new(r"%[sidfbcO]").unwrap();
    let mut current: Option<String> = None;
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with("//") {
            continue;
        }
        let found = verb
            .captures(l)
            .or_else(|| inline.captures(l))
            .map(|c| (c[1].to_string(), c[2].to_string()));
        let found = found.or_else(|| {
            if let Some(c) = block.captures(l) {
                current = Some(c[1].to_string());
                return None;
            }
            let c = route.captures(l)?;
            if current.is_none() {
                warn.push(format!(
                    "{file}:{}: メソッドが読めないルート `{}`",
                    i + 1,
                    &c[1]
                ));
            }
            current.clone().map(|m| (m, c[1].to_string()))
        });
        if let Some((m, p)) = found {
            let mut k = 0;
            let p = format.replace_all(&p, |_: &regex::Captures| {
                k += 1;
                format!("{{p{k}}}")
            });
            push(v, &m, &colon_params(&p), file, i + 1);
        }
        if l.contains("subRoute") || l.contains("forward ") {
            warn.push(format!(
                "{file}:{}: 前置き(subRoute / forward)は未対応",
                i + 1
            ));
        }
    }
}

fn cxx(file: &str, text: &str, v: &mut Vec<Endpoint>, warn: &mut Vec<String>) {
    let crow = Regex::new(r#"CROW_ROUTE\s*\(\s*\w+\s*,\s*"(/[^"]*)"\s*\)(.*)$"#).unwrap();
    let methods = Regex::new(
        r#""(GET|POST|PUT|PATCH|DELETE)"_method|HTTPMethod::(Get|Post|Put|Patch|Delete)"#,
    )
    .unwrap();
    let drogon = Regex::new(r#"ADD_METHOD_TO\s*\(\s*[\w:]+\s*,\s*"(/[^"]*)"(.*)$"#).unwrap();
    let drogon_verb = Regex::new(r"\b(Get|Post|Put|Patch|Delete)\b").unwrap();
    let oat =
        Regex::new(r#"\bENDPOINT\s*\(\s*"(GET|POST|PUT|PATCH|DELETE)"\s*,\s*"(/[^"]*)""#).unwrap();
    let httplib =
        Regex::new(r#"\.(Get|Post|Put|Patch|Delete)\(\s*R?"\(?(/[^"]*?)\)?"\s*,"#).unwrap();
    let typed = Regex::new(r"<\w+>").unwrap();
    let uses_httplib = text.contains("httplib");
    for (i, l) in text.lines().enumerate() {
        if l.trim_start().starts_with("//") || l.trim_start().starts_with("#define") {
            continue;
        }
        if let Some(c) = crow.captures(l) {
            let mut k = 0;
            let path = typed.replace_all(&c[1], |_: &regex::Captures| {
                k += 1;
                format!("{{p{k}}}")
            });
            let found: Vec<String> = methods
                .captures_iter(&c[2])
                .filter_map(|m| {
                    m.get(1)
                        .or_else(|| m.get(2))
                        .map(|x| x.as_str().to_string())
                })
                .collect();
            if found.is_empty() {
                push(v, "get", &path, file, i + 1);
            }
            for m in found {
                push(v, &m, &path, file, i + 1);
            }
        } else if let Some(c) = drogon.captures(l) {
            let found: Vec<String> = drogon_verb
                .captures_iter(&c[2])
                .map(|m| m[1].to_string())
                .collect();
            if found.is_empty() {
                warn.push(format!(
                    "{file}:{}: Drogon のルート {} のメソッドを読めません",
                    i + 1,
                    &c[1]
                ));
            }
            for m in found {
                push(v, &m, &c[1], file, i + 1);
            }
        } else if let Some(c) = oat.captures(l) {
            push(v, &c[1], &c[2], file, i + 1);
        } else if let Some(c) = httplib.captures(l).filter(|_| uses_httplib) {
            if c[2].contains(['(', '\\', '+']) {
                warn.push(format!(
                    "{file}:{}: 正規表現のルート `{}` は未対応",
                    i + 1,
                    &c[2]
                ));
                continue;
            }
            push(v, &c[1], &colon_params(&c[2]), file, i + 1);
        } else if l.contains("METHOD_ADD(") || l.contains("PATH_ADD(") {
            warn.push(format!(
                "{file}:{}: Drogon の `METHOD_ADD`・`PATH_ADD` はクラス名の前置きがあるので未対応",
                i + 1
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nuxt_and_jquery_inputs() {
        let files = vec![
            (
                "server/api/users/[id].get.ts".to_string(),
                "export default defineEventHandler(() => 1)".to_string(),
            ),
            (
                "pages/about/index.vue".to_string(),
                "<template/>".to_string(),
            ),
            (
                "web/main.js".to_string(),
                "$.post(\"/orders\", d); jQuery.getJSON('/items?x=1');".to_string(),
            ),
        ];
        let found: Vec<String> = from_files(&files, &mut vec![])
            .iter()
            .map(|e| format!("{} {}", e.verb, e.path))
            .collect();
        assert_eq!(
            found,
            [
                "get /api/users/{id}",
                "get /about",
                "post /orders",
                "get /items"
            ]
        );
    }

    fn routes(name: &str, text: &str) -> Vec<String> {
        let mut w = vec![];
        from_files(&[(name.to_string(), text.to_string())], &mut w)
            .iter()
            .map(|e| format!("{} {}", e.verb, e.path))
            .collect()
    }

    #[test]
    fn rails_and_sinatra() {
        let r = routes("config/routes.rb", "Rails.application.routes.draw do\n  root 'home#index'\n  get 'about', to: 'home#about'\n  namespace :api do\n    resources :posts, only: [:index, :show] do\n      resources :comments, only: %i[create]\n    end\n  end\n  resource :profile, except: [:new, :edit, :destroy]\nend\n");
        assert_eq!(
            r,
            [
                "get /",
                "get /about",
                "get /api/posts",
                "get /api/posts/{id}",
                "post /api/posts/{post_id}/comments",
                "post /profile",
                "get /profile",
                "patch /profile",
                "put /profile"
            ]
        );
        let s = routes(
            "app.rb",
            "require 'sinatra'\nget '/hello/:name' do\n  'hi'\nend\npost('/x') { 'y' }\n",
        );
        assert_eq!(s, ["get /hello/{name}", "post /x"]);
        assert!(routes("lib.rb", "get '/x' do\nend\n").is_empty());
    }

    #[test]
    fn perl_node_go() {
        assert_eq!(
            routes(
                "app.pl",
                "use Mojolicious::Lite;\nget '/u/:id' => sub {};\ndel '/u/:id' => sub {};\n"
            ),
            ["get /u/{id}", "delete /u/{id}"]
        );
        assert_eq!(
            routes("a.pm", "use Dancer2;\npost '/login' => sub { };\n"),
            ["post /login"]
        );
        assert_eq!(routes("s.js", "const express = require('express');\napp.get('/a/:id', f);\n// app.get('/no', f)\nrouter.delete(\"/b\", f);\n"), ["get /a/{id}", "delete /b"]);
        assert_eq!(routes("c.ts", "import { Controller, Get } from '@nestjs/common';\n@Controller('cats')\nclass C {\n  @Get()\n  all() {}\n  @Get(':id')\n  one() {}\n}\n"), ["get /cats", "get /cats/{id}"]);
        assert_eq!(routes("m.go", "import \"github.com/gin-gonic/gin\"\nr.GET(\"/ping/:id\", h)\nhttp.HandleFunc(\"POST /items/{id}\", h)\n"), ["get /ping/{id}", "post /items/{id}"]);
        assert!(routes("n.go", "m.Get(\"/x\", h)\n").is_empty());
    }

    #[test]
    fn fsharp_cxx_mojo() {
        assert_eq!(routes("A.fs", "open Giraffe\nlet app =\n  choose [\n    GET >=> route \"/ping\" >=> text \"pong\"\n    POST >=> routef \"/u/%i\" h\n  ]\n"), ["get /ping", "post /u/{p1}"]);
        assert_eq!(
            routes(
                "B.fs",
                "open Saturn\nlet r = router {\n  get \"/a\" h\n  delete \"/a\" h\n}\n"
            ),
            ["get /a", "delete /a"]
        );
        assert_eq!(
            routes(
                "C.fs",
                "open Giraffe\nlet e = [\n  GET [\n    route \"/x\" h\n  ]\n]\n"
            ),
            ["get /x"]
        );
        assert_eq!(routes("m.cpp", "CROW_ROUTE(app, \"/add/<int>/<int>\")\nCROW_ROUTE(app, \"/s\").methods(\"POST\"_method)\nADD_METHOD_TO(api::User::get, \"/users/{id}\", Get);\nENDPOINT(\"GET\", \"/hello\", hello) {\n"), ["get /add/{p1}/{p2}", "post /s", "get /users/{id}", "get /hello"]);
        assert_eq!(
            routes(
                "h.cc",
                "#include \"httplib.h\"\nsvr.Put(\"/items/:id\", h);\n"
            ),
            ["put /items/{id}"]
        );
        assert_eq!(
            routes("s.mojo", "@app.get(\"/hi/{name}\")\nfn hi():\n    pass\n"),
            ["get /hi/{name}"]
        );
    }

    #[test]
    fn react_reaxt_proto_django() {
        assert_eq!(
            routes(
                "src/app/blog/[slug]/page.tsx",
                "export default function P() {}\n"
            ),
            ["get /blog/{slug}"]
        );
        assert_eq!(
            routes("app/api/u/route.ts", "export async function POST() {}\n"),
            ["post /api/u"]
        );
        assert_eq!(
            routes("pages/index.js", "export default function H() {}\n"),
            ["get /"]
        );
        assert_eq!(routes("src/R.jsx", "import { Route } from 'react-router-dom';\n<Route path=\"/u/:id\" element={<U />} />\n"), ["get /u/{id}"]);
        assert_eq!(
            routes(
                "main.rs",
                "use reaxt::App;\n  .page(\"docs/[...rest].rs\", m, f)\n"
            ),
            ["get /docs/{rest}"]
        );
        assert_eq!(routes("a.proto", "package app.v;\nservice Api {\n  rpc Run (Q) returns (R);\n  rpc Watch (Q) returns (stream R);\n}\n"), ["post /app.v.Api/Run"]);
        assert_eq!(
            routes(
                "urls.py",
                "from django.urls import path\nurlpatterns = [path('u/<int:id>/', views.u)]\n"
            ),
            ["get /u/{id}"]
        );
    }

    #[test]
    fn rust_and_csharp() {
        assert_eq!(routes("m.rs", "use axum::Router;\nlet a = Router::new().route(\"/u/{id}\", get(show).delete(remove));\n"), ["get /u/{id}", "delete /u/{id}"]);
        assert_eq!(
            routes(
                "r.rs",
                "use rocket::get;\n#[get(\"/hello/<name>\")]\nfn h() {}\n"
            ),
            ["get /hello/{name}"]
        );
        assert_eq!(
            routes("P.cs", "app.MapGet(\"/todos/{id:int}\", h);\n"),
            ["get /todos/{id}"]
        );
        assert_eq!(routes("C.cs", "[ApiController]\n[Route(\"api/[controller]\")]\npublic class ItemsController : ControllerBase\n{\n    [HttpGet(\"{id}\")]\n    public int Get() => 1;\n    [HttpPost]\n    public int Add() => 1;\n}\n"), ["get /api/items/{id}", "post /api/items"]);
    }
}
