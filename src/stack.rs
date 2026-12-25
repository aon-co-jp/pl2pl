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

pub const BACKENDS: &[&str] = &[
    "rust-axum",
    "rust-poem",
    "fastapi",
    "rfastapi",
    "rpoem",
    "rporea",
    "go",
    "java",
    "java-servlet",
    "php",
    "laravel",
];
pub const FRONTENDS: &[&str] = &["bootstrap-ts", "rust-wasm", "none", "jsp", "react-ts"];

impl Stack {
    pub fn new(backend: &str, frontend: Option<&str>, db: Option<&str>) -> Result<Stack, String> {
        if !BACKENDS.contains(&backend) {
            return Err(format!(
                "backend は {} から選んでください",
                BACKENDS.join(" | ")
            ));
        }
        let wasm_only = matches!(backend, "rpoem" | "rporea");
        let python = backend.ends_with("fastapi");
        let default_frontend = match backend {
            "java" | "php" | "laravel" => "none",
            "java-servlet" => "jsp",
            _ if wasm_only => "rust-wasm",
            _ => "bootstrap-ts",
        };
        let frontend = frontend.unwrap_or(default_frontend);
        let db = db.unwrap_or("none");
        if !FRONTENDS.contains(&frontend) {
            return Err(format!(
                "frontend は {} から選んでください",
                FRONTENDS.join(" | ")
            ));
        }
        if db != "none" && crate::db::get(db).is_none() {
            return Err(format!("db は {} から選んでください", crate::db::names()));
        }
        let servlet_frontend = matches!(frontend, "jsp" | "react-ts");
        if backend == "java" && (frontend != "none" || db != "none") {
            return Err("java は JDK だけのアプリです(frontend=none、db=none)。画面や DB は java-servlet を選んでください。/ java is a JDK-only app (frontend=none, db=none); choose java-servlet for pages or a database.".into());
        }
        if backend == "php" && (!matches!(frontend, "none" | "react-ts") || db != "none") {
            return Err("php は PHP の標準機能だけのアプリです(frontend は none か react-ts、db=none)。DB の指定は laravel で選べます。/ php is a plain PHP app (frontend none or react-ts, db=none); use laravel to choose a database.".into());
        }
        if backend == "laravel"
            && (!matches!(frontend, "none" | "react-ts")
                || (db != "none" && crate::laravel::driver(db).is_none()))
        {
            return Err("laravel の frontend は none か react-ts、db は mysql・mariadb・tidb・postgres・cockroachdb・yugabytedb・aruaru-db・redshift・sqlite・sqlserver から選べます。/ laravel takes frontend none or react-ts and one of mysql, mariadb, tidb, postgres, cockroachdb, yugabytedb, aruaru-db, redshift, sqlite or sqlserver.".into());
        }
        if backend == "java-servlet" && !servlet_frontend {
            return Err("java-servlet の frontend は jsp か react-ts です。/ java-servlet takes jsp or react-ts.".into());
        }
        if frontend == "jsp" && backend != "java-servlet" {
            return Err("jsp は java-servlet 専用です。/ jsp is only for java-servlet.".into());
        }
        if frontend == "react-ts"
            && !matches!(
                backend,
                "java-servlet"
                    | "rust-axum"
                    | "rust-poem"
                    | "fastapi"
                    | "rfastapi"
                    | "php"
                    | "laravel"
            )
        {
            return Err("react-ts は java-servlet・rust-axum・rust-poem・fastapi・rfastapi・php・laravel で選べます(RPoem・RPoRea は rust-wasm か none)。/ react-ts is available for java-servlet, rust-axum, rust-poem, fastapi, rfastapi, php and laravel (RPoem and RPoRea take rust-wasm or none).".into());
        }
        if wasm_only && frontend == "bootstrap-ts" {
            return Err("rpoem / rporea は Bootstrap・TypeScript を使わない設計ですので、ご選択できません(rust-wasm か none を選んでください)。/ RPoem and RPoRea do not use Bootstrap or TypeScript by design, so they cannot be selected (choose rust-wasm or none).".into());
        }
        if python && frontend == "rust-wasm" {
            return Err("Python の backend で rust-wasm は選べません(bootstrap-ts か none)。/ rust-wasm cannot be selected with a Python backend (choose bootstrap-ts or none).".into());
        }
        Ok(Stack {
            backend: backend.into(),
            frontend: frontend.into(),
            db: db.into(),
        })
    }
    /// cobol_to / java_to に渡す `--target`
    pub fn converter_target(&self) -> &'static str {
        match self.backend.as_str() {
            "fastapi" => "fastapi",
            "rfastapi" => "rfastapi",
            "java" | "java-servlet" => "java",
            "php" => "php",
            "laravel" => "laravel",
            "rpoem" | "rporea" => "rpoem",
            _ => "rust-poem", // axum も poem も同じ Rust の登録表(PROGRAMS)から作る
        }
    }
    fn is_python(&self) -> bool {
        self.backend.ends_with("fastapi")
    }
    /// Rust(と、Rust の実行ファイルを呼ぶ Go)の出力で EXEC SQL を自動でつなぐときの (部品, 依存の行)
    pub fn sql_driver(&self) -> Option<(&'static str, &'static str)> {
        if !matches!(
            self.backend.as_str(),
            "rust-axum" | "rust-poem" | "rpoem" | "rporea" | "go"
        ) {
            return None;
        }
        match self.db.as_str() {
            "sqlite" => Some((include_str!("templates/rust_sqldb.rs"), "rusqlite = { version = \"0.37\", features = [\"bundled\"] }\n")),
            "mysql" | "mariadb" | "tidb" => Some((include_str!("templates/rust_mysqldb.rs"), "mysql = { version = \"28\", default-features = false, features = [\"minimal-rust\", \"native-tls\"] }\n")),
            "postgres" | "cockroachdb" | "yugabytedb" | "aruaru-db" => Some((include_str!("templates/rust_pgdb.rs"), "postgres = \"0.19\"\npostgres-native-tls = \"0.5\"\nnative-tls = \"0.2\"\n")),
            _ => None,
        }
    }
}

fn w(out: &Path, rel: &str, s: &str) {
    let p = out.join(rel);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(p, s);
}

/// 例の接続先(Python の書き方から、ドライバー名を外して Rust 向けにする)。
fn rust_url(d: &crate::db::Db) -> String {
    let (scheme, rest) = d.python.1.split_once("://").unwrap_or(("sqlite", "app.db"));
    let base = scheme.split('+').next().unwrap_or(scheme);
    if d.sqlx == Some("sqlite") {
        return "sqlite://app.db".to_string();
    }
    let base = if d.sqlx == Some("postgres") {
        "postgres"
    } else {
        base
    };
    format!("{base}://{rest}")
}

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

const AXUM_MAIN: &str = include_str!("templates/axum_main.rs");

const POEM_MAIN: &str = include_str!("templates/poem_main.rs");

const RPOREA_MAIN: &str = include_str!("templates/rporea_main.rs");

/// 画面なし(frontend=none)のときは、画面の部分(web-begin〜web-end と // web の行)を取り除く。
fn without_web(main: &str) -> String {
    let mut skip = false;
    let mut out = String::new();
    for line in main.lines() {
        match line.trim() {
            "// web-begin" => skip = true,
            "// web-end" => skip = false,
            t if skip || t.ends_with("// web") => {}
            _ => {
                out.push_str(line);
                out.push(char::from(10));
            }
        }
    }
    out
}

const RPOEM_MAIN: &str = r#"// RPoem / RPoRea の入口: open-runo-connect-server の Service として `cobol_to.Program/Run` を提供する。
// 1 つの口で gRPC / gRPC-web / Connect(JSON も可)を受ける。登録表 cobol_to_out::PROGRAMS を呼ぶ。
// 外部の CALL が未登録のプログラムなどで落ちても、サーバーは止まらずエラーを返す。
use async_trait::async_trait;
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{body::Incoming, service::service_fn, HeaderMap};
use hyper_util::{rt::{TokioExecutor, TokioIo}, server::conn::auto};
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
        // web-begin
        match req.uri().path() {
            "/" | "/index.html" => return plain(200, "text/html; charset=utf-8", include_str!("../web/index.html")),
            "/app.js" => return plain(200, "text/javascript; charset=utf-8", include_str!("../web/app.js")),
            "/style.css" => return plain(200, "text/css; charset=utf-8", include_str!("../web/style.css")),
            _ => {}
        }
        // web-end
        return plain(404, "text/plain; charset=utf-8", "not found");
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
    /// 元のプログラムの終了コード(0 は省かれる)
    #[prost(int32, tag = "2")]
    exit: i32,
}

/// 登録表の戻り値: 文字列(変換した COBOL)か、(出力, 終了コード)(元のプログラムの橋渡し)
trait Outcome {
    fn split(self) -> (String, i32);
}

impl Outcome for String {
    fn split(self) -> (String, i32) {
        (self, 0)
    }
}

impl Outcome for (String, i32) {
    fn split(self) -> (String, i32) {
        self
    }
}

fn field(name: &str, number: i32, kind: Type) -> FieldDescriptorProto {
    FieldDescriptorProto { name: Some(name.into()), number: Some(number), label: Some(Label::Optional as i32), r#type: Some(kind as i32), json_name: Some(name.into()), ..Default::default() }
}

fn pool() -> DescriptorPool {
    let msg = |n: &str, fields: Vec<FieldDescriptorProto>| DescriptorProto { name: Some(n.into()), field: fields, ..Default::default() };
    let file = FileDescriptorProto {
        name: Some("cobol_to/program.proto".into()),
        package: Some("cobol_to".into()),
        syntax: Some("proto3".into()),
        message_type: vec![
            msg("RunRequest", vec![field("program", 1, Type::String)]),
            msg("RunReply", vec![field("output", 1, Type::String), field("exit", 2, Type::Int32)]),
        ],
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
        // 同期処理なので別スレッドで実行する(panic も JoinError になる)
        let job = tokio::time::timeout(std::time::Duration::from_secs(30), tokio::task::spawn_blocking(*f));
        let out = job.await.map_err(|_| Status::new(code::DEADLINE_EXCEEDED, "program timed out"))?.map_err(|_| Status::new(code::INTERNAL, "program failed (see server log)"))?;
        let (output, exit) = out.split();
        Ok(Output::unary(RunReply { output, exit }.encode_to_vec()))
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
            // HTTP/1.1 と h2c(素の gRPC)を同じ口で受ける
            let _ = auto::Builder::new(TokioExecutor::new()).serve_connection(TokioIo::new(s), f).await;
        });
    }
}
"#;

/// 版の系列を固定(メジャー更新で勝手に壊れないように)。
// opentelemetry-api 1.46.0 は最新の FastAPI と合わず全リクエストが 500 になるので、その版だけ除く
const PY_REQUIREMENTS: &str = "fastapi>=0.115,<1\nuvicorn>=0.30,<1\nopentelemetry-api!=1.46.0\n";

const PY_MAIN: &str = include_str!("templates/fastapi_main.py");

/// `--db` を指定した Python の出力: EXEC SQL を DATABASE_URL の接続へつなぐ。
const PY_DB: &str = include_str!("templates/python_db.py");
const PY_DB_TAIL: &str = "\n# DB(--db): DATABASE_URL を設定すると EXEC SQL はその接続を使う\nimport sqldb\nfrom app import PROGRAMS\n\nif sqldb.install(PROGRAMS.values()):\n    _run_without_db = run_program\n\n    def run_program(data: dict) -> dict:\n        with sqldb.unit():\n            return _run_without_db(data)\n";

/// 固定した版の一覧に、変換元が足した他の依存を引き継ぐ。
fn python_requirements(current: &str, database: &str) -> String {
    let base = format!("{PY_REQUIREMENTS}{database}");
    let name = |line: &str| {
        line.split(['<', '>', '=', '!', '[', ' '])
            .next()
            .unwrap_or("")
            .to_string()
    };
    // rfastapi は PyPI から入る前提にせず、main.py で任意に読み込む
    let kept: String = current
        .lines()
        .filter(|l| {
            !l.is_empty() && name(l) != "rfastapi" && base.lines().all(|b| name(b) != name(l))
        })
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
        if let Some(d) = crate::db::get(&s.db) {
            put("db/schema.sql", d.schema);
            let url = if s.is_python() {
                d.python.1.to_string()
            } else {
                rust_url(d)
            };
            let hint = if d.name == "aruaru-db" {
                "# aruaru-db only (pgwire). MongoDB is optional and disabled.\n"
            } else {
                ""
            };
            put(".env.example", &format!("{hint}DATABASE_URL={url}\n"));
        }
    }
    match s.frontend.as_str() {
        "bootstrap-ts" => {
            put("web/index.html", HTML);
            put("web/style.css", CSS);
            put("web/app.ts", TS);
            put("web/app.js", JS); // tsc が無くても動くよう、同じ中身の素の JS も置く
            put("web/tsconfig.json", TSCONFIG);
        }
        "react-ts" => {
            // React の画面は frontend/ で組み立てて web/ へ出力する。組み立てる前は案内を表示する
            put(
                "frontend/index.html",
                include_str!("templates/react/index.html"),
            );
            put(
                "frontend/src/main.tsx",
                include_str!("templates/react/main.tsx"),
            );
            put(
                "frontend/src/App.tsx",
                include_str!("templates/react/App.tsx"),
            );
            put(
                "frontend/vite.config.ts",
                include_str!("templates/react/vite.config.ts"),
            );
            put(
                "frontend/package.json",
                include_str!("templates/javaweb/package.json"),
            );
            put(
                "frontend/tsconfig.json",
                include_str!("templates/javaweb/tsconfig.json"),
            );
            put("web/index.html", "<!doctype html>\n<meta charset=\"utf-8\">\n<p>画面は未ビルドです。<code>cd frontend &amp;&amp; npm install &amp;&amp; npm run build</code> を実行してください。<br>The page is not built yet: run the command above.</p>\n");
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
    // rporea は画面を Reaxt の SSR(src/main.rs)で作るので、静的な index.html は置かない
    if s.backend == "rporea" && s.frontend != "none" {
        let _ = std::fs::remove_file(out.join("web/index.html"));
        w(out, "web/README.md", "画面は src/main.rs の Reaxt(SSR)です。app.js と style.css を配ります。WASM 化はまだ行っていません。
");
    }
    if s.is_python() {
        let extra = crate::db::get(&s.db).map_or("", |d| d.python.0);
        let cur = std::fs::read_to_string(out.join("requirements.txt")).unwrap_or_default();
        put("requirements.txt", &python_requirements(&cur, extra));
        let mut main = if s.backend == "rfastapi" {
            format!("{PY_MAIN}{RFASTAPI_TAIL}")
        } else {
            PY_MAIN.to_string()
        };
        if s.db != "none" {
            put("sqldb.py", PY_DB);
            main.push_str(PY_DB_TAIL);
        }
        put("main.py", &main);
        return n;
    }
    // Rust 系
    let (web_dep0, main_rs) = match s.backend.as_str() {
        "rust-axum" => ("axum = \"0.8\"\ntower-http = { version = \"0.7\", features = [\"fs\", \"set-header\"] }\nserde_json = \"1\"\n".to_string(), AXUM_MAIN),
        "rust-poem" => ("poem = { version = \"3\", features = [\"static-files\"] }\nserde_json = \"1\"\n".to_string(), POEM_MAIN),
        "rporea" => (rporea_deps(), RPOREA_MAIN),
        _ => (rpoem_deps(), RPOEM_MAIN), // RPoem / RPoRea: RPoem の open-runo-connect-server に載せる(置き場所は環境変数 RPOEM_DIR、既定 ../RPoem)
    };
    let web_dep: &str = &web_dep0;
    let mut deps = String::new();
    if matches!(s.backend.as_str(), "rust-axum" | "rust-poem") {
        deps.push_str("tokio = { version = \"1\", features = [\"macros\", \"rt-multi-thread\", \"net\", \"time\"] }\n");
    }
    deps.push_str(web_dep);
    let driver = s.sql_driver();
    let sql = if driver.is_some() {
        sql_programs(out)
    } else {
        vec![]
    };
    if let Some((source, dependency)) = driver.filter(|_| !sql.is_empty()) {
        let lib = std::fs::read_to_string(out.join("src/lib.rs")).unwrap_or_default();
        put("src/lib.rs", &wire_sqlite(&lib, &sql));
        put("src/sqldb.rs", source);
        deps.push_str(dependency);
    } else if let Some(d) = crate::db::get(&s.db) {
        // 使うまではコメントにして、不要な依存(ビルド時間・脆弱性対応)を増やさない
        match d.sqlx {
            Some(feat) => deps.push_str(&format!("# DB を使うコードを書くときに次の行の # を外す\n# sqlx = {{ version = \"0.9\", features = [\"runtime-tokio\", \"{feat}\"] }}\n")),
            None => deps.push_str(&format!("# sqlx は {} に対応していません。専用のクレートを選んで足してください。/ sqlx does not support {}; add a dedicated crate.\n", d.name, d.name)),
        }
    }
    let cargo = std::fs::read_to_string(out.join("Cargo.toml")).unwrap_or_default();
    put("Cargo.toml", &cargo_with(&cargo, &deps));
    let main_rs = match s.frontend.as_str() {
        "none" => without_web(main_rs),
        _ => main_rs.to_string(),
    };
    put("src/main.rs", &main_rs);
    put(".github/dependabot.yml", DEPENDABOT);
    n
}

/// 登録表の、EXEC SQL を使うプログラムを `sqldb::unit` で包む。
fn wire_sqlite(lib: &str, programs: &[String]) -> String {
    let mut out = lib.to_string();
    for name in programs {
        out = out.replace(&format!("(\"{name}\", programs::{name}::run),"), &format!("(\"{name}\", || sqldb::unit(programs::{name}::set_sql_handler, programs::{name}::run)),"));
    }
    format!("{out}\npub mod sqldb;\n")
}

fn rporea_deps() -> String {
    let r = std::env::var("RPOREA_DIR")
        .unwrap_or_else(|_| "../RPoRea".into())
        .replace(char::from(92), "/");
    format!(
        "rporea = {{ path = \"{r}/rporea\" }}
serde_json = \"1\"
tokio = {{ version = \"1\", features = [\"macros\", \"rt-multi-thread\"] }}
"
    )
}

fn rpoem_deps() -> String {
    let r = std::env::var("RPOEM_DIR")
        .unwrap_or_else(|_| "../RPoem".into())
        .replace(char::from(92), "/");
    format!("open-runo-connect-server = {{ path = \"{r}/crates/open-runo-connect-server\" }}\nasync-trait = \"0.1\"\nbytes = \"1\"\nhttp-body-util = \"0.1\"\nhyper = {{ version = \"1\", features = [\"server\", \"http1\", \"http2\"] }}\nhyper-util = {{ version = \"0.1\", features = [\"tokio\", \"server-auto\"] }}\nprost = \"0.14\"\nprost-types = \"0.14\"\nprost-reflect = \"0.16\"\ntokio = {{ version = \"1\", features = [\"full\"] }}\n")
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

/// 橋渡しで呼ぶ「実行できるプログラム」を集める。(名前, 言語, 相対パス)
/// C / C++ / Fortran / Go は main(PROGRAM)を持つファイル、Python / PHP は Web フレームワークを
/// 使わないディレクトリの、字下げ無しの出力(または `__main__`)を持つスクリプト。
pub fn legacy_programs(dir: &Path) -> Vec<(String, &'static str, String)> {
    scan_programs(dir).0
}

/// 橋渡しの対象にできなかったソース(相対パスと理由)。Web フレームワークの変換に回る Python / PHP は含めない。
pub fn skipped_programs(dir: &Path) -> Vec<(String, &'static str)> {
    scan_programs(dir).1
}

type Programs = Vec<(String, &'static str, String)>;

fn scan_programs(dir: &Path) -> (Programs, Vec<(String, &'static str)>) {
    let (_, _, py_frameworks, php_framework_files) = crate::web::detect(dir);
    let mut skipped = vec![];
    let mut v: Programs = vec![];
    let exts = [
        "c", "cc", "cpp", "cxx", "f", "for", "f77", "f90", "f95", "f03", "f08", "go", "py", "php",
        "rb", "pl",
    ];
    for (p, rel) in crate::util::files(dir, &exts) {
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let t = crate::util::read(&p);
        let has_main = t.contains("main(") || t.contains("main (");
        let top = |starts: &[&str]| t.lines().any(|l| starts.iter().any(|s| l.starts_with(s)));
        let (lang, runnable) = match ext.as_str() {
            "c" => ("c", has_main),
            "cc" | "cpp" | "cxx" => ("cpp", has_main),
            // Web サーバー(止まらないプログラム)は呼び出しの橋渡しにできない
            "go" => (
                "go",
                top(&["package main"]) && top(&["func main("]) && !t.contains("ListenAndServe"),
            ),
            "py" => (
                "python",
                py_frameworks.is_empty() && top(&["print(", "if __name__"]),
            ),
            "php" => (
                "php",
                php_framework_files == 0
                    && t.contains("<?php")
                    && top(&["echo ", "print ", "printf(", "<?php echo "]),
            ),
            "rb" => (
                "ruby",
                !crate::web::uses_script_framework("rb", &t)
                    && top(&[
                        "puts ",
                        "puts(",
                        "print ",
                        "print(",
                        "printf",
                        "p ",
                        "$stdout.",
                        "if __FILE__",
                    ]),
            ),
            // `.pl` は Prolog のこともあるので、字下げ無しの Perl の出力があるものだけ
            "pl" => (
                "perl",
                !crate::web::uses_script_framework("pl", &t)
                    && top(&["print ", "print(", "printf", "say "]),
            ),
            _ => (
                "fortran",
                t.lines()
                    .any(|l| l.trim_start().to_lowercase().starts_with("program ")),
            ),
        };
        let rels = rel.to_string_lossy().replace(char::from(92), "/");
        if !runnable {
            let why = match lang {
                "c" | "cpp" => "main が無い(同じフォルダーのプログラムで必要なら一緒にリンクします) / no main (linked into programs in the same folder when needed)",
                "fortran" => "PROGRAM 文が無い(同じフォルダーのプログラムで必要なら一緒にリンクします) / no PROGRAM statement (linked into programs in the same folder when needed)",
                "go" => "単独で終わる main が無い(package main の分割ファイルは一緒にビルドします) / no main that terminates (split package main files are built together)",
                "python" if py_frameworks.is_empty() => "字下げ無しの print や __main__ が無い(import 用には写します) / no top-level print or __main__ (still copied for import)",
                "php" if php_framework_files == 0 => "字下げ無しの出力が無い(読み込み用には写します) / no top-level output (still copied for require)",
                "ruby" | "perl" if crate::web::uses_script_framework(&ext, &t) => "Web フレームワークを使うので橋渡しできません(web での変換は未対応) / uses a web framework (not bridged; web conversion is not implemented)",
                "ruby" | "perl" => "字下げ無しの出力が無い(読み込み用には写します) / no top-level output (still copied for require)",
                _ => continue,
            };
            skipped.push((rels, why));
            continue;
        }
        let stem = rels.rsplit_once('.').map_or(rels.as_str(), |(s, _)| s);
        let mut name: String = stem
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        while v.iter().any(|(n, _, _)| *n == name) {
            name = format!("{name}_{lang}"); // hello.c と hello.py のような同名は言語で区別する
        }
        v.push((name, lang, rels));
    }
    (v, skipped)
}

/// build.sh に埋め込むパスを 1 つの引数にする(ファイル名の空白や記号をシェルに解釈させない)。
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// C / C++ の分割されたソース: main を持たないファイルを、同じフォルダーのプログラム用に先にコンパイルする。ヘッダーも写す。
/// 返り値は main のパスごとの (include 指定, 一緒にリンクするオブジェクトの指定)。
fn companion_objects(
    out: &Path,
    src: &Path,
    progs: &[(String, &'static str, String)],
    build: &mut String,
) -> std::collections::HashMap<String, (String, String)> {
    let copy = |p: &Path, rel: &str| {
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(p, to);
    };
    let slash = |p: &Path| p.to_string_lossy().replace(char::from(92), "/");
    let dir_of = |rel: &str| {
        rel.rsplit_once('/')
            .map_or(String::new(), |(d, _)| d.to_string())
    };
    let mut links = std::collections::HashMap::new();
    fortran_objects(out, src, progs, build, &mut links);
    if !progs
        .iter()
        .any(|(_, lang, _)| matches!(*lang, "c" | "cpp"))
    {
        return links;
    }
    let mut include_dirs = std::collections::BTreeSet::new();
    for (p, rel) in crate::util::files(src, &["h", "hh", "hpp", "hxx", "inc"]) {
        let rel = slash(&rel);
        copy(&p, &rel);
        let d = dir_of(&rel);
        include_dirs.insert(if d.is_empty() {
            "legacy".to_string()
        } else {
            format!("legacy/{d}")
        });
    }
    let includes: String = include_dirs
        .iter()
        .map(|d| format!(" -I{}", sh_quote(d)))
        .collect();
    // (フォルダー, C++ か) → main を持たないソース
    let mut parts: std::collections::BTreeMap<(String, bool), Vec<String>> = Default::default();
    for (p, rel) in crate::util::files(src, &["c", "cc", "cpp", "cxx"]) {
        let text = crate::util::read(&p);
        if text.contains("main(") || text.contains("main (") {
            continue;
        }
        let rel = slash(&rel);
        copy(&p, &rel);
        let cpp = !rel.to_lowercase().ends_with(".c");
        parts.entry((dir_of(&rel), cpp)).or_default().push(rel);
    }
    let mut objects: std::collections::BTreeMap<(String, bool), String> = Default::default();
    for (k, (key, files)) in parts.into_iter().enumerate() {
        build.push_str("mkdir -p obj\n");
        for (i, rel) in files.iter().enumerate() {
            let cc = if key.1 { "g++" } else { "gcc" };
            let obj = format!("obj/{k}_{i}.o");
            // 単独でコンパイルできないファイル(別のファイルに取り込まれる断片など)があっても止めない
            build.push_str(&format!("rm -f {obj}\n{cc} -O2{includes} -c {} -o {obj} || echo 'skipped a source without main' >&2\n", sh_quote(&format!("legacy/{rel}"))));
        }
        objects.insert(key, format!("obj/{k}_*.o"));
    }
    for (_, lang, rel) in progs {
        let cpp = match *lang {
            "c" => false,
            "cpp" => true,
            _ => continue,
        };
        let d = dir_of(rel);
        // C++ のプログラムは、同じフォルダーの C のソースも使える
        let globs: Vec<&str> = [(d.clone(), true), (d.clone(), false)]
            .iter()
            .filter(|key| cpp || !key.1)
            .filter_map(|key| objects.get(key).map(String::as_str))
            .collect();
        let with = if globs.is_empty() {
            String::new()
        } else {
            format!(" $(ls {} 2>/dev/null)", globs.join(" "))
        };
        links.insert(rel.clone(), (includes.clone(), with));
    }
    links
}

const FORTRAN_EXTS: [&str; 7] = ["f", "for", "f77", "f90", "f95", "f03", "f08"];

fn is_fortran_program(text: &str) -> bool {
    text.lines()
        .any(|l| l.trim_start().to_lowercase().starts_with("program "))
}

/// Fortran の分割されたソース(モジュールや副プログラム): PROGRAM 文の無いファイルを、同じフォルダーのプログラム用に先にコンパイルする。
fn fortran_objects(
    out: &Path,
    src: &Path,
    progs: &[(String, &'static str, String)],
    build: &mut String,
    links: &mut std::collections::HashMap<String, (String, String)>,
) {
    if !progs.iter().any(|(_, lang, _)| *lang == "fortran") {
        return;
    }
    let slash = |p: &Path| p.to_string_lossy().replace(char::from(92), "/");
    let dir_of = |rel: &str| {
        rel.rsplit_once('/')
            .map_or(String::new(), |(d, _)| d.to_string())
    };
    let copy = |p: &Path, rel: &str| {
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(p, to);
    };
    // INCLUDE で取り込まれるファイル
    for (p, rel) in crate::util::files(src, &["inc", "fi", "h"]) {
        copy(&p, &slash(&rel));
    }
    let mut parts: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (p, rel) in crate::util::files(src, &FORTRAN_EXTS) {
        if is_fortran_program(&crate::util::read(&p)) {
            continue;
        }
        let rel = slash(&rel);
        copy(&p, &rel);
        parts.entry(dir_of(&rel)).or_default().push(rel);
    }
    let mut objects = std::collections::BTreeMap::new();
    for (k, (dir, files)) in parts.into_iter().enumerate() {
        let mods = format!("obj/f{k}");
        build.push_str(&format!("mkdir -p {mods}\n"));
        let compile: Vec<(String, String)> = files
            .iter()
            .enumerate()
            .map(|(i, rel)| {
                let obj = format!("obj/f{k}_{i}.o");
                (
                    obj.clone(),
                    format!(
                        "gfortran -O2 -J{mods} -I{mods} -c {} -o {obj}",
                        sh_quote(&format!("legacy/{rel}"))
                    ),
                )
            })
            .collect();
        for (obj, _) in &compile {
            build.push_str(&format!("rm -f {obj}\n"));
        }
        // モジュールの依存順は調べず、成功するまで(最大でファイル数の回数)くり返す
        if compile.len() > 1 {
            build.push_str(&format!("for pass in $(seq {}); do\n", compile.len() - 1));
            for (obj, cmd) in &compile {
                build.push_str(&format!("  [ -f {obj} ] || {cmd} 2>/dev/null || true\n"));
            }
            build.push_str("done\n");
        }
        for (obj, cmd) in &compile {
            build.push_str(&format!(
                "[ -f {obj} ] || {cmd} || echo 'skipped a source without PROGRAM' >&2\n"
            ));
        }
        objects.insert(
            dir,
            (
                format!(" -J{mods} -I{mods}"),
                format!(" $(ls obj/f{k}_*.o 2>/dev/null)"),
            ),
        );
    }
    for (_, lang, rel) in progs {
        if *lang == "fortran" {
            if let Some(found) = objects.get(&dir_of(rel)) {
                links.insert(rel.clone(), found.clone());
            }
        }
    }
}

/// 同じフォルダーにある、main を持たない `package main` の Go ファイル(`go build` に一緒に渡す)。
fn go_companions(out: &Path, src: &Path, rel: &str) -> String {
    let dir = rel.rsplit_once('/').map_or("", |(d, _)| d);
    let mut with = String::new();
    for (p, other) in crate::util::files(src, &["go"]) {
        let other = other.to_string_lossy().replace(char::from(92), "/");
        if other.rsplit_once('/').map_or("", |(d, _)| d) != dir || other.ends_with("_test.go") {
            continue;
        }
        let text = crate::util::read(&p);
        if !text.lines().any(|l| l.starts_with("package main"))
            || text.lines().any(|l| l.starts_with("func main("))
        {
            continue;
        }
        let to = out.join("legacy").join(&other);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(&p, to);
        with.push(' ');
        with.push_str(&sh_quote(&format!("legacy/{other}")));
    }
    with
}

/// Python / PHP / Ruby / Perl のスクリプトが読み込む別ファイル(import / require)を、同じ相対位置に写す。
fn copy_script_modules(out: &Path, src: &Path, progs: &[(String, &'static str, String)]) {
    let used = |lang: &str| progs.iter().any(|(_, l, _)| *l == lang);
    let mut exts: Vec<&str> = vec![];
    if used("python") {
        exts.push("py");
    }
    if used("php") {
        exts.extend(["php", "inc"]);
    }
    if used("ruby") {
        exts.push("rb");
    }
    if used("perl") {
        exts.extend(["pl", "pm"]);
    }
    if exts.is_empty() {
        return;
    }
    for (p, rel) in crate::util::files(src, &exts) {
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(p, to);
    }
}

/// プログラムが相対パスで読むことの多いデータファイルを写す。秘密が入りやすい形式(json や env など)は写さない。
fn copy_data_files(out: &Path, src: &Path) -> usize {
    let mut n = 0;
    for (p, rel) in crate::util::files(src, &["txt", "csv", "tsv", "dat"]) {
        if std::fs::metadata(&p).map_or(true, |m| m.len() > 1024 * 1024) {
            continue;
        }
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if std::fs::copy(&p, to).is_ok() {
            n += 1;
        }
    }
    n
}

/// 実行用の小さな起動スクリプトを bin/名前 に置く。元のソースがあるフォルダーを作業場所にする
/// (元のプログラムが相対パスで読むファイルを見つけられるように)。
fn launcher(name: &str, rel: &str, command: &str) -> String {
    let dir = rel
        .rsplit_once('/')
        .map_or(String::new(), |(d, _)| format!("/{d}"));
    let script = format!("#!/bin/sh\nbin=$(cd \"$(dirname \"$0\")\" && pwd)\ncd \"$bin\"/../legacy{} && exec {command} \"$@\"\n", if dir.is_empty() { String::new() } else { sh_quote(&dir) });
    format!(
        "printf %s {} > bin/{name}\nchmod +x bin/{name}\n",
        sh_quote(&script)
    )
}

/// COBOL の web 出力の使い方で README.md を書き直す(変換器の README には選んだ組み合わせの起動手順が無い)。
pub fn write_cobol_readme(out: &Path, s: &Stack) {
    let read = |p: &str| std::fs::read_to_string(out.join(p)).unwrap_or_default();
    let names = if s.is_python() {
        read("app.py")
            .lines()
            .filter_map(|l| {
                l.trim()
                    .strip_prefix('"')?
                    .split_once("\": ")
                    .filter(|(_, v)| v.ends_with(".run,"))
                    .map(|(n, _)| n.to_string())
            })
            .collect()
    } else {
        registered_programs(&read("src/lib.rs"))
    };
    let start = match s.backend.as_str() {
        "fastapi" | "rfastapi" => {
            "pip install -r requirements.txt\nuvicorn main:web --host 127.0.0.1 --port 8080"
        }
        "go" => "sh build.sh\ngo run .",
        _ => "cargo run --release",
    };
    let start = if s.frontend == "react-ts" {
        format!("(cd frontend && npm install && npm run build)\n{start}")
    } else {
        start.to_string()
    };
    let needs = match s.backend.as_str() {
        "rpoem" => "\n- 依存の場所 / dependency location: `RPOEM_DIR`(生成時の指定、既定 `../RPoem`)",
        "rporea" => "\n- 依存の場所 / dependency location: `RPOREA_DIR`(生成時の指定、既定 `../RPoRea`)",
        _ if s.is_python() && s.db != "none" => "
- DB: 環境変数 `DATABASE_URL`(書き方は `.env.example`、秘密はコミットしない)を設定して起動すると、EXEC SQL はその接続を使います。1回の呼び出しが1つのまとまりです(正常終了で COMMIT)。SQLite 以外は未確認。/ Set `DATABASE_URL` (see `.env.example`; never commit secrets) to run EXEC SQL on that connection. One call is one transaction (committed on success). Only SQLite is verified.",
        _ => "",
    };
    let list: String = names.iter().map(|n| format!("- `{n}`\n")).collect();
    let first = names.first().map_or("hello", String::as_str);
    let sql = if sql_programs(out).is_empty() {
        ""
    } else if s.sql_driver().is_some() && s.db != "sqlite" {
        "\n- DB: EXEC SQL は環境変数 `DATABASE_URL`(mysql://… か postgres://…、秘密はコミットしない)の接続で実行します。暗号化は `sslmode` に従い(MySQL 系は `?sslmode=require` を付けたときだけ)、証明書を確かめます(Linux のビルドには OpenSSL の開発用ファイルが必要)。未設定なら SQLCODE -1。1回の呼び出しが1つのまとまりです。/ EXEC SQL runs on the connection in `DATABASE_URL` (mysql://… or postgres://…; never commit secrets); without it SQLCODE is -1. TLS follows `sslmode` (MySQL family: only with `?sslmode=require`) and verifies certificates (building on Linux needs the OpenSSL development files). One call is one transaction."
    } else if s.sql_driver().is_some() {
        "\n- DB: EXEC SQL は SQLite で実行します。ファイルは環境変数 `COBOL_SQL_DB`(無ければ呼び出しごとのメモリ上)。1回の呼び出しが1つのまとまりです。/ EXEC SQL runs on SQLite; set `COBOL_SQL_DB` to a file (otherwise in memory per call). One call is one transaction. Building needs a C compiler."
    } else {
        "\n- EXEC SQL を使うプログラムは、`set_sql_handler` で DB の実行先を登録するまで SQLCODE -1 になります。/ Programs using EXEC SQL return SQLCODE -1 until you register a handler with `set_sql_handler`."
    };
    w(out, "README.md", &format!(
        "# pl2pl web: COBOL ({backend})

COBOL_to が変換したプログラムを呼び出します。判定の結果は `COBOL_to-REPORT.md`。/ Calls the programs converted by COBOL_to; see `COBOL_to-REPORT.md` for the detection report.

## 起動 / Run

```sh
{start}
```

- 待ち受け / listens on `127.0.0.1:8080`{needs}{sql}

## 呼び方 / Call

```sh
curl -H 'content-type: application/json' -H 'x-reaxt: 1' \\
  -d '{{\"program\":\"{first}\"}}' http://127.0.0.1:8080/cobol_to.Program/Run
```

- 応答 / reply: `output`。404: 無い名前 / unknown name。413 または 429: 64KiB を超える要求 / request over 64 KiB。500: プログラムの失敗 / program failure。504 など時間切れ: 30秒 / timeout after 30 s

## プログラム / Programs

{list}",
        backend = s.backend
    ));
}

/// 橋渡しの出力の使い方(起動のしかた・呼び方・応答・写るファイル)。
fn legacy_readme(progs: &[(String, &'static str, String)], backend: &str) -> String {
    let start = match backend {
        "fastapi" | "rfastapi" => {
            "pip install -r requirements.txt\nuvicorn main:web --host 127.0.0.1 --port 8080"
        }
        "go" => "go run .",
        _ => "cargo run --release",
    };
    let needs = match backend {
        "rpoem" => {
            "\n- 依存の場所 / dependency location: `RPOEM_DIR`(生成時の指定、既定 `../RPoem`)"
        }
        "rporea" => {
            "\n- 依存の場所 / dependency location: `RPOREA_DIR`(生成時の指定、既定 `../RPoRea`)"
        }
        _ => "",
    };
    let list: String = progs
        .iter()
        .map(|(name, lang, rel)| format!("| `{name}` | {lang} | `legacy/{rel}` |\n"))
        .collect();
    let first = progs.first().map_or("hello", |(name, _, _)| name.as_str());
    format!(
        "# pl2pl web: 橋渡し / program bridge ({backend})

元のソースは書き換えず、そのままビルドして呼び出します。/ The original sources are built unchanged and called.

## 起動 / Run

```sh
sh build.sh
{start}
```

- 待ち受け / listens on `127.0.0.1:8080`{needs}

## 呼び方 / Call

```sh
curl -H 'content-type: application/json' -H 'x-reaxt: 1' \\
  -d '{{\"program\":\"{first}\"}}' http://127.0.0.1:8080/cobol_to.Program/Run
```

- 応答 / reply: `output`(標準出力、1MiB まで / stdout up to 1 MiB)。終了コードが0以外なら `exit` / `exit` when the code is not 0(Python backend は常に返します / the Python backends always return it; Go は `error` も / Go also returns `error`)
- 404: 無い名前 / unknown name。413 または 429: 64KiB を超える要求 / request over 64 KiB。500: 異常終了や未ビルド / crash or not built。504 など時間切れ: 30秒 / timeout after 30 s

## プログラム / Programs

| 名前 / name | 言語 / language | ソース / source |
|---|---|---|
{list}
## 作業場所とファイル / Working directory and files

- 各プログラムは元のソースがある `legacy/` の下のフォルダーで動きます。相対パスで書き出すファイルもそこにできます。/ Each program runs in its source folder under `legacy/`; files it writes by relative path appear there.
- `txt`・`csv`・`tsv`・`dat`(1MiB 以下)は自動で写します。`json` や `.env` など他のファイルは、必要なら同じ場所へ手で置いてください。/ `txt`, `csv`, `tsv` and `dat` files up to 1 MiB are copied. Place other files such as `json` or `.env` by hand if needed.
- プログラムの引数と標準入力は渡しません。/ No arguments or stdin are passed to the programs.
"
    )
}

/// 元のプログラムをそのまま(書き換えずに)ビルドして、選んだ backend から呼べる形にする橋渡し。標準出力を返す。
pub fn scaffold_legacy(
    out: &Path,
    src: &Path,
    progs: &[(String, &'static str, String)],
    s: &Stack,
) -> usize {
    let mut build = String::from("#!/bin/sh\n# 元のソースをそのまま使う(必要なものだけ: gcc / g++ / gfortran / go / python3 / php / ruby / perl)\nset -e\ncd \"$(dirname \"$0\")\"\nmkdir -p bin\n");
    let links = companion_objects(out, src, progs, &mut build);
    copy_script_modules(out, src, progs);
    let data = copy_data_files(out, src);
    if data > 0 {
        println!("データファイル(txt / csv / tsv / dat、1MiB 以下){data} 個を legacy/ に写しました。/ Copied {data} data file(s) (txt, csv, tsv, dat up to 1 MiB) into legacy/.");
    }
    for (name, lang, rel) in progs {
        let from = src.join(rel);
        let to = out.join("legacy").join(rel);
        if let Some(d) = to.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::copy(&from, &to);
        let source = sh_quote(&format!("legacy/{rel}"));
        let compiled = format!("\"$bin\"/{name}.bin");
        build.push_str(&match *lang {
            "go" => format!("go build -o bin/{name}.bin {source}{}\n", go_companions(out, src, rel)) + &launcher(name, rel, &compiled),
            // スクリプトは書き換えず、起動スクリプトから呼ぶ
            "python" | "php" | "ruby" | "perl" => {
                // Perl は既定で現在のフォルダーを探さないので、同じフォルダーの .pm を読めるように -I. を付ける
                let (run, options) = match *lang {
                    "python" => ("python3", ""),
                    "perl" => ("perl", " -I."),
                    other => (other, ""),
                };
                let file = rel.rsplit_once('/').map_or(rel.as_str(), |(_, f)| f);
                format!("command -v {run} >/dev/null\n") + &launcher(name, rel, &format!("{run}{options} {}", sh_quote(&format!("./{file}"))))
            }
            _ => {
                let cc = match *lang { "c" => "gcc", "cpp" => "g++", _ => "gfortran" };
                let target = format!("bin/{name}.bin");
                let compile = match links.get(rel) {
                    // まず main のファイルだけでリンクする。足りない時だけ全部を足すので、
                    // 無関係なファイルの同名の関数が黙って使われることはない(重複はエラーになる)
                    Some((includes, with)) if !with.is_empty() => format!("{cc} -O2{includes} {source} -o {target} -lm 2>/dev/null ||\n  {cc} -O2{includes} {source}{with} -o {target} -lm\n"),
                    Some((includes, _)) => format!("{cc} -O2{includes} {source} -o {target} -lm\n"),
                    None => format!("{cc} -O2 {source} -o {target}\n"),
                };
                compile + &launcher(name, rel, &compiled)
            }
        });
    }
    w(out, "build.sh", &build);
    w(out, "README.md", &legacy_readme(progs, &s.backend));
    let mut n = 2 + progs.len();
    if s.is_python() {
        let mut app = String::from(include_str!("templates/legacy_app.py"));
        app.push_str("PROGRAMS = {\n");
        for (name, _, _) in progs {
            app.push_str(&format!("    \"{name}\": \"bin/{name}\",\n"));
        }
        app.push_str("}\n");
        w(out, "app.py", &app);
        w(out, "requirements.txt", PY_REQUIREMENTS);
    } else if s.backend == "go" {
        let names: Vec<&str> = progs.iter().map(|(name, _, _)| name.as_str()).collect();
        write_go_entry(out, &names);
    } else {
        let mut lib = String::from(include_str!("templates/legacy_lib.rs"));
        lib.push_str("pub const PROGRAMS: &[(&str, fn() -> (String, i32))] = &[\n");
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

/// Go の入口: 標準ライブラリだけの net/http。Connect 形式 POST /cobol_to.Program/Run、登録表の実行ファイル(bin/名前)を呼ぶ。
fn write_go_entry(out: &Path, names: &[&str]) {
    let mut m = String::from(include_str!("templates/go_main.go"));
    m.push_str("var programs = map[string]string{\n");
    // gofmt と同じく、値の列をそろえる
    let width = names
        .iter()
        .map(|name| name.chars().count())
        .max()
        .unwrap_or(0);
    for name in names {
        let pad = " ".repeat(width - name.chars().count());
        m.push_str(&format!("\t\"{name}\": {pad}\"bin/{name}\",\n"));
    }
    m.push_str("}\n");
    w(out, "main.go", &m);
    w(out, "go.mod", "module legacyweb\n\ngo 1.21\n");
}

/// COBOL_to の登録表(`    ("hello", programs::hello::run),`)からプログラム名を読む。
fn registered_programs(lib_rs: &str) -> Vec<String> {
    lib_rs
        .lines()
        .filter_map(|l| l.trim().strip_prefix("(\"")?.split_once("\", programs::"))
        .map(|(name, _)| name.to_string())
        .filter(|name| {
            name.chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        })
        .collect()
}

/// EXEC SQL を使う変換済みプログラム名。生成コードは DB ドライバーを持たないので知らせるために使う。
pub fn sql_programs(out: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(out.join("src/programs")) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| std::fs::read_to_string(p).is_ok_and(|s| s.contains("pub fn set_sql_handler")))
        .filter_map(|p| p.file_stem().map(|n| n.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

/// COBOL × go: 変換後の Rust を小さな実行ファイルにし、Go の入口から呼ぶ。
pub fn scaffold_cobol_go(out: &Path, s: &Stack) -> usize {
    let lib = std::fs::read_to_string(out.join("src/lib.rs")).unwrap_or_default();
    let names = registered_programs(&lib);
    w(
        out,
        "src/bin/runner.rs",
        include_str!("templates/cobol_runner.rs"),
    );
    let cargo = std::fs::read_to_string(out.join("Cargo.toml")).unwrap_or_default();
    // 親フォルダーの workspace に巻き込まれないようにする
    w(
        out,
        "Cargo.toml",
        &format!(
            "{}\n\n[lib]\nname = \"cobol_to_out\"\n\n[workspace]\n",
            cargo.trim_end()
        ),
    );
    let mut build = String::from("#!/bin/sh\n# 変換した COBOL(Rust)をビルドする(cargo が必要)\nset -e\ncd \"$(dirname \"$0\")\"\ncargo build --release --bin runner --target-dir target\nmkdir -p bin\n");
    for name in &names {
        build.push_str(&format!("printf '#!/bin/sh\\nexec \"$(dirname \"$0\")/../target/release/runner\" {name}\\n' > bin/{name}\nchmod +x bin/{name}\n"));
    }
    w(out, "build.sh", &build);
    write_go_entry(out, &names.iter().map(String::as_str).collect::<Vec<_>>());
    // 画面と DB の雛形だけを足す(Rust の入口は作らない)
    let web = Stack {
        backend: "rust-axum".into(),
        frontend: s.frontend.clone(),
        db: s.db.clone(),
    };
    let converted = std::fs::read_to_string(out.join("Cargo.toml")).unwrap_or_default();
    let n = scaffold(out, &web);
    let _ = std::fs::remove_file(out.join("src/main.rs"));
    // 上の雛形が src/lib.rs を SQLite へつないだ場合は、変換結果の Cargo.toml にも依存を足す
    let converted = if out.join("src/sqldb.rs").is_file() {
        converted.replacen(
            "[dependencies]\n",
            &format!("[dependencies]\n{}", s.sql_driver().map_or("", |d| d.1)),
            1,
        )
    } else {
        converted
    };
    w(out, "Cargo.toml", &converted);
    n + 4
}

/// Go の backend は main.go を自分で書くので、画面(web/)と DB の雛形だけを足す。
fn scaffold_web_only(out: &Path, s: &Stack) -> usize {
    let tmp = Stack {
        backend: "rust-axum".into(),
        frontend: s.frontend.clone(),
        db: s.db.clone(),
    };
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
    fn sqlite_wiring_wraps_only_sql_programs() {
        let lib = "pub const PROGRAMS: &[(&str, fn() -> String)] = &[\n    (\"a\", programs::a::run),\n    (\"ab\", programs::ab::run),\n];\n";
        let out = wire_sqlite(lib, &["a".to_string()]);
        assert!(out
            .contains("(\"a\", || sqldb::unit(programs::a::set_sql_handler, programs::a::run)),"));
        assert!(out.contains("(\"ab\", programs::ab::run),") && out.contains("pub mod sqldb;"));
        let dep = |backend: &str, db: &str| {
            Stack::new(backend, None, Some(db))
                .unwrap()
                .sql_driver()
                .map(|d| d.1.split(' ').next().unwrap_or(""))
        };
        assert_eq!(
            (
                dep("rust-axum", "sqlite"),
                dep("go", "tidb"),
                dep("rpoem", "mariadb")
            ),
            (Some("rusqlite"), Some("mysql"), Some("mysql"))
        );
        assert_eq!(dep("rpoem", "aruaru-db"), Some("postgres"));
        assert_eq!(
            rust_url(crate::db::get("aruaru-db").unwrap()),
            "postgres://user:password@127.0.0.1:5433/app"
        );
        assert_eq!(dep("rust-poem", "cockroachdb"), Some("postgres"));
        assert!(dep("rust-axum", "oracle").is_none() && dep("fastapi", "mysql").is_none());
    }

    #[test]
    fn react_pages_for_rust_and_python() {
        for backend in ["rust-axum", "rust-poem", "fastapi", "rfastapi"] {
            let d =
                std::env::temp_dir().join(format!("pl2pl-react-{backend}-{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            scaffold(&d, &Stack::new(backend, Some("react-ts"), None).unwrap());
            assert!(
                d.join("frontend/src/App.tsx").is_file() && d.join("web/index.html").is_file(),
                "{backend}"
            );
            std::fs::remove_dir_all(&d).ok();
        }
        assert!(
            Stack::new("rpoem", Some("react-ts"), None).is_err()
                && Stack::new("rust-axum", Some("jsp"), None).is_err()
        );
    }

    #[test]
    fn ruby_and_perl_scripts_are_bridged() {
        let d = std::env::temp_dir().join(format!("pl2pl-rbpl-{}", std::process::id()));
        let (src, out) = (d.join("in"), d.join("out"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.rb"), "require_relative 'util'\nputs hi\n").unwrap();
        std::fs::write(src.join("util.rb"), "def hi\n  'hi'\nend\n").unwrap();
        std::fs::write(
            src.join("b.pl"),
            "use strict;\nuse Greet;\nprint Greet::hi();\n",
        )
        .unwrap();
        std::fs::write(src.join("Greet.pm"), "package Greet; sub hi { 'hi' } 1;\n").unwrap();
        std::fs::write(src.join("web.rb"), "require 'sinatra'\nputs 'x'\n").unwrap();
        std::fs::write(src.join("web.pl"), "use Mojolicious::Lite;\nprint 'x';\n").unwrap();
        std::fs::write(src.join("facts.pl"), "parent(tom, bob).\n").unwrap();
        let progs = legacy_programs(&src);
        let names: Vec<&str> = progs.iter().map(|p| p.0.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
        scaffold_legacy(
            &out,
            &src,
            &progs,
            &Stack::new("rust-axum", None, None).unwrap(),
        );
        let build = std::fs::read_to_string(out.join("build.sh")).unwrap();
        assert!(
            build.contains("ruby ") && build.contains("perl -I. "),
            "{build}"
        );
        assert!(out.join("legacy/util.rb").is_file() && out.join("legacy/Greet.pm").is_file());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn modules_used_by_scripts_are_copied() {
        let d = std::env::temp_dir().join(format!("pl2pl-mods-{}", std::process::id()));
        let (src, out) = (d.join("in"), d.join("out"));
        std::fs::create_dir_all(src.join("pkg")).unwrap();
        std::fs::write(
            src.join("app.py"),
            "from pkg import greet\nprint(greet.hi())\n",
        )
        .unwrap();
        std::fs::write(src.join("pkg/greet.py"), "def hi():\n    return 'hi'\n").unwrap();
        let progs = legacy_programs(&src);
        scaffold_legacy(
            &out,
            &src,
            &progs,
            &Stack::new("rust-axum", None, None).unwrap(),
        );
        assert!(out.join("legacy/pkg/greet.py").is_file());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn split_fortran_and_go_sources_are_built_together() {
        let d = std::env::temp_dir().join(format!("pl2pl-split-{}", std::process::id()));
        let (src, out) = (d.join("in"), d.join("out"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("app.f90"),
            "program app\n  use m\nend program app\n",
        )
        .unwrap();
        std::fs::write(src.join("m.f90"), "module m\nend module\n").unwrap();
        std::fs::write(src.join("main.go"), "package main\n\nfunc main() { f() }\n").unwrap();
        std::fs::write(src.join("f.go"), "package main\n\nfunc f() {}\n").unwrap();
        std::fs::write(src.join("f_test.go"), "package main\n").unwrap();
        let progs = legacy_programs(&src);
        scaffold_legacy(
            &out,
            &src,
            &progs,
            &Stack::new("rust-axum", None, None).unwrap(),
        );
        let build = std::fs::read_to_string(out.join("build.sh")).unwrap();
        assert!(
            build.contains("-c 'legacy/m.f90'") && build.contains("obj/f0_*.o"),
            "{build}"
        );
        assert!(
            build.contains("'legacy/main.go' 'legacy/f.go'\n") && !build.contains("f_test.go"),
            "{build}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn c_sources_without_main_are_linked_into_the_program() {
        let d = std::env::temp_dir().join(format!("pl2pl-multi-{}", std::process::id()));
        let (src, out) = (d.join("in"), d.join("out"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("app.c"),
            "#include \"add.h\"\nint main(void) { return add(1, 2) - 3; }\n",
        )
        .unwrap();
        std::fs::write(
            src.join("add.c"),
            "int add(int a, int b) { return a + b; }\n",
        )
        .unwrap();
        std::fs::write(src.join("add.h"), "int add(int a, int b);\n").unwrap();
        let progs = legacy_programs(&src);
        scaffold_legacy(
            &out,
            &src,
            &progs,
            &Stack::new("rust-axum", None, None).unwrap(),
        );
        let build = std::fs::read_to_string(out.join("build.sh")).unwrap();
        assert!(
            build.contains("-c 'legacy/add.c'") && build.contains("obj/0_*.o"),
            "{build}"
        );
        assert!(out.join("legacy/add.h").is_file(), "{build}");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn skipped_sources_are_reported() {
        let d = std::env::temp_dir().join(format!("pl2pl-skip-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.c"), "int main(void) { return 0; }\n").unwrap();
        std::fs::write(d.join("lib.c"), "int add(int a) { return a; }\n").unwrap();
        std::fs::write(d.join("quiet.py"), "x = 1\n").unwrap();
        let mut names: Vec<String> = skipped_programs(&d).into_iter().map(|(p, _)| p).collect();
        names.sort();
        assert_eq!(names, vec!["lib.c", "quiet.py"]);
        assert_eq!(legacy_programs(&d).len(), 1);
        std::fs::remove_dir_all(&d).ok();
    }
    #[test]
    fn finds_sql_programs() {
        let d = std::env::temp_dir().join(format!("pl2pl_sql_{}", std::process::id()));
        std::fs::create_dir_all(d.join("src/programs")).unwrap();
        std::fs::write(
            d.join("src/programs/a.rs"),
            "pub fn set_sql_handler(f: SqlFn) {}",
        )
        .unwrap();
        std::fs::write(d.join("src/programs/b.rs"), "pub fn run() {}").unwrap();
        assert_eq!(sql_programs(&d), vec!["a"]);
        std::fs::remove_dir_all(&d).ok();
    }
    #[test]
    fn combos() {
        assert!(Stack::new("rust-axum", None, Some("mariadb")).is_ok());
        assert!(Stack::new("fastapi", Some("bootstrap-ts"), Some("mysql")).is_ok());
        assert!(Stack::new("rpoem", Some("bootstrap-ts"), None).is_err());
        assert!(Stack::new("fastapi", Some("rust-wasm"), None).is_err());
        assert!(Stack::new("cobol", None, None).is_err());
        assert_eq!(
            Stack::new("rporea", None, None).unwrap().frontend,
            "rust-wasm"
        );
        assert_eq!(
            Stack::new("rust-axum", None, None)
                .unwrap()
                .converter_target(),
            "rust-poem"
        );
    }
    #[test]
    fn legacy_detect() {
        let d = std::env::temp_dir().join("pl2pl_legacy_t");
        let _ = std::fs::create_dir_all(&d);
        std::fs::write(d.join("a.c"), "int main(void){return 0;}").unwrap();
        std::fs::write(d.join("lib.c"), "int f(void){return 1;}").unwrap();
        std::fs::write(
            d.join("h.f90"),
            "program h
print *, 1
end program h
",
        )
        .unwrap();
        let v = legacy_programs(&d);
        assert_eq!(v.len(), 2);
        std::fs::write(d.join("a.py"), "print('x')\n").unwrap();
        std::fs::write(d.join("util.py"), "def f():\n    print(1)\n").unwrap();
        std::fs::write(d.join("w x.php"), "<?php\necho 'x';\n").unwrap();
        std::fs::write(d.join("g.go"), "package main\nfunc main() {}\n").unwrap();
        let names: Vec<String> = legacy_programs(&d).into_iter().map(|p| p.0).collect();
        assert_eq!(names.len(), 5, "{names:?}");
        assert!(names.contains(&"a_python".to_string()) && names.contains(&"w_x".to_string()));
        assert_eq!(sh_quote("a'b"), r"'a'\''b'");
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn registry_names() {
        let lib = "pub const PROGRAMS: &[(&str, fn() -> String)] = &[\n    (\"hello\", programs::hello::run),\n    (\"a;b\", programs::a::run),\n];\n";
        assert_eq!(registered_programs(lib), ["hello"]);
    }
    #[test]
    fn python_requirements_keep_fastapi() {
        let r = python_requirements("rfastapi\nuvicorn\njinja2\n", "");
        assert!(r.starts_with("fastapi>=") && r.contains("jinja2") && !r.contains("rfastapi"));
        assert_eq!(r.matches("uvicorn").count(), 1);
    }

    #[test]
    fn cargo_deps_gathered() {
        let c = cargo_with(
            "[package]\nname = \"x\"\n\n[dependencies]\n# c\n",
            "axum = \"*\"\n",
        );
        assert!(c.contains("[lib]") && c.trim_end().ends_with("axum = \"*\""));
        assert_eq!(c.matches("[dependencies]").count(), 1);
        let c = cargo_with("[package]\nname = \"x\"\n\n[lib]\npath = \"a\"\n\n[[bin]]\npath = \"b\"\n\n[dependencies]\ntokio = \"1\"\nkeep = \"1\"\n", "tokio = \"1\"\n");
        assert_eq!(
            (
                c.matches("[lib]").count(),
                c.matches("[[bin]]").count(),
                c.matches("tokio =").count()
            ),
            (1, 1, 1)
        );
        assert!(c.contains("keep ="));
    }
}

#[cfg(test)]
mod rporea_tests {
    use super::*;

    #[test]
    fn rporea_uses_its_own_entry_and_none_drops_web() {
        assert!(RPOREA_MAIN.contains("rporea::serve"));
        for main in [RPOREA_MAIN, RPOEM_MAIN] {
            assert!(main.contains("include_"));
            assert!(!without_web(main).contains("include_"));
        }
        assert!(rporea_deps().contains("rporea = { path = "));
    }
}
