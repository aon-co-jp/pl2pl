#![allow(
    clippy::regex_creation_in_loops,
    clippy::type_complexity,
    clippy::needless_range_loop,
    clippy::if_same_then_else
)]

mod advice;
mod basic2rust;
mod blade;
mod c2rust;
mod cobol;
mod cport;
mod cs2rust;
mod cxx;
mod db;
mod emit_go;
mod emit_py;
mod f2c;
mod f2rust;
mod fbasic_ir;
mod field_port;
mod front;
mod fs2rust;
mod github;
mod go2rust;
mod gotype;
mod gpu;
mod i18n;
mod info;
mod ir;
mod ir_emit;
mod ir_js;
mod ir_more;
mod ir_skel;
mod java_web;
mod js2rust;
mod kintone;
mod kokkos;
mod laravel;
mod llm;
mod loops;
mod maturity;
mod middleware;
mod mini;
mod mojo_struct;
mod msx_tok;
mod n88_tok;
mod netrun;
mod omp;
mod knowledge;
mod learned;
mod php;
mod phplang;
mod portable;
mod py2rust;
mod pyai;
mod pyhpc;
mod self_rmojo;
mod sqlapp;
mod stack;
#[cfg(feature = "tls")]
mod startup;
mod test_mode;
mod util;
#[cfg(test)]
mod util_files_tests;
mod vba;
mod vcpp;
mod watch;
mod web;
mod wp;

use std::path::{Path, PathBuf};

const USAGE: &str = "pl2pl — プラットフォーム/HPC 移植コンバーター / platform and HPC porting converters
  --lang <ja,en,...>  変換後コメントの言語(1〜4言語、既定 ja,en。英語だけ/他1言語との組み合わせも可。ja en zh zh-TW ko de fr es pt ru it nl pl tr vi th id hi sv uk cs el ar fa)
                      comment languages in converted output (1 to 4, default ja,en)

  pl2pl cobol <dir|file> --out <dir> [--os linux|macos|unix|windows] [--dialect ibm|mf|default]
                                             COBOL(IBM)+JCL → 選んだ OS の GnuCOBOL(ソースは変えず、検出・ビルド手順・JCL→bash)
  pl2pl basic2rust <dir|file> --out <dir>    (最初の一歩)行番号つき BASIC → Rust [--dialect n88|fbasic|hitachi|msx](N88=NEC PC-8801/9801、fbasic=富士通 FM-7/77/77AV/FMR、hitachi=日立 ベーシックマスター/MB-S1、msx)
  pl2pl basic-detok <dir> --out <dir> [--format msx|fbasic]  中間コードの BASIC を文字の .bas へ
  pl2pl wp-extract <image> --out <dir>       FAT12 のフロッピーイメージ(MS-DOS・PC-98 形式、ベタまたは D88)から全ファイルを取り出す。--fbasic で富士通 FM-7 系 F-BASIC のディスク
  pl2pl wp-text <dir|file> --out <dir>       Shift_JIS の文書(.txt/.doc)を UTF-8 へ(CR LF→LF、末尾の 0x1A を除く)。--rtf で RTF、--docx で docx へ。.rtf は本文を取り出して .txt へ
  pl2pl wp-backup <dir|file> --out <dir>     ワープロ文書・FDイメージのバックアップ(元に書き込まない、SHA-256 と形式推定を WP-MANIFEST.tsv に、複製後に検査)
  pl2pl c2rust <dir|file> --out <dir>        (最初の一歩)単純な C(変数・if/while/for・関数・printf)→ Rust。わからない行は TODO で残す
  pl2pl f2c <dir|file> --out <dir>           (最初の一歩)単純な Fortran → C。わからない行は TODO で残す
  pl2pl c2go|rust2go <dir|file> --out <dir>  単純な C / Rust(変数・for・while・if・関数・出力)→ Go
  pl2pl c2py|rust2py <dir|file> --out <dir>  単純な C / Rust → Python 3(対応外は NotImplementedError)
  pl2pl vba2py <dir|file> --out <dir>        (最初の一歩)書き出した Excel / Access の VBA(.bas・.cls・.vba)→ Python。表はメモリ上、Access の DB は SQLite
  pl2pl sql2rkintone <dir|file> --out <dir>  SQL の CREATE TABLE と INSERT → RKintone のアプリとレコード(rkintone.Data/Import に渡す JSON)
  pl2pl sql2kintone <dir|file> --out <dir>  SQL の CREATE TABLE と INSERT → kintone のフィールド定義(*.fields.json)とレコード(*.records.json)
  pl2pl rkintone2kintone <dir|file> --out <dir>  RKintone のアプリ(rkintone.Data/Export の JSON)→ kintone のフィールド定義(*.fields.json)とレコード(*.records.json)
  pl2pl rkintone2sql <dir|file> --out <dir> [--dialect mysql|portable]  RKintone のアプリ(rkintone.Data/Export の JSON)→ SQL の CREATE TABLE と INSERT(schema.sql)
  pl2pl kintone <dir|file> --out <dir>       kintone のカスタマイズ JavaScript を解析(イベント・項目・API の一覧と RKintone のアプリ定義の下書き。定義・レコード・プロセス管理・一覧の JSON は取り込み用の本文にする)
  pl2pl c2f <dir|file> --out <dir>           (最初の一歩)単純な C(main の中の変数・for・while・if・printf)→ Fortran
  pl2pl c2cpp <dir|file> --out <dir>         C → C++(ヘッダー・予約語の名前・malloc のキャストを報告)
  pl2pl cpp2c <dir|file> --out <dir>         (最初の一歩)単純な C++(cout・nullptr・bool)→ C。class 等は TODO で残す
  pl2pl fields <from> <to> <file>            項目定義 / kintone, rkintone, raccess
  pl2pl self-port <rmojo|mojo|flask> INPUT OUTPUT   Port Studio selectors or src/portable.rs to RMojo
  pl2pl test [--out DIR]                  Offline TEST / 35 cases
  pl2pl github download OWNER/REPO PARENT [PROJECT]   Download to pl2pl/[PROJECT]/REPO
  pl2pl github regress                     Recheck saved inputs, write regression.html
  pl2pl github search|get|convert           GitHub samples / サンプル検索・変換
  pl2pl portable page-<html|vue|svelte|react> page-<target> <file> --rmojo  RMojo + RFaRea (pl2pl-port)
  pl2pl portable <from> <to> <file>          整数 x の代入・加減算・出力 / integer x, +/- and print or static/bound h1
  pl2pl rust2c <dir|file> --out <dir>        (最初の一歩)単純な Rust(fn main の let・for・while・if・println!)→ C
  pl2pl rust2f <dir|file> --out <dir>        (最初の一歩)単純な Rust → Fortran
  pl2pl f2rust <dir|file> --out <dir>        (最初の一歩)単純な Fortran(program・integer/real・do・if・print *)→ Rust。わからない行は TODO で残す
  pl2pl cport  <dir|file> --out <dir>        UNIX の C → Windows/Linux で通る C(互換ヘッダー+報告)
  pl2pl omp    <dir|file> --out <dir>        C/C++ の独立ループへ OpenMP 指示行を付ける
  pl2pl kokkos <dir|file> --out <dir>        C++ の独立ループを Kokkos へ
  pl2pl py2rust <dir|file> --out <dir>       (最初の一歩)単純な Python 3(int/float/str・算術・print・if/while/for range・def)→ Rust。わからない行は TODO で残す
  pl2pl go2rust <dir|file> --out <dir>       (最初の一歩)単純な Go(func・:=・var・for・if・fmt.Println/Printf・int/float64/string/bool)→ Rust。わからない行は TODO で残す
  pl2pl fs2rust <dir|file> --out <dir>       (最初の一歩)単純な F#(let 関数・let mutable・for/while/if・printfn)→ Rust
  pl2pl vcpp2rust <dir|file> --out <dir>     VC++ 固有部分(stdafx.h・_tmain・_T・printf_s)を直して c2rust へ
  pl2pl net-run <file.cs|file.fs|file.cpp>   元の C#/F# を dotnet で、VC++ を g++(互換ヘッダー付き)で実行し標準出力を出す
  pl2pl cs2rust <dir|file> --out <dir>       (最初の一歩)単純な C#(static メソッド・int/long/double/bool/string・for/while/if・Console.WriteLine・補間文字列)→ Rust。わからない行は TODO で残す
  pl2pl js2rust <dir|file> --out <dir>       (最初の一歩)単純な JavaScript(let/const・function・for/while/if・console.log・テンプレート文字列・数値は f64)→ Rust。わからない行は TODO で残す
  pl2pl pyai   <dir|file> --out <dir>  Python 2/3 の判定と 2→3 変換、AI ライブラリ(numpy・torch 等)の Rust 側の対応先
  pl2pl pyhpc  <dir|file> --out <dir> [--mpi]  Python の数値関数へ Numba、--mpi で mpi4py の雛形
  pl2pl web    <dir> --backend <rust-axum|rust-poem|fastapi|rfastapi|rpoem|rporea|go|java|java-servlet|php|laravel> [--frontend bootstrap-ts|rust-wasm|none|jsp|react-ts] [--db none|mysql|mariadb|tidb|postgres|cockroachdb|yugabytedb|aruaru-db|redshift|sqlite|oracle|sqlserver|db2|snowflake] [--html html5|rhtml] [--css css3|rcss] [--script typescript|rtypescript|javascript] [--ui bootstrap|rbootstrap] [--also tauri,cosmo,nodejs,...] --out <dir>
                                              COBOL(など)を、選んだ組み合わせのアプリの骨組みごと変換(最優先機能)。
                                              C/C++/Fortran/Go/Python/PHP/Ruby/Perl の単体プログラムは書き換えずに呼ぶ(go の Java・Web フレームワーク出力は未実装)
  pl2pl web    <dir> --target <fastapi|rfastapi|rust-poem|rpoem> --out <dir> [--dry-run]
                                              Java/COBOL/Flask/Django を判定し java_to・cobol_to・2fastapi・2poem へ振り分け
  pl2pl php    <dir> --out <dir> [--target fastapi|rfastapi] [--explain]   PHP(Laravel/Symfony)のルートを FastAPI の骨組みへ
  pl2pl gpu    <dir|file> --out <dir> --target <open-cuda|open-directx>   (試作)独立ループから GPU カーネル(.cu / .hlsl)
  pl2pl doctor                                   open-cpu(同梱)で検出した CPU 情報と、同梱コンポーネントの一覧
  pl2pl llm setup [--url http://127.0.0.1:4600] [--model <id>] [--dry-run]
                                              この PC のメモリに合う aruaru-llm のモデルを自動選択して導入(実行したときだけダウンロード)
  pl2pl llm start [--url ...]                  同梱の aruaru-llm を 127.0.0.1 で起動(動いていれば何もしない)
  pl2pl config [llm <auto|off|モデルID>]        LLM の自動導入を外す(off)/ 既定(auto)/ モデル固定。PL2PL_NO_LLM=1 でも外せる
  pl2pl watch [--registry F] [--repo DIR] [--vc version-control] [--dry-run]
                                              言語・FWの新版を検知→通し試験→自動追従→version-controlで修正→メール/LINE通知(毎晩・毎朝に実行)
  pl2pl ir <dir> --out <dir> [--format json|openapi|fastapi|sinatra|aspnet|fsharp|mojolicious|mojo|go|nextjs|nuxt|nestjs|jquery]   (試作)共通の中間表現: 多くの言語のルートを JSON / OpenAPI / 骨組みへ
  pl2pl maturity [--repo DIR] [--llm URL] [--apply]
                                              含んでいるが互換が未完成の物(Tauri・Cosmo 互換など)を試験で判定。完成なら『選べない』側へ(--apply で台帳に反映)
  pl2pl info [ui|nojs|json|connect|shared] [--lang ja|en|zh-CN|zh-TW|ko|de|ru|fr|it|ar|fa] [--html]
                                              設計思想(RPoem / RPoRea など)の説明とメリット・デメリットを11言語で表示(--html で画面用 HTML)
  pl2pl --version
";

fn arg(a: &[String], k: &str) -> Option<String> {
    a.iter()
        .position(|x| x == k)
        .and_then(|i| a.get(i + 1).cloned())
}

mod page_runtime;
mod preflight;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).map(String::as_str).unwrap_or("");
    if cmd == "self-port"
        && a.len() == 5
        && a[2] == "rmojo"
        && Path::new(&a[3]).extension().is_some_and(|e| e == "rs")
    {
        if let Err(e) = self_rmojo::export(&a[3], &a[4]) {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    if cmd == "self-port" {
        let python = if cfg!(windows) { "python" } else { "python3" };
        let status = std::process::Command::new(python)
            .args(["-I", "-c", include_str!("../studio/selfport.py")])
            .args(&a[2..])
            .env("PYTHONUTF8", "1")
            .status();
        match status {
            Ok(s) => std::process::exit(s.code().unwrap_or(1)),
            Err(e) => {
                eprintln!("Python 3 required: {e}");
                std::process::exit(2)
            }
        }
    }
    if cmd == "test" || cmd == "--test" {
        let result = test_mode::run(&a[2..]);
        if let Err(ref e) = result {
            eprintln!("{e}");
        }
        if a.get(2).map(String::as_str) == Some("--interactive") {
            println!("Enter: close");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
        if result.is_err() {
            std::process::exit(1);
        }
        return;
    }
    if cmd == "github" {
        if let Err(e) = github::run(&a[2..]) {
            eprintln!("pl2pl github: {e}");
            std::process::exit(1);
        }
        return;
    }
    let manual = cmd == "self-update";
    if !matches!(cmd, "--version" | "-V" | "--help" | "-h") {
        #[cfg(feature = "tls")]
        if let Err(e) = startup::startup(manual) {
            eprintln!("Update skipped / 更新を見送りました: {e}");
            if manual {
                std::process::exit(1);
            }
        }
        #[cfg(not(feature = "tls"))]
        if manual {
            eprintln!("TLS required / TLS が必要です");
            std::process::exit(1);
        }
        if manual {
            return;
        }
    }
    if matches!(cmd, "fields" | "portable") {
        if let Some(p) = a.get(4) {
            preflight::check(Path::new(p), cmd);
        }
    }
    if cmd == "fields" {
        let result = match &a[2..] {
            [from, to, file] => std::fs::read_to_string(file)
                .map_err(|e| e.to_string())
                .and_then(|src| field_port::convert(from, to, &src)),
            _ => Err("pl2pl fields <from> <to> <file>".into()),
        };
        match result {
            Ok(data) => println!("{data}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2);
            }
        }
        return;
    }
    if cmd == "portable" {
        let result = match &a[2..] {
            [from, to, path, flag] if flag == "--rmojo" => page_runtime::run(from, to, path),
            args => portable::run(args),
        };
        if let Err(e) = result {
            eprintln!("{e}");
            std::process::exit(2);
        }
        return;
    }
    if cmd == "--version" || cmd == "-V" {
        println!(
            "pl2pl {}",
            option_env!("PL2PL_RELEASE_TAG")
                .unwrap_or(env!("CARGO_PKG_VERSION"))
                .trim_start_matches('v')
        );
        return;
    }
    if cmd == "net-run" {
        let Some(f) = a.get(2) else {
            eprintln!("使い方 / usage: pl2pl net-run <file.cs|file.fs|file.cpp> [--work <dir>]");
            std::process::exit(2);
        };
        let work = arg(&a, "--work").map(PathBuf::from).unwrap_or_else(|| {
            std::env::temp_dir().join(format!("pl2pl-net-run-{}", std::process::id()))
        });
        match netrun::run_original(Path::new(f), &work) {
            Ok(o) => {
                use std::io::Write;
                let _ = std::io::stdout().write_all(&o.stdout);
                return;
            }
            Err(e) => {
                eprintln!("pl2pl net-run: {e}");
                std::process::exit(1);
            }
        }
    }
    if cmd == "doctor" {
        println!("{}", open_cpu::runtime_report());
        println!("同梱コンポーネント / bundled components: open-cpu(ライブラリとして内蔵)。open-cuda・open-directx(試作の出力先)・aruaru-llm(任意のAI補助、別途導入)は components/README.md を参照");
        return;
    }
    if cmd == "llm" && a.get(2).map(String::as_str) == Some("setup") {
        let url = arg(&a, "--url").unwrap_or_else(|| "http://127.0.0.1:4600".into());
        std::process::exit(llm::setup(
            &url,
            a.iter().any(|x| x == "--dry-run"),
            arg(&a, "--model").as_deref(),
        ));
    }
    if cmd == "config" {
        match (a.get(2).map(String::as_str), a.get(3)) {
            (Some("llm"), Some(v)) => match llm::set_choice(v) {
                Ok(()) => println!("llm = {v}(保存先 {})", llm::config_path().display()),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(2);
                }
            },
            _ => println!(
                "llm = {}(設定ファイル {})
変更: pl2pl config llm <auto|off|モデルID>。環境変数 PL2PL_NO_LLM=1 でも外せます",
                llm::llm_choice(),
                llm::config_path().display()
            ),
        }
        return;
    }
    if cmd == "llm" && a.get(2).map(String::as_str) == Some("start") {
        let url = arg(&a, "--url").unwrap_or_else(|| "http://127.0.0.1:4600".into());
        match llm::ensure_running(&url) {
            Ok(()) => println!("aruaru-llm は {url} で動いています"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if cmd == "watch" {
        // 毎晩・毎朝のスケジューラから呼ぶ: 新版の検知 → 確認 → 自動追従 → version-control で修正 → 通知
        let o = watch::Opts {
            registry: arg(&a, "--registry")
                .map(Into::into)
                .unwrap_or_else(|| "registry/ecosystem.toml".into()),
            repo: arg(&a, "--repo")
                .map(Into::into)
                .unwrap_or_else(|| ".".into()),
            dry: a.iter().any(|x| x == "--dry-run"),
            vc: arg(&a, "--vc").map(Into::into),
        };
        std::process::exit(watch::run(&o));
    }
    if cmd == "info" {
        std::process::exit(info::run(&a));
    }
    if cmd == "maturity" {
        // 互換の完成度を試験で判定(open-cpu で並列数を決め、aruaru-llm の参考意見つき)。--apply で台帳へ反映
        let repo = std::path::PathBuf::from(arg(&a, "--repo").unwrap_or_else(|| "..".into()));
        std::process::exit(maturity::run_cmd(
            &repo,
            arg(&a, "--llm").as_deref(),
            a.iter().any(|x| x == "--apply"),
        ));
    }
    // 変換後コメントの言語(既定 ja,en。--lang en / ja,en,fr / all)
    if let Some(l) = arg(&a, "--lang") {
        i18n::set_lang(&l);
    }
    let (Some(input), Some(out)) = (a.get(2).filter(|x| !x.starts_with("--")), arg(&a, "--out"))
    else {
        println!("{USAGE}");
        std::process::exit(if cmd.is_empty() { 0 } else { 2 });
    };
    let (input, out) = (PathBuf::from(input), PathBuf::from(out));
    if !input.exists() {
        eprintln!("pl2pl: 入力がありません: {}", input.display());
        std::process::exit(2);
    }
    if cmd == "doctor" {
        println!("{}", open_cpu::runtime_report());
        println!("同梱コンポーネント / bundled components: open-cpu(ライブラリとして内蔵)。open-cuda・open-directx(試作の出力先)・aruaru-llm(任意のAI補助、別途導入)は components/README.md を参照");
        return;
    }
    preflight::check(&input, cmd);
    if cmd == "web" {
        let dry = a.iter().any(|x| x == "--dry-run");
        // 組み合わせ選択: --backend / --frontend / --db のどれかがあれば、--target より優先して骨組みを足す
        if let Some(b) = arg(&a, "--backend") {
            if let Some(n) = advice::backend_notice(&b) {
                println!("{n}");
            }
            let fe = arg(&a, "--frontend").unwrap_or_else(|| {
                if matches!(b.as_str(), "rpoem" | "rporea") {
                    "rust-wasm".into()
                } else {
                    "bootstrap-ts".into()
                }
            });
            if let Some(also) = arg(&a, "--also") {
                let (why, notes) = advice::check_also(&b, &fe, &also);
                for n in &notes {
                    println!("{n}");
                }
                if !why.is_empty() {
                    for w in &why {
                        eprintln!("pl2pl web: {w}");
                    }
                    std::process::exit(2);
                }
            }
            match stack::Stack::new(
                &b,
                arg(&a, "--frontend").as_deref(),
                arg(&a, "--db").as_deref(),
            ) {
                Ok(st) => {
                    let front = match front::Front::new(
                        arg(&a, "--html").as_deref(),
                        arg(&a, "--css").as_deref(),
                        arg(&a, "--script").as_deref(),
                        arg(&a, "--ui").as_deref(),
                    ) {
                        Ok(f) => f,
                        Err(e) => {
                            eprintln!("pl2pl web: {e}");
                            std::process::exit(2);
                        }
                    };
                    if !front.is_standard() && st.frontend != "bootstrap-ts" {
                        eprintln!("pl2pl web: --html / --css / --script / --ui は --frontend bootstrap-ts のときに選べます / these options need --frontend bootstrap-ts");
                        std::process::exit(2);
                    }
                    let code = web::run_stack(&input, &out, &st, dry);
                    if code == 0 && !dry && !front.is_standard() {
                        let (pages, notes) = front::apply(&out, &front);
                        println!("画面の部品の選択を {pages} か所に反映しました / front-end choices applied to {pages} page(s)");
                        for n in notes {
                            println!("注意: {n}");
                        }
                    }
                    std::process::exit(code)
                }
                Err(e) => {
                    eprintln!("pl2pl web: {e}");
                    std::process::exit(2);
                }
            }
        }
        let t = arg(&a, "--target").unwrap_or_else(|| "fastapi".into());
        std::process::exit(web::run(&input, &out, &t, dry));
    }
    if cmd == "rkintone2sql" {
        let sources: Vec<(String, String)> = util::files(&input, &["json"])
            .iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(p)))
            .collect();
        let dialect = arg(&a, "--dialect").unwrap_or_else(|| "mysql".into());
        if dialect != "mysql" && dialect != "portable" {
            eprintln!("pl2pl rkintone2sql: --dialect は mysql か portable です / --dialect must be mysql or portable");
            std::process::exit(2);
        }
        let Some((sql, notes)) = sqlapp::export_sql(&sources, &dialect) else {
            eprintln!(
                "pl2pl rkintone2sql: RKintone のアプリが見つかりません / no RKintone app found"
            );
            std::process::exit(1);
        };
        let report = format!("# pl2pl rkintone2sql\n\n`schema.sql` は {dialect} 向けです。写真・動画・自動計算の項目は移しません。この SQL は `pl2pl sql2rkintone` で RKintone へ戻せます。\n`schema.sql` is for the {dialect} dialect. Photo, video and calc fields are not moved. `pl2pl sql2rkintone` can bring this SQL back into RKintone.\n\n{}\n", notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n"));
        for (name, text) in [("schema.sql", sql), ("SQL.md", report)] {
            if let Err(e) = util::write(&out, Path::new(name), &text) {
                eprintln!("pl2pl rkintone2sql: 書き出せません {name}: {e}");
                std::process::exit(1);
            }
        }
        println!(
            "pl2pl rkintone2sql: {} → {}/schema.sql",
            sources.len(),
            out.display()
        );
        return;
    }
    if cmd == "sql2rkintone" {
        let sources: Vec<(String, String)> = util::files(&input, &["sql", "ddl"])
            .iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(p)))
            .collect();
        let Some((body, notes)) = sqlapp::convert(&sources) else {
            eprintln!("pl2pl sql2rkintone: CREATE TABLE が見つかりません / no CREATE TABLE found");
            std::process::exit(1);
        };
        let report = format!("# pl2pl sql2rkintone\n\n`rkintone-package.json` は RKintone の `rkintone.Data/Import` にそのまま渡せます。データは INSERT の値だけを移します。主キー、外部キー、索引は移しません。\nPost `rkintone-package.json` to RKintone's `rkintone.Data/Import`. Only data in INSERT statements is moved; keys and indexes are not.\n\n{}\n", notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n"));
        for (name, text) in [("rkintone-package.json", body), ("RKINTONE.md", report)] {
            if let Err(e) = util::write(&out, Path::new(name), &text) {
                eprintln!("pl2pl sql2rkintone: 書き出せません {name}: {e}");
                std::process::exit(1);
            }
        }
        println!(
            "pl2pl sql2rkintone: {} → {}/rkintone-package.json",
            sources.len(),
            out.display()
        );
        return;
    }
    if cmd == "sql2kintone" {
        let sources: Vec<(String, String)> = util::files(&input, &["sql", "ddl"])
            .iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(p)))
            .collect();
        let Some((body, notes)) = sqlapp::convert(&sources) else {
            eprintln!("pl2pl sql2kintone: CREATE TABLE が見つかりません / no CREATE TABLE found");
            std::process::exit(1);
        };
        let mut files = sqlapp::kintone_files(&body);
        let report = format!("# pl2pl sql2kintone

`<名前>.fields.json` は kintone のフィールド定義(`POST /k/v1/preview/app/form/fields.json` の `properties`)、`<名前>.records.json` は `POST /k/v1/records.json` の `records` です(100 件ずつに分けて送ります)。kintone へ送るのはこのコマンドではなく、利用者自身です。
`<name>.fields.json` holds the form `properties` for kintone's form-fields API and `<name>.records.json` the `records` for its records API (send 100 at a time). This command only writes files; it never contacts kintone.

{}
", notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("
"));
        files.push(("KINTONE.md".into(), report));
        for (name, text) in files {
            if let Err(e) = util::write(&out, Path::new(&name), &text) {
                eprintln!("pl2pl sql2kintone: 書き出せません {name}: {e}");
                std::process::exit(1);
            }
        }
        println!("pl2pl sql2kintone: {} → {}", sources.len(), out.display());
        return;
    }
    if cmd == "rkintone2kintone" {
        let sources: Vec<(String, String)> = util::files(&input, &["json"])
            .iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(p)))
            .collect();
        let Some((mut files, notes)) = sqlapp::rkintone_to_kintone(&sources) else {
            eprintln!(
                "pl2pl rkintone2kintone: RKintone のアプリが見つかりません / no RKintone app found"
            );
            std::process::exit(1);
        };
        let report = format!("# pl2pl rkintone2kintone\n\n`<名前>.fields.json` は kintone のフォーム項目定義、`<名前>.records.json` は `records` です。kintone へは送りません。\n`<name>.fields.json` is the kintone form `properties` and `<name>.records.json` the `records`. Nothing is sent to kintone.\n\n{}\n", notes.iter().map(|n| format!("- {n}")).collect::<Vec<_>>().join("\n"));
        files.push(("KINTONE.md".into(), report));
        for (name, text) in files {
            if let Err(e) = util::write(&out, Path::new(&name), &text) {
                eprintln!("pl2pl rkintone2kintone: 書き出せません {name}: {e}");
                std::process::exit(1);
            }
        }
        println!(
            "pl2pl rkintone2kintone: {} → {}",
            sources.len(),
            out.display()
        );
        return;
    }
    if cmd == "kintone" {
        let mut found = kintone::Found::default();
        let files = util::files(&input, &["js", "ts", "jsx", "tsx", "mjs"]);
        for (p, rel) in &files {
            let name = rel.to_string_lossy().replace('\\', "/");
            if !name.ends_with(".min.js") && !name.contains("node_modules/") {
                kintone::scan(&name, &util::read(p), &mut found);
            }
        }
        let jsons: Vec<(String, String)> = util::files(&input, &["json"])
            .iter()
            .filter(|(p, rel)| {
                !rel.to_string_lossy().contains("node_modules")
                    && std::fs::metadata(p).is_ok_and(|m| m.len() <= 4 * 1024 * 1024)
            })
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(p)))
            .collect();
        let mut outputs = kintone::outputs(&found);
        if let Some((body, used)) = kintone::import_body(&jsons) {
            println!("pl2pl kintone: {} → rkintone-import.json(RKintone の rkintone.Kintone/Import に渡せます / ready for RKintone)", used.join(", "));
            outputs.push(("rkintone-import.json".to_string(), body));
        }
        for (name, text) in outputs {
            if let Err(e) = util::write(&out, Path::new(&name), &text) {
                eprintln!("pl2pl kintone: 書き出せません {name}: {e}");
                std::process::exit(1);
            }
        }
        println!(
            "pl2pl kintone: イベント {}・項目 {}・API {} → {}/KINTONE.md",
            found.events.len(),
            found.fields.len(),
            found.apis.len(),
            out.display()
        );
        return;
    }
    if cmd == "ir" {
        // 共通の中間表現(試作): 入力のルートを IR にして、json か openapi で書き出す
        let fmt = arg(&a, "--format").unwrap_or_else(|| "json".into());
        let extensions: Vec<&str> = ["php", "py", "java"]
            .iter()
            .chain(ir_more::EXTENSIONS)
            .copied()
            .collect();
        let files: Vec<(String, String)> = util::files(&input, &extensions)
            .into_iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(&p)))
            .collect();
        let mut w: Vec<String> = vec![];
        let php_files: Vec<(String, String)> = files
            .iter()
            .filter(|(n, _)| n.ends_with(".php"))
            .cloned()
            .collect();
        // 入力側は拡張子で自動判定(PHP / Python / Java)。出力側は --format で選ぶ
        let mut eps = ir::from_php(&php::extract(&php_files, &mut w));
        eps.extend(ir::from_python(&files));
        eps.extend(ir::from_java(&files));
        eps.extend(ir::from_java_other(&files));
        eps.extend(ir_more::from_files(&files, &mut w));
        for warning in &w {
            eprintln!("pl2pl ir: {warning}");
        }
        // ルートが1つも見つからなかったファイルは黙って捨てず、報告する(正規表現による検出なので取りこぼしがありうる)
        let silent: Vec<&str> = files
            .iter()
            .filter(|(n, _)| !eps.iter().any(|e| &e.source == n))
            .map(|(n, _)| n.as_str())
            .collect();
        if !silent.is_empty() {
            println!("pl2pl ir: ルートを検出しなかったファイル {} 件(ルートが無いか、未対応の書き方): {}", silent.len(), silent.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
        }
        let skeleton = match fmt.as_str() {
            "go" => Some(ir_skel::go(&eps)),
            "mojo" => Some(ir_skel::mojo(&eps)),
            "mojolicious" => Some(ir_skel::mojolicious(&eps)),
            "sinatra" => Some(ir_skel::sinatra(&eps)),
            "aspnet" => Some(ir_skel::csharp(&eps)),
            "fsharp" => Some(ir_skel::fsharp(&eps)),
            _ => None,
        };
        let mut js_warn = vec![];
        let js = match fmt.as_str() {
            "nextjs" => Some(ir_js::nextjs(&eps, &mut js_warn)),
            "nuxt" => Some(ir_js::nuxt(&eps, &mut js_warn)),
            "nestjs" => Some(ir_js::nestjs(&eps, &mut js_warn)),
            "jquery" => Some(ir_js::jquery(&eps, &mut js_warn)),
            _ => None,
        };
        if let Some(js) = js {
            for warning in &js_warn {
                eprintln!("pl2pl ir: {warning}");
            }
            for (name, text) in &js {
                let _ = util::write(&out, Path::new(name), text);
            }
            println!(
                "pl2pl ir: {} 件のルート → {}({fmt}。サーバーの本体は未移植で 501 を返します)",
                eps.len(),
                out.display()
            );
            return;
        }
        if let Some(skeleton) = skeleton {
            for (name, text) in &skeleton {
                let _ = util::write(&out, Path::new(name), text);
            }
            println!(
                "pl2pl ir: {} 件のルート → {}({fmt} の骨組み。本体は未移植で 501 を返します)",
                eps.len(),
                out.display()
            );
            return;
        }
        let (name, text) = match fmt.as_str() {
            "openapi" => ("openapi.json", ir::to_openapi(&eps)),
            "fastapi" => ("main.py", ir::to_fastapi(&eps)),
            _ => ("ir.json", ir::to_json(&eps)),
        };
        let _ = util::write(&out, Path::new(name), &text);
        println!(
            "pl2pl ir: {} 件のルート → {}/{}",
            eps.len(),
            out.display(),
            name
        );
        return;
    }
    if cmd == "basic-detok" {
        // 中間コードの BASIC(MSX は 0xFF で始まる)を文字の .bas へ。--format msx|fbasic(既定 msx)
        let fmt = a
            .iter()
            .position(|x| x == "--format")
            .and_then(|k| a.get(k + 1))
            .map(|s| s.as_str())
            .unwrap_or("msx");
        let mut n = 0;
        for (p, rel) in util::files(&input, &["bas", "BAS", "bin", "BIN"]) {
            let raw = std::fs::read(&p).unwrap_or_default();
            let t = if fmt == "fbasic" {
                wp::fbasic_detokenize(&raw)
            } else if fmt == "n88" {
                n88_tok::detokenize(&raw)
            } else {
                msx_tok::detokenize(&raw)
            };
            let r = rel.with_extension("txt.bas");
            match t {
                Some(t) if !out.join(&r).exists() => {
                    let _ = util::write(&out, &r, &t);
                    println!("  {}\t{} 行", r.display(), t.lines().count());
                    n += 1;
                }
                Some(_) => println!("  {}\t既にあるので上書きせず / exists", r.display()),
                None => println!("  {}\t中間コードではない / not tokenized", rel.display()),
            }
        }
        println!("pl2pl basic-detok: {n} ファイル → {}", out.display());
        return;
    }
    if cmd == "wp-extract" {
        // FAT12 のフロッピーイメージから全ファイルを取り出す(イメージには書き込まない)
        let mut img = std::fs::read(&input).unwrap_or_default();
        let ext = input
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "d88" || ext == "d77" || ext == "d98" {
            img = match wp::d88_to_raw(&img) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("pl2pl wp-extract: D88 を読めない / cannot read D88: {e}");
                    std::process::exit(1);
                }
            };
        }
        let fbasic = a.iter().any(|x| x == "--fbasic");
        let r = if fbasic {
            wp::extract_fbasic(&img, &out)
        } else {
            wp::extract_fat12(&img, &out)
        };
        match r {
            Ok(list) => {
                for l in &list {
                    println!("  {l}");
                }
                println!("pl2pl wp-extract: {} 件 → {}", list.len(), out.display());
            }
            Err(e) => {
                eprintln!("pl2pl wp-extract: 失敗 / failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if cmd == "wp-text" {
        // Shift_JIS の文書(ワープロの MS-DOS テキスト書き出しなど)を UTF-8 へ。元のファイルは変えない
        let mut n = 0;
        for (p, rel) in util::files(
            &input,
            &["txt", "TXT", "doc", "DOC", "rtf", "RTF", "docx", "DOCX"],
        ) {
            let raw = std::fs::read(&p).unwrap_or_default();
            let ext = rel
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            let (is_rtf, is_docx) = (ext == "rtf", ext == "docx");
            let (t, bad) = if is_rtf {
                (wp::from_rtf(&String::from_utf8_lossy(&raw)), 0)
            } else if is_docx {
                match wp::from_docx(&raw) {
                    Some(t) => (t, 0),
                    None => {
                        println!("  {}\tdocx を読めず / unreadable docx", rel.display());
                        continue;
                    }
                }
            } else {
                wp::sjis_to_utf8(&raw)
            };
            let rel = if is_rtf || is_docx {
                rel.with_extension("txt")
            } else {
                rel
            };
            if out.join(&rel).exists() {
                println!("  {}\t既にあるので上書きせず / exists", rel.display());
                continue;
            }
            let rtf = a.iter().any(|x| x == "--rtf");
            if rtf {
                let r = rel.with_extension("rtf");
                if out.join(&r).exists() {
                    println!("  {}\t既にあるので上書きせず / exists", r.display());
                    continue;
                }
                let _ = util::write(&out, &r, &wp::to_rtf(&t));
            } else if a.iter().any(|x| x == "--docx") {
                let r = out.join(rel.with_extension("docx"));
                if r.exists() {
                    println!("  {}\t既にあるので上書きせず / exists", r.display());
                    continue;
                }
                if let Some(d) = r.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(&r, wp::to_docx(&t));
            } else {
                let _ = util::write(&out, &rel, &t);
            }
            {
                let g = wp::gaiji_codes(&t);
                if !g.is_empty() {
                    println!(
                        "  {}\t外字(私用領域に保持) / gaiji kept in PUA: {}",
                        rel.display(),
                        g.iter()
                            .map(|(u, s)| format!("U+{u:04X}=SJIS {s:04X}"))
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
            }
            println!(
                "  {}\t{} 文字{}",
                rel.display(),
                t.chars().count(),
                if bad > 0 {
                    format!("\t注記したバイト {bad} 個(〔SJIS:..〕) / {bad} annotated")
                } else {
                    String::new()
                }
            );
            n += 1;
        }
        println!("pl2pl wp-text: {n} ファイル → {}", out.display());
        return;
    }
    if cmd == "wp-backup" {
        // ワープロ文書のバックアップ: 元には書き込まず、複製+SHA-256+形式推定+検査
        match wp::backup(&input, &out) {
            Ok((ok, skip, notes)) => {
                for n in &notes {
                    println!("  {n}");
                }
                println!("pl2pl wp-backup: {ok} ファイル複製・検査一致、{skip} 件は上書きせず → {}/WP-MANIFEST.tsv", out.display());
                if notes.iter().any(|n| n.contains("MISMATCH")) {
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("pl2pl wp-backup: 失敗 / failed: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let mut rep: Vec<String> = vec![];
    if cmd == "php" {
        let t = arg(&a, "--target").unwrap_or_else(|| "fastapi".into());
        let files: Vec<(String, String)> = util::files(&input, &["php"])
            .into_iter()
            .map(|(p, rel)| (rel.to_string_lossy().replace('\\', "/"), util::read(&p)))
            .collect();
        for (n, c) in php::generate(&files, &t, &mut rep) {
            let _ = util::write(&out, Path::new(&n), &c);
        }
        if a.iter().any(|x| x == "--explain") {
            let url = arg(&a, "--url").unwrap_or_else(|| "http://127.0.0.1:4600".into());
            match llm::ensure_running(&url) {
                Ok(()) => {
                    rep = llm::explain_todos(
                        &url,
                        &rep,
                        arg(&a, "--explain-max")
                            .and_then(|x| x.parse().ok())
                            .unwrap_or(3),
                    )
                }
                Err(e) => eprintln!("--explain: {e}(説明なしで続けます)"),
            }
        }
        let _ = util::write_report(&out, "php", &rep);
        let _ = knowledge::append(&out, "php");
        println!(
            "pl2pl php: {} ファイル処理、レポート {} 項目 → {}",
            files.len(),
            rep.len(),
            out.display()
        );
        return;
    }
    let n = match cmd {
        "cobol" => run(
            &input,
            &out,
            &["cbl", "cob", "cobol", "cpy", "jcl"],
            &mut rep,
            cobol::convert,
        ),
        "c2rust" => {
            let n = run(
                &input,
                &out,
                &["c", "cpp", "cc", "cxx"],
                &mut rep,
                c2rust::convert,
            );
            write_hardening(&out);
            let u: usize = util::files(&out, &["rs"])
                .iter()
                .map(|(p, _)| util::read(p).matches("unsafe").count())
                .sum();
            rep.push(if u == 0 {
                "unsafe: 0 件(forbid(unsafe_code) を付けられます)".to_string()
            } else {
                format!("unsafe: {u} 件(生ポインター等。仕様どおり人が確認し、減らしてください)")
            });
            n
        }
        "f2c" => run(
            &input,
            &out,
            &["f90", "f95", "f03", "f08", "f", "for"],
            &mut rep,
            f2c::convert,
        ),
        "c2f" => run(&input, &out, &["c"], &mut rep, mini::c2f),
        "c2cpp" => run(&input, &out, &["c", "h"], &mut rep, cxx::c2cpp),
        "cpp2c" => run(&input, &out, &["cpp", "cc", "cxx"], &mut rep, cxx::cpp2c),
        "rust2c" => run(&input, &out, &["rs"], &mut rep, mini::rust2c),
        "rust2f" => run(&input, &out, &["rs"], &mut rep, mini::rust2f),
        "c2go" => run(&input, &out, &["c"], &mut rep, emit_go::c2go),
        "rust2go" => run(&input, &out, &["rs"], &mut rep, emit_go::rust2go),
        "c2py" => run(&input, &out, &["c"], &mut rep, emit_py::c2py),
        "rust2py" => run(&input, &out, &["rs"], &mut rep, emit_py::rust2py),
        "rust2mojo" => run(&input, &out, &["rs"], &mut rep, emit_py::rust2mojo),
        "vba2py" => {
            let n = run(
                &input,
                &out,
                &["bas", "BAS", "cls", "vba"],
                &mut rep,
                vba::convert,
            );
            if n > 0 {
                let _ = util::write(&out, Path::new("vbart.py"), vba::RUNTIME);
            }
            n
        }
        "basic2rust" => {
            let d = arg(&a, "--dialect").unwrap_or_else(|| "n88".into());
            run(&input, &out, &["bas", "BAS", "n88"], &mut rep, |s, n, r| {
                basic2rust::convert_dialect(s, n, r, &d)
            })
        }
        "f2rust" => run(
            &input,
            &out,
            &["f90", "f95", "f03", "f08", "f", "for"],
            &mut rep,
            f2rust::convert,
        ),
        "cport" => run(&input, &out, &["c", "h"], &mut rep, cport::convert),
        "kokkos" => run(
            &input,
            &out,
            &["cc", "cpp", "cxx", "hpp"],
            &mut rep,
            kokkos::convert,
        ),
        "py2rust" => run(&input, &out, &["py"], &mut rep, py2rust::convert),
        "go2rust" => run(&input, &out, &["go"], &mut rep, go2rust::convert),
        "cs2rust" => run(&input, &out, &["cs"], &mut rep, cs2rust::convert),
        "fs2rust" => run(&input, &out, &["fs", "fsx"], &mut rep, fs2rust::convert),
        "vcpp2rust" => run(&input, &out, &["cpp", "cc", "cxx"], &mut rep, vcpp::convert),
        "js2rust" => run(&input, &out, &["js"], &mut rep, js2rust::convert),
        "pyai" => run(&input, &out, &["py"], &mut rep, pyai::convert),
        "pyhpc" => {
            let mpi = a.iter().any(|x| x == "--mpi");
            run(&input, &out, &["py"], &mut rep, |s, n, r| {
                pyhpc::convert(s, n, r, mpi)
            })
        }
        "gpu" => {
            let t = arg(&a, "--target").unwrap_or_else(|| "open-cuda".into());
            run(
                &input,
                &out,
                &["c", "cc", "cpp", "cxx"],
                &mut rep,
                |s, n, r| gpu::convert(s, n, r, &t),
            )
        }
        "omp" => run(
            &input,
            &out,
            &["c", "cc", "cpp", "cxx", "h", "hpp"],
            &mut rep,
            omp::convert,
        ),
        _ => {
            println!("{USAGE}");
            std::process::exit(2);
        }
    };
    if cmd == "cport" {
        let _ = util::write(&out, Path::new("pl2pl_compat.h"), cport::COMPAT_H);
    }
    if cmd == "pyhpc" && a.iter().any(|x| x == "--mpi") {
        let _ = util::write(&out, Path::new("mpi_scaffold.py"), pyhpc::MPI_SCAFFOLD);
    }
    if cmd == "cobol" {
        let os = arg(&a, "--os").unwrap_or_else(|| "linux".into());
        let dialect = arg(&a, "--dialect").unwrap_or_else(|| "ibm".into());
        if !cobol::OSES.contains(&os.as_str()) || !cobol::DIALECTS.contains(&dialect.as_str()) {
            eprintln!(
                "pl2pl cobol: --os は {} 、--dialect は {} から選んでください",
                cobol::OSES.join("|"),
                cobol::DIALECTS.join("|")
            );
            std::process::exit(2);
        }
        let (bn, bc) = cobol::build_script(&os, &dialect);
        let _ = util::write(&out, Path::new(&bn), &bc);
    }
    let _ = util::write_report(&out, cmd, &rep);
    let _ = knowledge::append(&out, cmd);
    println!(
        "pl2pl {cmd}: {n} ファイル処理、レポート {} 項目 → {}",
        rep.len(),
        out.display()
    );
}

fn run<F: FnMut(&str, &str, &mut Vec<String>) -> Vec<(String, String)>>(
    input: &Path,
    out: &Path,
    exts: &[&str],
    rep: &mut Vec<String>,
    mut f: F,
) -> usize {
    let fs = util::files(input, exts);
    for (p, rel) in &fs {
        let src = util::read(p);
        let name = rel.to_string_lossy().replace('\\', "/");
        for (rn, content) in f(&src, &name, rep) {
            // rn が空なら元の相対パス、そうでなければ同じディレクトリ内の別名
            let target = if rn.is_empty() {
                rel.clone()
            } else {
                rel.parent()
                    .map(|d| d.join(&rn))
                    .unwrap_or_else(|| PathBuf::from(&rn))
            };
            if let Err(e) = util::write(out, &target, &content) {
                eprintln!("pl2pl: 書き出せません {}: {e}", target.display());
            }
        }
    }
    fs.len()
}

/// 変換後の Rust に添える、セキュリティ・速度の雛形(仕様: README「変換後のコードは高セキュリティ・高速」)。
fn write_hardening(out: &Path) {
    let files: [(&str, &str); 4] = [
        ("hardening/Cargo-release-profile.toml", "# Cargo.toml の末尾へ貼り付ける(高速・小さく・パニックで止まる)\n[profile.release]\nopt-level = 3\nlto = true\ncodegen-units = 1\npanic = \"abort\"\noverflow-checks = true\n\n# unsafe を含まない出力なら lib.rs / main.rs の先頭に #![forbid(unsafe_code)] を付ける\n# (生ポインターを使う出力は付けられない: PL2PL-REPORT.md の unsafe 件数を減らしてから)\n"),
        ("hardening/MAINTAINING.md", "# 保守しやすさの約束 / Maintainability\n\n- 変換前の関数・変数の名前を保つ(対応表は PL2PL-REPORT.md)。\n- 各関数に「何をするか・元のどこか」のコメントを付ける。複雑な所には理由のコメントを付ける。\n- 1 関数 1 役割、長い関数は分ける。TODO(<変換器>) は理由つきで残す。\n- cargo fmt と cargo clippy -- -D warnings を通す。元の出力と一致するテストを付ける。\n- 元のソースの行番号をコメントで残し、再開発のとき差分を追える。\n"),
        ("hardening/deny.toml", "# cargo deny check で脆弱性・ライセンス・重複版を検査\n[advisories]\nyanked = \"deny\"\n\n[bans]\nmultiple-versions = \"warn\"\n\n[sources]\nunknown-registry = \"deny\"\nunknown-git = \"deny\"\n"),
        ("hardening/audit.yml", "# .github/workflows/audit.yml へ置く: 毎週と依存変更時に脆弱性を検査\nname: audit\non:\n  schedule:\n    - cron: '0 3 * * 1'\n  push:\n    paths: ['Cargo.lock', 'Cargo.toml']\njobs:\n  audit:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: cargo install cargo-audit --locked && cargo audit\n"),
    ];
    for (rel, c) in files {
        let _ = util::write(out, Path::new(rel), c);
    }
}
