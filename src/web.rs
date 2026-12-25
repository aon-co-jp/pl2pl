//! `pl2pl web`: ディレクトリを調べ、既存の変換器(java_to / cobol_to / 2fastapi / 2poem)へ振り分けて実行する薄い入口。
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, PartialEq)]
pub struct Job {
    pub label: String,
    pub program: String,
    pub args: Vec<String>,
    pub note: String,
}

/// 検出結果: (Java 件数, COBOL 件数, Python のフレームワーク, PHP フレームワーク(Laravel/Symfony)の件数)
/// Ruby / Perl のファイルが Web フレームワークを使っているか(使うものは橋渡しの対象外)。
pub fn uses_script_framework(ext: &str, text: &str) -> bool {
    let marks: &[&str] = if ext == "rb" {
        &[
            "require 'sinatra",
            "require \"sinatra",
            "Sinatra::",
            "Rails.",
            "ActionController",
            "Rack::",
        ]
    } else {
        &[
            "use Mojolicious",
            "use Mojo::Base",
            "use Dancer",
            "use Catalyst",
            "use Plack",
            "use CGI",
        ]
    };
    text.lines()
        .map(str::trim_start)
        .filter(|l| !l.starts_with('#'))
        .any(|l| marks.iter().any(|m| l.contains(m)))
}

pub fn detect(dir: &Path) -> (usize, usize, Vec<&'static str>, usize) {
    let (mut j, mut c, mut ph) = (0, 0, 0);
    let mut py: Vec<&'static str> = vec![];
    for (p, _) in crate::util::files(dir, &["java", "cbl", "cob", "cobol", "py", "php"]) {
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "java" => j += 1,
            "cbl" | "cob" | "cobol" => c += 1,
            "php" => {
                let t = crate::util::read(&p);
                if t.contains("Illuminate\\")
                    || t.contains("Route::")
                    || t.contains("Symfony\\")
                    || t.contains("#[Route")
                {
                    ph += 1;
                }
            }
            _ => {
                let t = crate::util::read(&p);
                for (key, name) in [
                    ("flask", "flask"),
                    ("django", "django"),
                    ("fastapi", "fastapi"),
                ] {
                    let hit = t.lines().any(|l| {
                        let l = l.trim_start();
                        (l.starts_with("import ") || l.starts_with("from "))
                            && l.to_lowercase().contains(key)
                    });
                    if hit && !py.contains(&name) {
                        py.push(name);
                    }
                }
            }
        }
    }
    (j, c, py, ph)
}

pub fn plan(dir: &Path, out: &Path, target: &str) -> Vec<Job> {
    let (j, c, py, ph) = detect(dir);
    let d = dir.to_string_lossy().to_string();
    let o = |sub: &str| out.join(sub).to_string_lossy().to_string();
    let mut v = vec![];
    if j > 0 {
        v.push(Job {
            label: format!("Java {j} ファイル"),
            program: "java_to".into(),
            args: vec![
                "convert".into(),
                d.clone(),
                "--target".into(),
                target.into(),
                "--out".into(),
                o("java"),
            ],
            note: "https://github.com/aon-co-jp/Java_to".into(),
        });
    }
    if c > 0 {
        v.push(Job {
            label: format!("COBOL {c} ファイル"),
            program: "cobol_to".into(),
            args: vec![
                "--src".into(),
                d.clone(),
                "--target".into(),
                target.into(),
                "--out".into(),
                o("cobol"),
            ],
            note: "https://github.com/aon-co-jp/COBOL_to".into(),
        });
    }
    if ph > 0 && target == "fastapi" {
        // PHP は pl2pl 自身の `php` 変換を使う(program "pl2pl" は実行中の自分自身)
        v.push(Job {
            label: format!("PHP(Laravel/Symfony) {ph} ファイル"),
            program: "pl2pl".into(),
            args: vec!["php".into(), d.clone(), "--out".into(), o("php")],
            note: "pl2pl 自身".into(),
        });
    } else if ph > 0 {
        eprintln!("pl2pl web: PHP は現在 --target fastapi のみ対応です(スキップ)");
    }
    let poem = target == "rust-poem" || target == "rpoem";
    for fw in py {
        if poem {
            v.push(Job {
                label: format!("Python/{fw}"),
                program: "2poem".into(),
                args: vec![
                    "convert".into(),
                    d.clone(),
                    "-o".into(),
                    o("python"),
                    "--target".into(),
                    if target == "rpoem" {
                        "rpoem".into()
                    } else {
                        "poem".into()
                    },
                ],
                note: "https://github.com/aon-co-jp/2Poem".into(),
            });
            break; // 2poem はフレームワークを自動判定するので1回でよい
        }
        if fw == "fastapi" {
            continue; // すでに FastAPI
        }
        v.push(Job {
            label: format!("Python/{fw}"),
            program: "2fastapi".into(),
            args: vec![
                "convert".into(),
                "--kind".into(),
                fw.into(),
                "--path".into(),
                d.clone(),
                "-o".into(),
                o(&format!("python-{fw}")),
                "--target".into(),
                target.into(),
            ],
            note: "https://github.com/aon-co-jp/2FastAPI".into(),
        });
    }
    v.extend(net_jobs(dir, out));
    if target == "rpoem" {
        add_rpoem_path(&mut v, std::env::var("RPOEM_DIR").ok());
    }
    v
}

/// C#(`.cs`)・F#(`.fs`)・VC++(`stdafx.h`/`_tmain` を含む `.cpp`)を見つけたら、
/// pl2pl 自身の Rust 変換と、元を `dotnet` / g++ で動かす `net-run` を組む。
pub fn net_jobs(dir: &Path, out: &Path) -> Vec<Job> {
    let mut v = vec![];
    let d = dir.to_string_lossy().to_string();
    let files = crate::util::files(dir, &["cs", "fs", "cpp"]);
    for (ext, sub, label, conv) in [
        ("cs", "csharp", "C#(.NET)", "cs2rust"),
        ("fs", "fsharp", "F#(.NET)", "fs2rust"),
        ("cpp", "vcpp", "VC++", "vcpp2rust"),
    ] {
        let hits: Vec<&PathBuf> = files
            .iter()
            .map(|(p, _)| p)
            .filter(|p| {
                p.extension()
                    .map(|x| x.to_string_lossy().to_lowercase() == ext)
                    .unwrap_or(false)
            })
            .filter(|p| {
                ext != "cpp" || {
                    let t = crate::util::read(p);
                    t.contains("stdafx.h")
                        || t.contains("_tmain")
                        || t.contains("pch.h")
                        || t.contains("printf_s")
                }
            })
            .collect();
        if hits.is_empty() {
            continue;
        }
        let o = out.join(sub).to_string_lossy().to_string();
        v.push(Job {
            label: format!("{label} {} ファイル → Rust", hits.len()),
            program: "pl2pl".into(),
            args: vec![conv.into(), d.clone(), "--out".into(), o.clone()],
            note: "pl2pl 自身".into(),
        });
        for (i, p) in hits.iter().enumerate() {
            let tool = if ext == "cpp" { "g++" } else { "dotnet" };
            v.push(Job {
                label: format!("{label} 元を {tool} で実行"),
                program: "pl2pl".into(),
                args: vec![
                    "net-run".into(),
                    p.to_string_lossy().to_string(),
                    "--work".into(),
                    out.join(format!("{sub}-orig{i}"))
                        .to_string_lossy()
                        .to_string(),
                ],
                note: format!("{tool} が必要 / needs {tool}"),
            });
        }
    }
    v
}

/// cobol_to は `RPOEM_DIR` を自分で読む。java_to と 2poem は引数で受け取るので、指定があれば渡す。
fn add_rpoem_path(jobs: &mut [Job], dir: Option<String>) {
    let Some(dir) = dir.filter(|d| !d.is_empty()) else {
        return;
    };
    for j in jobs
        .iter_mut()
        .filter(|j| j.program == "java_to" || j.program == "2poem")
    {
        j.args.extend(["--rpoem-path".to_string(), dir.clone()]);
    }
}

/// 同梱の変換器を探す。pl2pl の実行ファイルと同じ場所(`<名前>`)か `components/bin/` にあればそれを使い、
/// 無ければ PATH 上の名前をそのまま返す(従来どおり)。
fn resolve_in(dirs: &[std::path::PathBuf], name: &str) -> std::path::PathBuf {
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for d in dirs {
        for c in [
            d.join(&file),
            d.join("components").join("bin").join(&file),
            d.join("..").join("lib").join("pl2pl").join(&file),
        ] {
            if c.is_file() {
                return c;
            }
        }
    }
    std::path::PathBuf::from(name)
}

fn resolve_program(name: &str) -> std::path::PathBuf {
    let dirs: Vec<std::path::PathBuf> = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| vec![p.to_path_buf()]))
        .unwrap_or_default();
    resolve_in(&dirs, name)
}

/// 2poem / 2fastapi の出力に、起動の手順を書いた README.md を足す(既にあれば触らない)。
fn write_python_readme(job: &Job) {
    if job.program != "2poem" && job.program != "2fastapi" {
        return;
    }
    let after = |flag: &str| {
        job.args
            .iter()
            .position(|a| a == flag)
            .and_then(|i| job.args.get(i + 1))
    };
    let Some(dir) = after("-o").map(PathBuf::from) else {
        return;
    };
    let path = dir.join("README.md");
    if !dir.is_dir() || path.exists() {
        return;
    }
    let target = after("--target").map_or("fastapi", String::as_str);
    let mut limit = "本文は 64KiB まで / request bodies up to 64 KiB";
    let (start, port, report) = if job.program == "2poem" {
        ("cargo run --release".to_string(), 3000, "")
    } else {
        let report = std::fs::read_to_string(dir.join("CONVERSION_REPORT.md")).unwrap_or_default();
        if !dir.join("fa_safety.py").is_file() {
            // 2fastapi が保護を足せなかった(入口にアプリが無い、古い版など)
            limit = "**本文の上限と nosniff は付いていません**(自分で足してください)/ **no body limit or nosniff was added**";
        }
        let entry = if target == "rfastapi" {
            "run_rfastapi".to_string()
        } else {
            uvicorn_entry(&report, &dir)
        };
        (
            format!(
                "pip install -r requirements.txt\nuvicorn {entry}:app --host 127.0.0.1 --port 8000"
            ),
            8000,
            "- 変換の注意点は `CONVERSION_REPORT.md` / see `CONVERSION_REPORT.md` for warnings\n",
        )
    };
    let text = format!(
        "# pl2pl web: Python ({target})\n\n## 起動 / Run\n\n```sh\n{start}\n```\n\n- 待ち受け / listens on `127.0.0.1:{port}`。{limit}\n- URL は元のアプリのままです。/ URLs are kept from the original application.\n- 移植できていない処理がないか確認してください。/ Check for code that was not ported.\n{report}"
    );
    if let Err(e) = std::fs::write(&path, text) {
        eprintln!("  README.md を書けませんでした / could not write README.md: {e}");
    }
}

/// 2fastapi のレポートの `uvicorn <入口>:app` から入口を読む。無ければ main.py か app。
fn uvicorn_entry(report: &str, dir: &Path) -> String {
    report
        .split_once("uvicorn ")
        .and_then(|(_, rest)| rest.split_once(":app"))
        .map(|(name, _)| name.to_string())
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        })
        .unwrap_or_else(|| {
            if dir.join("main.py").is_file() {
                "main".into()
            } else {
                "app".into()
            }
        })
}

pub fn run(dir: &Path, out: &Path, target: &str, dry: bool) -> i32 {
    let jobs = plan(dir, out, target);
    if jobs.is_empty() {
        println!("pl2pl web: 変換できるもの(Java / COBOL / PHP / Flask・Django / C# / F# / VC++)が見つかりませんでした: {}", dir.display());
        return 1;
    }
    let mut fail = 0;
    for j in &jobs {
        println!("[{}] {} {}", j.label, j.program, j.args.join(" "));
        if dry {
            continue;
        }
        let exe = if j.program == "pl2pl" {
            std::env::current_exe().unwrap_or_else(|_| "pl2pl".into())
        } else {
            resolve_program(&j.program)
        };
        match Command::new(exe).args(&j.args).status() {
            Ok(s) if s.success() => write_python_readme(j),
            Ok(s) => {
                eprintln!("  失敗(終了コード {:?})", s.code());
                fail += 1;
            }
            Err(_) => {
                eprintln!(
                    "  `{}` が見つかりません。インストールしてください: {}",
                    j.program, j.note
                );
                fail += 1;
            }
        }
    }
    if fail > 0 {
        1
    } else {
        0
    }
}

/// 組み合わせ(backend x frontend x db)を選んだ変換。COBOL の出力フォルダ(`<out>/cobol`)へ骨組みを足す。
pub fn run_stack(dir: &Path, out: &Path, st: &crate::stack::Stack, dry: bool) -> i32 {
    println!(
        "組み合わせ / stack: backend={} frontend={} db={}",
        st.backend, st.frontend, st.db
    );
    let legacy = crate::stack::legacy_programs(dir);
    let skipped = crate::stack::skipped_programs(dir);
    if !skipped.is_empty() {
        println!("橋渡しの対象外 {} 本(呼び出せるプログラムにはなりません)。/ {} file(s) not bridged (they get no callable program):", skipped.len(), skipped.len());
        for (path, why) in skipped.iter().take(20) {
            println!("  {path}: {why}");
        }
        if skipped.len() > 20 {
            println!(
                "  ... 他 {} 本 / {} more",
                skipped.len() - 20,
                skipped.len() - 20
            );
        }
    }
    let (j, c, py, ph) = detect(dir);
    // Java と Python の変換器には axum / RPoRea の出力が無いので、近いもので出すことを知らせる
    if j + py.len() > 0 && matches!(st.backend.as_str(), "rust-axum" | "rporea") {
        let used = if st.backend == "rporea" {
            "rpoem"
        } else {
            "Poem"
        };
        println!("注意: Java / Python の変換結果は {} ではなく {used} で出力します。/ Note: converted Java / Python code is emitted for {used}, not {}.", st.backend, st.backend);
    }
    // Java の出力先は COBOL からだけ(Java の入力はそのまま Java、他の言語から Java への変換は無い)
    if st.backend.starts_with("java") || matches!(st.backend.as_str(), "php" | "laravel") {
        if c == 0 || j + py.len() + ph > 0 || !legacy.is_empty() {
            eprintln!("java / java-servlet / php / laravel は COBOL だけのフォルダに対応です(他の言語やフレームワークからの変換は未実装)。/ java, java-servlet, php and laravel accept COBOL-only folders (converting other languages or frameworks to them is not implemented).");
            return 2;
        }
        let code = run(dir, out, st.converter_target(), dry);
        if dry || code != 0 {
            return code;
        }
        let cobol_out = out.join("cobol");
        if st.backend == "laravel" {
            if let Err(e) = crate::laravel::scaffold(&cobol_out, st) {
                eprintln!(
                    "Laravel の設定を書けませんでした / could not write the Laravel settings: {e}"
                );
                return 1;
            }
        }
        if matches!(st.backend.as_str(), "php" | "laravel") && st.frontend == "react-ts" {
            if let Err(e) = crate::laravel::react(&cobol_out) {
                eprintln!("React の画面を書けませんでした / could not write the React page: {e}");
                return 1;
            }
        }
        if st.backend == "java-servlet" {
            match crate::java_web::scaffold_servlet(&cobol_out, st) {
                Ok(n) => println!(
                    "COBOL: Java Servlet アプリを {n} ファイル書きました → {}(使い方は README.md)",
                    cobol_out.display()
                ),
                Err(e) => {
                    eprintln!(
                        "Servlet アプリを作れませんでした / could not build the servlet app: {e}"
                    );
                    return 1;
                }
            }
        }
        return 0;
    }
    let mut code = 0;
    if st.backend == "go" && (j + py.len() + ph > 0 || (c == 0 && legacy.is_empty())) {
        eprintln!("go は COBOL とプログラムの橋渡し(C/C++/Fortran/Go/Python/PHP/Ruby/Perl)に対応です(Java・Web フレームワークの変換結果に Go 出力は未実装)。/ The go backend currently supports COBOL and the program bridge (C/C++/Fortran/Go/Python/PHP/Ruby/Perl); Go output for converted Java and web frameworks is not implemented yet.");
        eprintln!("ルートの骨組みだけなら `pl2pl ir <dir> --format go --out <out>`(本体は未移植で 501)。/ For a route skeleton only: `pl2pl ir <dir> --format go --out <out>` (bodies are not ported; routes answer 501).");
        return 2;
    }
    if j + c + py.len() + ph > 0 || legacy.is_empty() {
        // go の COBOL は Rust に変換してから Go の入口で呼ぶ
        let target = if st.backend == "go" {
            "rust-poem"
        } else {
            st.converter_target()
        };
        code = run(dir, out, target, dry);
    }
    if dry || code != 0 {
        if dry && !legacy.is_empty() {
            println!(
                "[C/C++/Fortran/Go/Python/PHP/Ruby/Perl {} 本] 橋渡し(そのまま使って {} から呼ぶ)",
                legacy.len(),
                st.backend
            );
        }
        return code;
    }
    let cobol_out = out.join("cobol");
    if cobol_out.is_dir() {
        let n = if st.backend == "go" {
            crate::stack::scaffold_cobol_go(&cobol_out, st)
        } else {
            crate::stack::scaffold(&cobol_out, st)
        };
        crate::stack::write_cobol_readme(&cobol_out, st);
        println!(
            "COBOL: 骨組みを {n} ファイル書きました → {}(使い方は README.md)",
            cobol_out.display()
        );
        let sql = crate::stack::sql_programs(&cobol_out);
        if !sql.is_empty() && st.sql_driver().is_none() {
            println!("注意: EXEC SQL を使うプログラム({})は DB の実行先が未登録です。このままでは SQLCODE=-1 になります。set_sql_handler で登録してください。/ Warning: programs using EXEC SQL ({}) have no database handler; every statement returns SQLCODE -1 until you register one with set_sql_handler.", sql.join(", "), sql.join(", "));
        }
    }
    if !legacy.is_empty() {
        let lo = out.join("legacy");
        let n = crate::stack::scaffold_legacy(&lo, dir, &legacy, st);
        println!("C/C++/Fortran/Go/Python/PHP/Ruby/Perl {} 本: 橋渡しを {n} ファイル書きました → {}(build.sh で元のソースをビルド)", legacy.len(), lo.display());
    }
    format_rust(&[cobol_out.join("src"), out.join("legacy").join("src")]);
    code
}

/// 生成した Rust を rustfmt で整える(人が読んで直せる形にする)。rustfmt が無ければ知らせるだけ。
fn format_rust(dirs: &[PathBuf]) {
    for dir in dirs {
        // lib.rs と main.rs を渡せば、mod でつながるファイルもまとめて整う
        for root in ["lib.rs", "main.rs"].map(|name| dir.join(name)) {
            if !root.is_file() {
                continue;
            }
            match std::process::Command::new("rustfmt").args(["--edition", "2021"]).arg(&root).status() {
                Ok(s) if s.success() => {}
                _ => println!("rustfmt で整形できませんでした / not formatted (rustfmt unavailable or failed): {}", root.display()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn net_sources_get_convert_and_run_jobs() {
        let d = std::env::temp_dir().join(format!("pl2pl_net_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.cs"), "class P { static void Main() {} }").unwrap();
        std::fs::write(d.join("b.fs"), "printfn \"x\"").unwrap();
        std::fs::write(
            d.join("c.cpp"),
            "#include \"stdafx.h\"
int _tmain() { return 0; }",
        )
        .unwrap();
        std::fs::write(d.join("plain.cpp"), "int main() { return 0; }").unwrap();
        let j = net_jobs(&d, Path::new("o"));
        let a: Vec<String> = j.iter().map(|x| x.args[0].clone()).collect();
        assert_eq!(
            a,
            [
                "cs2rust",
                "net-run",
                "fs2rust",
                "net-run",
                "vcpp2rust",
                "net-run"
            ],
            "{a:?}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn bundled_converter_is_preferred() {
        let d = std::env::temp_dir().join(format!("pl2pl_res_{}", std::process::id()));
        std::fs::create_dir_all(d.join("components").join("bin")).unwrap();
        let file = if cfg!(windows) {
            "java_to.exe"
        } else {
            "java_to"
        };
        assert_eq!(
            resolve_in(std::slice::from_ref(&d), "java_to"),
            std::path::PathBuf::from("java_to")
        ); // 無ければ PATH の名前
        std::fs::write(d.join("components").join("bin").join(file), "x").unwrap();
        assert_eq!(
            resolve_in(std::slice::from_ref(&d), "java_to"),
            d.join("components").join("bin").join(file)
        );
        std::fs::write(d.join(file), "x").unwrap();
        assert_eq!(
            resolve_in(std::slice::from_ref(&d), "java_to"),
            d.join(file)
        ); // 実行ファイルの隣が先
        let bin = d.join("usr").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::create_dir_all(d.join("usr").join("lib").join("pl2pl")).unwrap();
        std::fs::write(d.join("usr").join("lib").join("pl2pl").join(file), "x").unwrap();
        assert_eq!(
            resolve_in(std::slice::from_ref(&bin), "java_to"),
            bin.join("..").join("lib").join("pl2pl").join(file)
        ); // deb/pkg の /usr/lib/pl2pl
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn rpoem_dir_is_passed_to_converters_that_need_it() {
        let job = |p: &str| Job {
            label: String::new(),
            program: p.into(),
            args: vec![],
            note: String::new(),
        };
        let mut v = vec![job("java_to"), job("cobol_to"), job("2poem")];
        add_rpoem_path(&mut v, Some("/x/RPoem".into()));
        assert_eq!(v[0].args, ["--rpoem-path", "/x/RPoem"]);
        assert!(v[1].args.is_empty());
        assert_eq!(v[2].args, ["--rpoem-path", "/x/RPoem"]);
        let mut none = vec![job("java_to")];
        add_rpoem_path(&mut none, None);
        assert!(none[0].args.is_empty());
    }

    #[test]
    fn python_outputs_get_a_readme_with_the_start_command() {
        let d = std::env::temp_dir().join(format!("pl2pl_pyr_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(
            d.join("CONVERSION_REPORT.md"),
            "Run: `uvicorn pkg.server:app --reload`\n",
        )
        .unwrap();
        let _ = std::fs::remove_file(d.join("README.md"));
        let dir = d.to_string_lossy().to_string();
        let job = Job {
            label: String::new(),
            program: "2fastapi".into(),
            args: vec!["-o".into(), dir, "--target".into(), "fastapi".into()],
            note: String::new(),
        };
        write_python_readme(&job);
        let text = std::fs::read_to_string(d.join("README.md")).unwrap();
        assert!(
            text.contains("uvicorn pkg.server:app --host 127.0.0.1 --port 8000"),
            "{text}"
        );
        assert!(text.contains("no body limit"), "{text}");
        std::fs::remove_file(d.join("README.md")).unwrap();
        std::fs::write(d.join("fa_safety.py"), "").unwrap();
        write_python_readme(&job);
        assert!(std::fs::read_to_string(d.join("README.md"))
            .unwrap()
            .contains("up to 64 KiB"));
        assert_eq!(uvicorn_entry("uvicorn x;rm:app", &d), "app");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn plans_by_content() {
        let d = std::env::temp_dir().join(format!("pl2pl_web_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("A.java"), "class A {}").unwrap();
        std::fs::write(d.join("p.cbl"), "PROGRAM-ID. P.").unwrap();
        std::fs::write(d.join("app.py"), "from flask import Flask\n").unwrap();
        std::fs::write(
            d.join("routes.php"),
            "<?php
Route::get('/', fn() => 1);
",
        )
        .unwrap();
        let jobs = plan(&d, Path::new("out"), "fastapi");
        let progs: Vec<&str> = jobs.iter().map(|j| j.program.as_str()).collect();
        assert_eq!(progs, vec!["java_to", "cobol_to", "pl2pl", "2fastapi"]);
        let poem = plan(&d, Path::new("out"), "rpoem");
        assert!(poem
            .iter()
            .any(|j| j.program == "2poem" && j.args.contains(&"rpoem".to_string())));
        std::fs::remove_dir_all(&d).ok();
    }
}
