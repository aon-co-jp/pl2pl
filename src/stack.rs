//! COBOL(など)の変換結果に、組み合わせを選んだ「アプリの骨組み」を足す。
//! 選べるもの: backend(rust-axum / rust-poem / fastapi / rfastapi / rpoem / rporea) x frontend(bootstrap-ts / rust-wasm / none) x db(none / mysql / mariadb / postgres / sqlite)。
//! 変換器(cobol_to)の出力は、Rust なら `src/lib.rs` の `PROGRAMS`、Python なら `app.py` の `run_program` を持つ。ここはそれを包むだけで、COBOL の中身は変えない。
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Stack {
    pub backend: String,
    pub frontend: String,
    pub db: String,
}

pub const BACKENDS: &[&str] = &["rust-axum", "rust-poem", "fastapi", "rfastapi", "rpoem", "rporea", "go"];
pub const FRONTENDS: &[&str] = &["bootstrap-ts", "rust-wasm", "none"];
pub const DBS: &[&str] = &["none", "mysql", "mariadb", "postgres", "sqlite"];

impl Stack {
    pub fn new(backend: &str, frontend: Option<&str>, db: Option<&str>) -> Result<Stack, String> {
        if !BACKENDS.contains(&backend) {
            return Err(format!("backend は {} から選んでください", BACKENDS.join(" | ")));
        }
        let wasm_only = matches!(backend, "rpoem" | "rporea");
        let python = backend.ends_with("fastapi");
        let frontend = frontend.unwrap_or(if wasm_only { "rust-wasm" } else { "bootstrap-ts" });
        let db = db.unwrap_or("none");
        if !FRONTENDS.contains(&frontend) {
            return Err(format!("frontend は {} から選んでください", FRONTENDS.join(" | ")));
        }
        if !DBS.contains(&db) {
            return Err(format!("db は {} から選んでください", DBS.join(" | ")));
        }
        if wasm_only && frontend == "bootstrap-ts" {
            return Err("rpoem / rporea は Bootstrap・TypeScript を使わない設計ですので、ご選択できません(rust-wasm か none を選んでください)。/ RPoem and RPoRea do not use Bootstrap or TypeScript by design, so they cannot be selected (choose rust-wasm or none).".into());
        }
        if python && frontend == "rust-wasm" {
            return Err("Python の backend で rust-wasm は選べません(bootstrap-ts か none)。/ rust-wasm cannot be selected with a Python backend (choose bootstrap-ts or none).".into());
        }
        Ok(Stack { backend: backend.into(), frontend: frontend.into(), db: db.into() })
    }
    /// cobol_to / java_to に渡す `--target`
    pub fn converter_target(&self) -> &'static str {
        match self.backend.as_str() {
            "fastapi" => "fastapi",
            "rfastapi" => "rfastapi",
            "rpoem" | "rporea" => "rpoem",
            _ => "rust-poem", // axum も poem も同じ Rust の登録表(PROGRAMS)から作る
        }
    }
    fn is_python(&self) -> bool {
        self.backend.ends_with("fastapi")
    }
}

fn w(out: &Path, rel: &str, s: &str) {
    let p = out.join(rel);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, s);
}

fn sqlx_feature(db: &str) -> &'static str {
    match db {
        "mysql" | "mariadb" => "mysql",
        "postgres" => "postgres",
        _ => "sqlite",
    }
}

fn db_url(db: &str) -> &'static str {
    match db {
        "mysql" | "mariadb" => "mysql://user:password@127.0.0.1:3306/app", // MariaDB は MySQL 互換の接続
        "postgres" => "postgres://user:password@127.0.0.1:5432/app",
        _ => "sqlite://app.db",
    }
}

const SCHEMA: &str = "-- COBOL のプログラムの実行記録(例)。必要に応じて直してください。\nCREATE TABLE IF NOT EXISTS program_runs (\n  id BIGINT PRIMARY KEY AUTO_INCREMENT,\n  program VARCHAR(64) NOT NULL,\n  output TEXT,\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";
const SCHEMA_SQLITE: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id INTEGER PRIMARY KEY AUTOINCREMENT,\n  program TEXT NOT NULL,\n  output TEXT,\n  ran_at TEXT DEFAULT CURRENT_TIMESTAMP\n);\n";
const SCHEMA_PG: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id BIGSERIAL PRIMARY KEY,\n  program VARCHAR(64) NOT NULL,\n  output TEXT,\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";

/// 生成物にも依存の自動更新を付ける(メンテナンスを減らすため)。
const DEPENDABOT: &str = "version: 2\nupdates:\n  - package-ecosystem: cargo\n    directory: \"/\"\n    schedule:\n      interval: weekly\n    groups:\n      minor-and-patch:\n        update-types: [minor, patch]\n";

const CSS: &str = "body { font-family: system-ui, sans-serif; }\n#out { white-space: pre-wrap; background: #f6f8fa; padding: 1rem; border-radius: .5rem; min-height: 6rem; }\n";

const HTML: &str = r#"<!doctype html>
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>COBOL → Web</title>
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css">
<link rel="stylesheet" href="style.css"></head>
<body class="container py-4">
<h1 class="h3">COBOL プログラムを実行 / Run a COBOL program</h1>
<div class="input-group my-3"><input id="name" class="form-control" placeholder="program (例: hello)"><button id="go" class="btn btn-primary">実行 / Run</button></div>
<pre id="out"></pre>
<script src="app.js"></script></body></html>
"#;

const TS: &str = "// Connect 形式: POST /cobol_to.Program/Run  {\"program\": \"名前\"}\nconst go = document.getElementById('go') as HTMLButtonElement;\nconst name = document.getElementById('name') as HTMLInputElement;\nconst out = document.getElementById('out') as HTMLElement;\ngo.onclick = async () => {\n  const r = await fetch('/cobol_to.Program/Run', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ program: name.value }) });\n  const j = await r.json();\n  out.textContent = j.output ?? JSON.stringify(j);\n};\n";

const JS: &str = "const go = document.getElementById('go');\nconst name = document.getElementById('name');\nconst out = document.getElementById('out');\ngo.onclick = async () => {\n  const r = await fetch('/cobol_to.Program/Run', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ program: name.value }) });\n  const j = await r.json();\n  out.textContent = j.output ?? JSON.stringify(j);\n};\n";

const TSCONFIG: &str = "{ \"compilerOptions\": { \"target\": \"es2020\", \"lib\": [\"es2020\", \"dom\"], \"strict\": true, \"outDir\": \".\" }, \"files\": [\"app.ts\"] }\n";

const AXUM_MAIN: &str = r#"use axum::{extract::DefaultBodyLimit, routing::post, Json, Router};
use serde_json::{json, Value};
use tower_http::services::ServeDir;

async fn run(Json(b): Json<Value>) -> Json<Value> {
    let name = b["program"].as_str().unwrap_or("");
    match cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) {
        Some((_, f)) => Json(json!({ "output": f() })),
        None => Json(json!({ "code": "not_found" })),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/cobol_to.Program/Run", post(run)).layer(DefaultBodyLimit::max(65536)).fallback_service(ServeDir::new("web"));
    let l = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    axum::serve(l, app).await.unwrap();
}
"#;

const POEM_MAIN: &str = r#"use poem::{endpoint::StaticFilesEndpoint, handler, listener::TcpListener, middleware::SizeLimit, post, web::Json, EndpointExt, Route, Server};
use serde_json::{json, Value};

#[handler]
fn run(Json(b): Json<Value>) -> Json<Value> {
    let name = b["program"].as_str().unwrap_or("");
    match cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) {
        Some((_, f)) => Json(json!({ "output": f() })),
        None => Json(json!({ "code": "not_found" })),
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at("/cobol_to.Program/Run", post(run).with(SizeLimit::new(65536))).nest("/", StaticFilesEndpoint::new("web").index_file("index.html"));
    Server::new(TcpListener::bind("127.0.0.1:8080")).run(app).await
}
"#;

const RPOEM_MAIN: &str = r#"// RPoem / RPoRea の入口: open-runo-connect-server の Service として `cobol_to.Program/Run` を提供する。
// 1 つの口で gRPC / gRPC-web / Connect(JSON も可)を受ける。登録表 cobol_to_out::PROGRAMS を呼ぶ。
// 外部の CALL が未登録のプログラムなどで落ちても、サーバーは止まらずエラーを返す。
use async_trait::async_trait;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{body::Incoming, service::service_fn, HeaderMap};
use hyper_util::rt::TokioIo;
use open_runo_connect_server::{handle, proto_core::{code, Status}, MethodInfo, Output, Service};
use prost::Message;
use prost_reflect::DescriptorPool;
use prost_types::field_descriptor_proto::{Label, Type};
use prost_types::{DescriptorProto, FieldDescriptorProto, FileDescriptorProto, FileDescriptorSet, MethodDescriptorProto, ServiceDescriptorProto};
use std::sync::Arc;

const SVC: &str = "cobol_to.Program";
const MAX_BODY: usize = 64 * 1024;

/// 画面(web/)はバイナリに埋め込んで配る。POST 以外の未知のパスは 404。
fn plain(status: u16, content_type: &str, body: &'static str) -> hyper::Response<open_runo_connect_server::Body> {
    hyper::Response::builder()
        .status(status)
        .header("content-type", content_type)
        .header("x-content-type-options", "nosniff")
        .body(Full::new(Bytes::from_static(body.as_bytes())).boxed())
        .unwrap()
}

async fn route(svc: &Programs, req: hyper::Request<Incoming>) -> hyper::Response<open_runo_connect_server::Body> {
    if req.method() == hyper::Method::GET {
        return match req.uri().path() {
            "/" | "/index.html" => plain(200, "text/html; charset=utf-8", include_str!("../web/index.html")),
            "/app.js" => plain(200, "text/javascript; charset=utf-8", include_str!("../web/app.js")),
            "/style.css" => plain(200, "text/css; charset=utf-8", include_str!("../web/style.css")),
            _ => plain(404, "text/plain; charset=utf-8", "not found"),
        };
    }
    let declared = req.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<usize>().ok());
    if declared.is_some_and(|n| n > MAX_BODY) {
        return plain(413, "application/json", "{\"code\":\"resource_exhausted\"}");
    }
    handle(svc, req.map(|b| Limited::new(b, MAX_BODY))).await
}

#[derive(Clone, PartialEq, prost::Message)]
struct RunRequest {
    #[prost(string, tag = "1")]
    program: String,
}

#[derive(Clone, PartialEq, prost::Message)]
struct RunReply {
    #[prost(string, tag = "1")]
    output: String,
}

fn field(name: &str) -> FieldDescriptorProto {
    FieldDescriptorProto { name: Some(name.into()), number: Some(1), label: Some(Label::Optional as i32), r#type: Some(Type::String as i32), json_name: Some(name.into()), ..Default::default() }
}

fn pool() -> DescriptorPool {
    let msg = |n: &str, f: &str| DescriptorProto { name: Some(n.into()), field: vec![field(f)], ..Default::default() };
    let file = FileDescriptorProto {
        name: Some("cobol_to/program.proto".into()),
        package: Some("cobol_to".into()),
        syntax: Some("proto3".into()),
        message_type: vec![msg("RunRequest", "program"), msg("RunReply", "output")],
        service: vec![ServiceDescriptorProto {
            name: Some("Program".into()),
            method: vec![MethodDescriptorProto { name: Some("Run".into()), input_type: Some(".cobol_to.RunRequest".into()), output_type: Some(".cobol_to.RunReply".into()), ..Default::default() }],
            ..Default::default()
        }],
        ..Default::default()
    };
    DescriptorPool::from_file_descriptor_set(FileDescriptorSet { file: vec![file] }).unwrap()
}

struct Programs {
    pool: DescriptorPool,
}

#[async_trait]
impl Service for Programs {
    fn service_name(&self) -> &str {
        SVC
    }
    fn method(&self, name: &str) -> Option<MethodInfo> {
        let m = self.pool.get_service_by_name(SVC)?.methods().find(|m| m.name() == name)?;
        Some(MethodInfo::with_descriptors(false, m.input(), m.output()))
    }
    async fn call(&self, method: &str, _headers: &HeaderMap, message: &[u8]) -> Result<Output, Status> {
        if method != "Run" {
            return Err(Status::new(code::UNIMPLEMENTED, "unknown method"));
        }
        let req = RunRequest::decode(message).map_err(|e| Status::new(code::INVALID_ARGUMENT, e.to_string()))?;
        let Some((_, f)) = cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == req.program) else {
            return Err(Status::new(code::NOT_FOUND, "program not found"));
        };
        let out = std::panic::catch_unwind(*f).map_err(|_| Status::new(code::INTERNAL, "program failed (see server log)"))?;
        Ok(Output::unary(RunReply { output: out }.encode_to_vec()))
    }
}

#[tokio::main]
async fn main() {
    let svc = Arc::new(Programs { pool: pool() });
    let l = tokio::net::TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("listening on http://127.0.0.1:8080  (POST /cobol_to.Program/Run)");
    loop {
        let (s, _) = l.accept().await.unwrap();
        let svc = svc.clone();
        tokio::spawn(async move {
            let f = service_fn(move |req: hyper::Request<Incoming>| {
                let svc = svc.clone();
                async move { Ok::<_, std::convert::Infallible>(route(&svc, req).await) }
            });
            let _ = hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(s), f).await;
        });
    }
}
"#;

/// 版の系列を固定(メジャー更新で勝手に壊れないように)。
const PY_REQUIREMENTS: &str = "fastapi>=0.115,<1\nuvicorn>=0.30,<1\n";

const PY_MAIN: &str = include_str!("templates/fastapi_main.py");

/// 固定した版の一覧に、変換元が足した他の依存を引き継ぐ。
fn python_requirements(current: &str, database: &str) -> String {
    let base = format!("{PY_REQUIREMENTS}{database}");
    let name = |line: &str| line.split(['<', '>', '=', '[', ' ']).next().unwrap_or("").to_string();
    // rfastapi は PyPI から入る前提にせず、main.py で任意に読み込む
    let kept: String = current
        .lines()
        .filter(|l| !l.is_empty() && name(l) != "rfastapi" && base.lines().all(|b| name(b) != name(l)))
        .map(|l| format!("{l}\n"))
        .collect();
    base + &kept
}

/// RFastAPI は FastAPI の置き換えではなく高速化の部品なので、あれば使う。
const RFASTAPI_TAIL: &str = "\n# RFastAPI(任意): 入っていればルート探索を高速化する\ntry:\n    from rfastapi import accelerate\nexcept ImportError:\n    pass\nelse:\n    accelerate(web)\n";

/// 骨組みを `out` に書く。書いたファイル数を返す。
pub fn scaffold(out: &Path, s: &Stack) -> usize {
    let mut n = 0;
    let mut put = |rel: &str, c: &str| {
        w(out, rel, c);
        n += 1;
    };
    if s.db != "none" {
        put("db/schema.sql", match sqlx_feature(&s.db) {
            "postgres" => SCHEMA_PG,
            "sqlite" => SCHEMA_SQLITE,
            _ => SCHEMA,
        });
        put(".env.example", &format!("DATABASE_URL={}\n", db_url(&s.db)));
    }
    match s.frontend.as_str() {
        "bootstrap-ts" => {
            put("web/index.html", HTML);
            put("web/style.css", CSS);
            put("web/app.ts", TS);
            put("web/app.js", JS); // tsc が無くても動くよう、同じ中身の素の JS も置く
            put("web/tsconfig.json", TSCONFIG);
        }
        "rust-wasm" => {
            let html = HTML.replace("<script src=\"app.js\"></script>", "<script type=\"module\" src=\"app.js\"></script>").replace("  <link rel=\"stylesheet\" href=\"https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css\">\n", "").replace("<link rel=\"stylesheet\" href=\"https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css\">\n", "");
            put("web/index.html", &html);
            put("web/style.css", CSS);
            put("web/app.js", JS);
            put("web/README.md", "RPoem 方針: 画面は Rust→WASM で作る(Bootstrap・TypeScript は使いません)。ここは最小の HTML+CSS+JS で、WASM 化は RPoem 側の手順に従います。\n");
        }
        _ => {}
    }
    if s.is_python() {
        let extra = match s.db.as_str() {
            "none" => "",
            "mysql" | "mariadb" => "sqlalchemy>=2,<3\npymysql>=1.1,<2\n",
            "postgres" => "sqlalchemy>=2,<3\npsycopg[binary]>=3.2,<4\n",
            _ => "sqlalchemy>=2,<3\n",
        };
        let cur = std::fs::read_to_string(out.join("requirements.txt")).unwrap_or_default();
        put("requirements.txt", &python_requirements(&cur, extra));
        let main = if s.backend == "rfastapi" { format!("{PY_MAIN}{RFASTAPI_TAIL}") } else { PY_MAIN.to_string() };
        put("main.py", &main);
        return n;
    }
    // Rust 系
    let feat = sqlx_feature(&s.db);
    let (web_dep0, main_rs) = match s.backend.as_str() {
        "rust-axum" => ("axum = \"0.8\"\ntower-http = { version = \"0.7\", features = [\"fs\"] }\nserde_json = \"1\"\n".to_string(), AXUM_MAIN),
        "rust-poem" => ("poem = { version = \"3\", features = [\"static-files\"] }\nserde_json = \"1\"\n".to_string(), POEM_MAIN),
        _ => (rpoem_deps(), RPOEM_MAIN), // RPoem / RPoRea: RPoem の open-runo-connect-server に載せる(置き場所は環境変数 RPOEM_DIR、既定 ../RPoem)
    };
    let web_dep: &str = &web_dep0;
    let mut deps = String::new();
    if matches!(s.backend.as_str(), "rust-axum" | "rust-poem") {
        deps.push_str("tokio = { version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"net\"] }\n");
    }
    deps.push_str(web_dep);
    if s.db != "none" {
        deps.push_str(&format!("sqlx = {{ version = \"0.9\", features = [\"runtime-tokio\", \"{feat}\"] }}\n"));
    }
    let cargo = std::fs::read_to_string(out.join("Cargo.toml")).unwrap_or_default();
    put("Cargo.toml", &cargo_with(&cargo, &deps));
    put("src/main.rs", main_rs);
    put(".github/dependabot.yml", DEPENDABOT);
    n
}

fn rpoem_deps() -> String {
    let r = std::env::var("RPOEM_DIR").unwrap_or_else(|_| "../RPoem".into()).replace(char::from(92), "/");
    format!("open-runo-connect-server = {{ path = \"{r}/crates/open-runo-connect-server\" }}\nasync-trait = \"0.1\"\nbytes = \"1\"\nhttp-body-util = \"0.1\"\nhyper = {{ version = \"1\", features = [\"server\", \"http1\"] }}\nhyper-util = {{ version = \"0.1\", features = [\"tokio\"] }}\nprost = \"0.14\"\nprost-types = \"0.14\"\nprost-reflect = \"0.16\"\ntokio = {{ version = \"1\", features = [\"full\"] }}\n") 
}

/// 変換器が作った Cargo.toml に、[lib]・[[bin]] と依存を足す(`[dependencies]` の中身は保つ)。
fn cargo_with(cargo: &str, deps: &str) -> String {
    // 変換器の [lib]・[[bin]] は下で書き直し、同じ依存名は新しい方だけを残す(重複するとビルドできない)
    let key = |l: &str| l.split('=').next().unwrap_or("").trim().to_string();
    let new_keys: Vec<String> = deps.lines().map(key).collect();
    let mut pre = vec![];
    let mut old_deps = vec![];
    let mut section = "";
    for l in cargo.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            section = t;
            if section == "[dependencies]" {
                continue;
            }
        }
        match section {
            "[lib]" | "[[bin]]" => {}
            "[dependencies]" => {
                if t.starts_with('#') || !new_keys.contains(&key(t)) {
                    old_deps.push(l.to_string());
                }
            }
            _ => pre.push(l.to_string()),
        }
    }
    let mut s = pre.join("\n").trim_end().to_string();
    s.push_str("\n\n[lib]\nname = \"cobol_to_out\"\npath = \"src/lib.rs\"\n\n[[bin]]\nname = \"app\"\npath = \"src/main.rs\"\n\n[dependencies]\n");
    s.push_str(&old_deps.join("\n"));
    s.push('\n');
    s.push_str(deps);
    s
}

/// C / C++ / Fortran の「実行できるプログラム」(main か PROGRAM を持つファイル)を集める。(名前, 言語, 相対パス)
pub fn legacy_programs(dir: &Path) -> Vec<(String, &'static str, String)> {
    let mut v = vec![];
    for (p, rel) in crate::util::files(dir, &["c", "cc", "cpp", "cxx", "f", "for", "f77", "f90", "f95", "f03", "f08"]) {
        let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let t = crate::util::read(&p);
        let (lang, is_main) = match ext.as_str() {
            "c" => ("c", t.contains("main(") || t.contains("main (")),
            "cc" | "cpp" | "cxx" => ("cpp", t.contains("main(") || t.contains("main (")),
            _ => ("fortran", t.lines().any(|l| l.trim_start().to_lowercase().starts_with("program "))),
        };
        if !is_main {
            continue;
        }
        let rels = rel.to_string_lossy().replace(char::from(92), "/");
        let name: String = rels.rsplit('.').nth(1).unwrap_or("prog").replace(['/', '.', '-', ' '], "_");
        v.push((name, lang, rels));
    }
    v
}

/// C/C++/Fortran をそのまま(書き換えずに)ビルドして、選んだ backend から呼べる形にする橋渡し。標準出力を返す。
pub fn scaffold_legacy(out: &Path, src: &Path, progs: &[(String, &'static str, String)], s: &Stack) -> usize {
    let mut build = String::from("#!/bin/sh\n# 元のソースをそのままビルドする(gcc / g++ / gfortran が必要)\nset -e\ncd \"$(dirname \"$0\")\"\nmkdir -p bin\n");
    for (name, lang, rel) in progs {
        let from = src.join(rel);
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(&from, &to);
        let cc = match *lang { "c" => "gcc", "cpp" => "g++", _ => "gfortran" };
        build.push_str(&format!("{cc} -O2 legacy/{rel} -o bin/{name}\n"));
    }
    w(out, "build.sh", &build);
    let mut n = 1 + progs.len();
    if s.is_python() {
        let mut app = String::from("import subprocess, os\n\nBASE = os.path.dirname(os.path.abspath(__file__))\nPROGRAMS = {\n");
        for (name, _, _) in progs {
            app.push_str(&format!("    \"{name}\": \"bin/{name}\",\n"));
        }
        app.push_str("}\n\n\ndef run_program(body: dict) -> dict:\n    p = PROGRAMS.get(body.get(\"program\"))\n    if p is None:\n        return {\"code\": \"not_found\"}\n    r = subprocess.run([os.path.join(BASE, p)], capture_output=True, text=True, timeout=30)\n    return {\"output\": r.stdout, \"exit\": r.returncode}\n");
        w(out, "app.py", &app);
        w(out, "requirements.txt", PY_REQUIREMENTS);
    } else if s.backend == "go" {
        // Go: 標準ライブラリだけの net/http。Connect 形式 POST /cobol_to.Program/Run、登録表の実行ファイルを呼ぶ。
        let mut m = String::from("package main\n\nimport (\n\t\"encoding/json\"\n\t\"errors\"\n\t\"net/http\"\n\t\"os/exec\"\n\t\"path/filepath\"\n\t\"time\"\n\t\"context\"\n)\n\nvar programs = map[string]string{\n");
        for (name, _, _) in progs {
            m.push_str(&format!("\t\"{name}\": \"bin/{name}\",\n"));
        }
        m.push_str("}\n\nfunc run(w http.ResponseWriter, r *http.Request) {\n\tvar b struct {\n\t\tProgram string `json:\"program\"`\n\t}\n\tw.Header().Set(\"content-type\", \"application/json\")\n\tvar err error = errors.New(\"method\")\n\tif r.Method == http.MethodPost {\n\t\terr = json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<16)).Decode(&b)\n\t}\n\tif err != nil {\n\t\tstatus := http.StatusBadRequest\n\t\tvar big *http.MaxBytesError\n\t\tif errors.As(err, &big) {\n\t\t\tstatus = http.StatusRequestEntityTooLarge\n\t\t}\n\t\tw.WriteHeader(status)\n\t\tjson.NewEncoder(w).Encode(map[string]any{\"code\": \"invalid_argument\"})\n\t\treturn\n\t}\n\tp, ok := programs[b.Program]\n\tif !ok {\n\t\tw.WriteHeader(http.StatusNotFound)\n\t\tjson.NewEncoder(w).Encode(map[string]any{\"code\": \"not_found\"})\n\t\treturn\n\t}\n\tctx, cancel := context.WithTimeout(r.Context(), 30*time.Second)\n\tdefer cancel()\n\tout, err := exec.CommandContext(ctx, filepath.Clean(p)).Output()\n\tres := map[string]any{\"output\": string(out)}\n\tif err != nil {\n\t\tres[\"error\"] = err.Error()\n\t}\n\tjson.NewEncoder(w).Encode(res)\n}\n\nfunc main() {\n\thttp.HandleFunc(\"/cobol_to.Program/Run\", run)\n\thttp.Handle(\"/\", http.FileServer(http.Dir(\"web\")))\n\tsrv := &http.Server{Addr: \"127.0.0.1:8080\", ReadHeaderTimeout: 10 * time.Second, ReadTimeout: 30 * time.Second, IdleTimeout: 60 * time.Second}\n\tsrv.ListenAndServe()\n}\n");
        w(out, "main.go", &m);
        w(out, "go.mod", "module legacyweb\n\ngo 1.21\n");
    } else {
        let mut lib = String::from("use std::process::Command;\n\nfn run(bin: &str) -> String {\n    match Command::new(bin).output() {\n        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),\n        Err(e) => format!(\"error: {e} (build.sh を先に実行してください)\"),\n    }\n}\n\npub const PROGRAMS: &[(&str, fn() -> String)] = &[\n");
        for (name, _, _) in progs {
            lib.push_str(&format!("    (\"{name}\", || run(\"bin/{name}\")),\n"));
        }
        lib.push_str("];\n");
        w(out, "src/lib.rs", &lib);
        w(out, "Cargo.toml", "[package]\nname = \"legacy-web\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n");
    }
    if s.backend == "go" {
        n += scaffold_web_only(out, s);
        return n + 2;
    }
    n += scaffold(out, s);
    n
}

/// Go の backend は main.go を自分で書くので、画面(web/)と DB の雛形だけを足す。
fn scaffold_web_only(out: &Path, s: &Stack) -> usize {
    let tmp = Stack { backend: "rust-axum".into(), frontend: s.frontend.clone(), db: s.db.clone() };
    let before = out.join("Cargo.toml").exists();
    let n = scaffold(out, &tmp);
    // scaffold が足した Rust 用のファイルは Go では使わない
    let _ = std::fs::remove_file(out.join("src/main.rs"));
    if !before {
        let _ = std::fs::remove_file(out.join("Cargo.toml"));
    }
    n.saturating_sub(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combos() {
        assert!(Stack::new("rust-axum", None, Some("mariadb")).is_ok());
        assert!(Stack::new("fastapi", Some("bootstrap-ts"), Some("mysql")).is_ok());
        assert!(Stack::new("rpoem", Some("bootstrap-ts"), None).is_err());
        assert!(Stack::new("fastapi", Some("rust-wasm"), None).is_err());
        assert!(Stack::new("cobol", None, None).is_err());
        assert_eq!(Stack::new("rporea", None, None).unwrap().frontend, "rust-wasm");
        assert_eq!(Stack::new("rust-axum", None, None).unwrap().converter_target(), "rust-poem");
    }
    #[test]
    fn legacy_detect() {
        let d = std::env::temp_dir().join("pl2pl_legacy_t");
        let _ = std::fs::create_dir_all(&d);
        std::fs::write(d.join("a.c"), "int main(void){return 0;}").unwrap();
        std::fs::write(d.join("lib.c"), "int f(void){return 1;}").unwrap();
        std::fs::write(d.join("h.f90"), "program h
print *, 1
end program h
").unwrap();
        let v = legacy_programs(&d);
        assert_eq!(v.len(), 2);
    }
    #[test]
    fn python_requirements_keep_fastapi() {
        let r = python_requirements("rfastapi\nuvicorn\njinja2\n", "");
        assert!(r.starts_with("fastapi>=") && r.contains("jinja2") && !r.contains("rfastapi"));
        assert_eq!(r.matches("uvicorn").count(), 1);
    }

    #[test]
    fn cargo_deps_gathered() {
        let c = cargo_with("[package]\nname = \"x\"\n\n[dependencies]\n# c\n", "axum = \"*\"\n");
        assert!(c.contains("[lib]") && c.trim_end().ends_with("axum = \"*\""));
        assert_eq!(c.matches("[dependencies]").count(), 1);
        let c = cargo_with("[package]\nname = \"x\"\n\n[lib]\npath = \"a\"\n\n[[bin]]\npath = \"b\"\n\n[dependencies]\ntokio = \"1\"\nkeep = \"1\"\n", "tokio = \"1\"\n");
        assert_eq!((c.matches("[lib]").count(), c.matches("[[bin]]").count(), c.matches("tokio =").count()), (1, 1, 1));
        assert!(c.contains("keep ="));
    }
}
