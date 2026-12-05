mod convert;
mod detect;

use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Target {
    FastApi,
    MFastApi,
    RustPoem,
    RPoem,
    Java,
    Php,
    Laravel,
}
impl Target {
    const ALL: [Target; 7] = [Target::FastApi, Target::MFastApi, Target::RustPoem, Target::RPoem, Target::Java, Target::Php, Target::Laravel];
    fn label(self) -> &'static str {
        match self {
            Target::FastApi => "最新Python + 最新FastAPI + HTML5/CSS3(Bootstrap・TypeScript・Node.js は任意で、推薦はしません)",
            Target::MFastApi => "最新Python + 最新RFastAPI + HTML5/CSS3(Bootstrap・TypeScript・Node.js は任意で、推薦はしません)",
            Target::RustPoem => "最新Rust + 最新Poem",
            Target::RPoem => "最新Rust + 最新RPoem (Rust→WASM。Bootstrap・TypeScript・Node.js は使わない設計。詳しくは pl2pl info nojs)",
            Target::Php => "PHP 8.2 以上(標準の機能のみ。EXEC SQL の既定の実行先は PDO の SQLite)",
            Target::Laravel => "PHP 8.3 以上 + Laravel 13(composer で取得。EXEC SQL は Laravel の DB 接続)",
            Target::Java => "Java 17 以上(JDK 標準のみ。EXEC SQL はハンドラ登録が必要、CALL の呼び先も登録が必要)",
        }
    }
    fn slug(self) -> &'static str {
        match self {
            Target::FastApi => "fastapi",
            Target::MFastApi => "rfastapi",
            Target::RustPoem => "rust-poem",
            Target::RPoem => "rpoem",
            Target::Java => "java",
            Target::Php => "php",
            Target::Laravel => "laravel",
        }
    }
    fn is_python(self) -> bool {
        matches!(self, Target::FastApi | Target::MFastApi)
    }
}

fn ask(q: &str) -> String {
    print!("{q}");
    let _ = io::stdout().flush();
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
    s.trim().to_string()
}

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned())
}

fn is_cobol(p: &Path) -> bool {
    matches!(
        p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref(),
        Some("cbl" | "cob" | "cobol" | "pco" | "cob85" | "cbx")
    )
}

fn read_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    // EBCDICらしい(メインフレームの転送ファイル)ものは明示的に拒否して報告する
    if b.iter().filter(|c| **c == 0x40).count() > b.len() / 4 {
        return None;
    }
    Some(String::from_utf8_lossy(&b).into_owned())
}

fn write(p: &Path, s: &str) {
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    std::fs::write(p, s).unwrap_or_else(|e| eprintln!("書き込み失敗 {}: {e}", p.display()));
}

/// RPoem 向けの起動用サーバー(Connect 単純呼び出し、REST なし)。
const SERVER_RS: &str = r#"//! COBOL_to が生成した RPoem サーバー。POST /cobol_to.Program/Run {"program":"名前"}
use open_runo_poem_compat::{post, Json, Params, Request, Response, Route, Server, StatusCode, TcpListener};

#[open_runo_poem_compat_macro::handler]
async fn run(req: Request, _params: Params) -> Response {
    let mut res = answer(req).await;
    res.headers_mut().insert("x-content-type-options", "nosniff".parse().expect("header"));
    res
}

fn fail(code: &str, status: StatusCode) -> Response {
    Json(serde_json::json!({"code": code})).into_response(status)
}

async fn answer(req: Request) -> Response {
    let body = match open_runo_poem_compat::body_limit::read_body_limited(req, 64 * 1024).await {
        Ok(b) => b,
        Err(r) => return r,
    };
    let v: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return fail("invalid_argument", StatusCode::BAD_REQUEST),
    };
    let name = v.get("program").and_then(|x| x.as_str()).unwrap_or("");
    let Some(&(_, program)) = cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) else {
        return fail("not_found", StatusCode::NOT_FOUND);
    };
    // 変換したプログラムは同期処理なので別の場所で動かす。例外は500、30秒超は504(処理は残る)。
    match tokio::time::timeout(std::time::Duration::from_secs(30), tokio::task::spawn_blocking(program)).await {
        Ok(Ok(output)) => Json(serde_json::json!({"output": output})).into_response(StatusCode::OK),
        Ok(Err(_)) => fail("internal", StatusCode::INTERNAL_SERVER_ERROR),
        Err(_) => fail("deadline_exceeded", StatusCode::GATEWAY_TIMEOUT),
    }
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(3001);
    let app = Route::new().at("/cobol_to.Program/Run", post(run()));
    let (addr, handle) = Server::new(TcpListener::bind(([127, 0, 0, 1], port))).run(app).await.expect("bind");
    println!("listening on {addr}");
    handle.await.ok();
}
"#;

/// 出力名 → Java のクラス名(英数字のみ、各語の先頭を大文字、先頭に P)
fn java_class(n: &str) -> String {
    let mut s = String::from("P");
    let mut up = true;
    for c in n.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(if up { c.to_ascii_uppercase() } else { c });
            up = false;
        } else {
            up = true;
        }
    }
    s
}

/// Java 向けの起動用サーバー(JDK 標準 com.sun.net.httpserver、Connect 単純呼び出し、REST なし)
const SERVER_JAVA: &str = include_str!("server_java.txt");

fn scaffold(t: Target, out: &Path, mods: &[String]) {
    if t == Target::Php {
        let requires: String = mods.iter().map(|m| format!("require_once __DIR__ . '/{}.php';\n", java_class(m))).collect();
        let entries: String = mods.iter().map(|m| format!("    '{m}' => {}::class,\n", java_class(m))).collect();
        write(&out.join("src/cobolto/programs.php"), &format!("<?php\ndeclare(strict_types=1);\n\nnamespace Cobolto;\n\n{requires}\nconst PROGRAMS = [\n{entries}];\n"));
        write(&out.join("src/cobolto/runtime.php"), include_str!("runtime_php.txt"));
        write(&out.join("server.php"), include_str!("server_php.txt"));
        write(&out.join("README.md"), &format!("# COBOL_to 変換結果 (php)\n\n{}\n\n```\nphp -S 127.0.0.1:8080 server.php\n```\n\nPOST /cobol_to.Program/Run {{\"program\":\"名前\"}}(Connect 単純呼び出し、REST なし)。各クラスは `php src/cobolto/<クラス名>.php` でも動く。\n", t.label()));
        return;
    }
    if t == Target::Laravel {
        let requires: String = mods.iter().map(|m| format!("require_once __DIR__ . '/{}.php';\n", java_class(m))).collect();
        let entries: String = mods.iter().map(|m| format!("    '{m}' => {}::class,\n", java_class(m))).collect();
        write(&out.join("app/Cobol/programs.php"), &format!("<?php\ndeclare(strict_types=1);\n\nnamespace Cobolto;\n\n{requires}\nconst PROGRAMS = [\n{entries}];\n"));
        write(&out.join("app/Cobol/runtime.php"), include_str!("runtime_php.txt"));
        for (path, text) in [
            ("composer.json", include_str!("laravel/composer.json")),
            ("artisan", include_str!("laravel/artisan")),
            ("public/index.php", include_str!("laravel/index.php")),
            ("bootstrap/app.php", include_str!("laravel/app.php")),
            ("bootstrap/providers.php", include_str!("laravel/providers.php")),
            ("routes/connect.php", include_str!("laravel/connect.php")),
            ("app/Http/Controllers/RunController.php", include_str!("laravel/RunController.php")),
            ("app/Providers/AppServiceProvider.php", include_str!("laravel/AppServiceProvider.php")),
        ] {
            write(&out.join(path), text);
        }
        for dir in ["bootstrap/cache", "storage/logs", "storage/framework/cache/data", "storage/framework/sessions", "storage/framework/views"] {
            write(&out.join(dir).join(".gitignore"), "*\n!.gitignore\n");
        }
        write(&out.join(".gitignore"), "/vendor\n.env\n");
        write(&out.join("README.md"), &format!("# COBOL_to 変換結果 (laravel)\n\n{}\n\n```\ncomposer install\nphp -S 127.0.0.1:8080 -t public public/index.php\n```\n\nPOST /cobol_to.Program/Run {{\"program\":\"名前\"}}(Connect 単純呼び出し、REST なし)。DB は `.env`(DB_CONNECTION など)で指定する。\n", t.label()));
        return;
    }
    if t == Target::Java {
        let entries: String = mods.iter().map(|m| format!("        Map.entry({m:?}, {}::run)", java_class(m))).collect::<Vec<_>>().join(",\n");
        write(&out.join("src/cobolto/Server.java"), &SERVER_JAVA.replace("__ENTRIES__", &entries));
        write(&out.join("README.md"), &format!("# COBOL_to 変換結果 (java)\n\n{}\n\n```\njavac -d build src/cobolto/*.java\njava -cp build cobolto.Server\n```\n\nPOST /cobol_to.Program/Run {{\"program\":\"名前\"}}(Connect 単純呼び出し、REST なし)。各クラスは単独でも `java -cp build cobolto.<クラス名>` で動く。\n", t.label()));
        return;
    }
    let calls: String = mods.iter().map(|m| format!("    (\"{m}\", programs::{m}::run),\n")).collect();
    if t.is_python() {
        let fw = if t == Target::FastApi { "fastapi" } else { "rfastapi" };
        write(&out.join("programs/__init__.py"), "");
        let reg: String = mods.iter().map(|m| format!("from programs import {m}\n")).collect();
        let tbl: String = mods.iter().map(|m| format!("    \"{m}\": {m}.run,\n")).collect();
        write(&out.join("app.py"), &format!(
            "{reg}\nPROGRAMS = {{\n{tbl}}}\n\n# Connect形式: POST /cobol_to.Program/Run  {{\"program\": \"名前\"}}\n# {fw} のアプリへ登録すること(下の run_program を呼ぶ)\ndef run_program(body: dict) -> dict:\n    f = PROGRAMS.get(body.get(\"program\"))\n    if f is None:\n        return {{\"code\": \"not_found\"}}\n    return {{\"output\": f()}}\n"));
        write(&out.join("requirements.txt"), &format!("{fw}\nuvicorn\nopentelemetry-api!=1.46.0\n"));
        write(&out.join("frontend/README.md"), "画面は HTML5/CSS3 で十分です(静的ファイルを FastAPI が配信)。Bootstrap・TypeScript・Node.js を使うかは自由ですが、推薦はしません。Connect(POST /cobol_to.Program/Run)を fetch で呼びます。\n");
    } else {
        if t == Target::RPoem {
            // 起動できるサーバー: POST /cobol_to.Program/Run {"program":"名前"} -> {"output":..}
            let rp = std::env::var("RPOEM_DIR").unwrap_or_else(|_| "../RPoem".into()).replace('\\', "/");
            write(&out.join("Cargo.toml"), &format!("[package]\nname = \"cobol_to-out\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\nname = \"cobol_to_out\"\npath = \"src/lib.rs\"\n\n[[bin]]\nname = \"cobol_to-server\"\npath = \"src/main.rs\"\n\n[dependencies]\nopen-runo-poem-compat = {{ path = \"{rp}/crates/open-runo-poem-compat\" }}\nopen-runo-poem-compat-macro = {{ path = \"{rp}/crates/open-runo-poem-compat-macro\" }}\nserde_json = \"1\"\ntokio = {{ version = \"1\", features = [\"rt-multi-thread\", \"macros\", \"net\", \"time\"] }}\n"));
            write(&out.join("src/main.rs"), SERVER_RS);
        } else {
            write(&out.join("Cargo.toml"), "[package]\nname = \"cobol_to-out\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n# 依存は使う側が追加する: cargo add tokio ; cargo add poem または axum\n");
        }
        write(&out.join("src/programs/mod.rs"), &mods.iter().map(|m| format!("pub mod {m};\n")).collect::<String>());
        write(&out.join("src/lib.rs"), &format!(
            "pub mod programs;\n\n/// Connect形式 POST /cobol_to.Program/Run から呼ぶ登録表\npub const PROGRAMS: &[(&str, fn() -> String)] = &[\n{calls}];\n"));
    }
    let note = if t == Target::RPoem { "RPoemのAdmin系Connectハンドラへ PROGRAMS を接続する。画面は Rust→WASM(Bootstrap等は使わない)。" } else { "" };
    write(&out.join("README.md"), &format!("# COBOL_to 変換結果 ({})\n\n{}\n\n依存は固定していません。最新版は version-control の通知に従って更新します。{note}\n", t.slug(), t.label()));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("COBOL_to - COBOL 方言自動判定・変換");
    let src: PathBuf = match arg(&args, "--src") {
        Some(s) => s.into(),
        None => match rfd::FileDialog::new().set_title("COBOLのプログラム/プロジェクトの上位フォルダを選択").pick_folder() {
            Some(p) => p,
            None => PathBuf::from(ask("フォルダ選択が使えません。パスを入力: ")),
        },
    };
    let target = match arg(&args, "--target") {
        Some(s) => Target::ALL.iter().copied().find(|t| t.slug() == s).unwrap_or_else(|| { eprintln!("不明なtarget: {s}"); std::process::exit(2) }),
        None => {
            for (i, t) in Target::ALL.iter().enumerate() {
                println!("  {}) {}", i + 1, t.label());
            }
            let n: usize = ask("変換先の番号: ").parse().unwrap_or(0);
            *Target::ALL.get(n.wrapping_sub(1)).unwrap_or_else(|| { eprintln!("番号が不正です"); std::process::exit(2) })
        }
    };
    let out: PathBuf = match arg(&args, "--out") {
        Some(s) => s.into(),
        None => {
            let parent = rfd::FileDialog::new().set_title("変換後の出力先の親フォルダを選択(新規作成は名前入力)").set_directory(src.parent().unwrap_or(&src)).pick_folder().unwrap_or_else(|| src.parent().unwrap_or(&src).to_path_buf());
            let def = format!("{}-converted", src.file_name().and_then(|n| n.to_str()).unwrap_or("cobol"));
            let n = ask(&format!("出力フォルダ名(空=既定 {def}): "));
            parent.join(if n.is_empty() { def } else { n })
        }
    };

    let mut mods = vec![];
    let mut report = String::from("# 判定レポート\n\n| ファイル | 方言 | 規格 | 書式 | 根拠 |\n|---|---|---|---|---|\n");
    for e in walkdir::WalkDir::new(&src).into_iter().filter_map(Result::ok).filter(|e| e.file_type().is_file() && is_cobol(e.path())) {
        let rel = e.path().strip_prefix(&src).unwrap_or(e.path());
        let Some(text) = read_text(e.path()) else {
            report += &format!("| {} | (EBCDICらしく未変換。UTF-8/ASCIIへ変換して再実行) | | | |\n", rel.display());
            continue;
        };
        let d = detect::detect(&text);
        report += &format!("| {} | {} | {} | {} | {} |\n", rel.display(), d.dialect, d.standard, if d.free_format { "自由" } else { "固定" }, d.evidence.join("; "));
        let mut dirs: Vec<PathBuf> = vec![];
        if let Some(par) = e.path().parent() {
            for sub in ["", "copy", "copybook", "COPY", "COPYBOOK", "cpy"] {
                dirs.push(par.join(sub));
            }
        }
        dirs.push(src.clone());
        let text = convert::expand_copy(&text, d.free_format, &dirs);
        let prog = convert::parse(&text, d.free_format);
        let name: String = rel.with_extension("").to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
        let (code, ext, dir) = if target.is_python() {
            (convert::to_python(&prog), "py", "programs")
        } else if target == Target::Laravel {
            (convert::to_php(&prog, &java_class(&name)), "php", "app/Cobol")
        } else if target == Target::Php {
            (convert::to_php(&prog, &java_class(&name)), "php", "src/cobolto")
        } else if target == Target::Java {
            (format!("package cobolto;\n\n{}", convert::to_java(&prog, &java_class(&name))), "java", "src/cobolto")
        } else {
            (convert::to_rust(&prog), "rs", "src/programs")
        };
        let file = if matches!(target, Target::Java | Target::Php | Target::Laravel) { java_class(&name) } else { name.clone() };
        write(&out.join(dir).join(format!("{file}.{ext}")), &code);
        mods.push(name);
    }
    if mods.is_empty() {
        eprintln!("COBOLファイル(.cbl/.cob/.cobol/.pco)が見つかりません: {}", src.display());
        std::process::exit(1);
    }
    scaffold(target, &out, &mods);
    write(&out.join("COBOL_to-REPORT.md"), &report);
    println!("{} 本を変換 -> {} ({})", mods.len(), out.display(), target.slug());
}
