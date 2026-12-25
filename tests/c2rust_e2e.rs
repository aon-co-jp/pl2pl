//! c2rust の通し試験(シェル `tests/c2rust-check.sh` の Rust 版)。
//! 各 `tests/samples/c2rust/*.c` を gcc と、`pl2pl c2rust` の出力を rustc でビルドして実行し、標準出力を比べる。
//! gcc か rustc が無い環境では、その旨を表示して成功扱いにする(未確認)。
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn run_with_input(exe: &Path, input: Option<&Path>) -> Vec<u8> {
    let stdin = match input {
        Some(p) => Stdio::from(std::fs::File::open(p).unwrap()),
        None => Stdio::null(),
    };
    Command::new(exe).stdin(stdin).output().expect("run").stdout
}

#[test]
fn c2rust_matches_gcc() {
    if !have("gcc") || !have("rustc") {
        eprintln!("未確認: gcc か rustc が無いので c2rust の通し試験を飛ばす");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let samples = root.join("tests/samples/c2rust");
    let tmp = std::env::temp_dir().join(format!("c2rust-e2e-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&samples)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == "c").unwrap_or(false))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    let exe_ext = if cfg!(windows) { ".exe" } else { "" };
    let mut bad: Vec<String> = Vec::new();
    for f in &files {
        let n = f.file_stem().unwrap().to_string_lossy().to_string();
        let d = tmp.join(&n);
        let _ = std::fs::create_dir_all(&d);
        let cexe = d.join(format!("c{exe_ext}"));
        let g = Command::new("gcc")
            .arg("-o")
            .arg(&cexe)
            .arg(f)
            .arg("-lm")
            .output()
            .unwrap();
        if !g.status.success() {
            bad.push(format!(
                "gcc NG {n}: {}",
                String::from_utf8_lossy(&g.stderr)
            ));
            continue;
        }
        let rsdir = d.join("rs");
        let c = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
            .arg("c2rust")
            .arg(f)
            .arg("--out")
            .arg(&rsdir)
            .output()
            .unwrap();
        if !c.status.success() {
            bad.push(format!("pl2pl NG {n}"));
            continue;
        }
        let rs = std::fs::read_dir(&rsdir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|x| x == "rs").unwrap_or(false))
            .min();
        let Some(rs) = rs else {
            bad.push(format!("no .rs {n}"));
            continue;
        };
        let rexe = d.join(format!("r{exe_ext}"));
        let r = Command::new("rustc")
            .arg("-o")
            .arg(&rexe)
            .arg(&rs)
            .output()
            .unwrap();
        if !r.status.success() {
            let e = String::from_utf8_lossy(&r.stderr);
            bad.push(format!(
                "rustc NG {n}: {}",
                e.lines().take(8).collect::<Vec<_>>().join(" | ")
            ));
            continue;
        }
        let inp = f.with_extension("in");
        let inp = inp.exists().then_some(inp);
        let a = run_with_input(&cexe, inp.as_deref());
        let b = run_with_input(&rexe, inp.as_deref());
        if a != b {
            bad.push(format!("DIFF {n}"));
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(bad.is_empty(), "c2rust 通し試験の失敗:\n{}", bad.join("\n"));
}
