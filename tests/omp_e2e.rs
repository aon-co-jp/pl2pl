//! OpenMP 変換の通し試験(`tests/ci.sh` の omp 部分の Rust 版)。
//! `pl2pl omp` の出力を gcc -fopenmp で作り、元の C と同じ出力になるかを比べる。gcc が無ければ「未確認」で飛ばす。
use std::path::PathBuf;
use std::process::Command;

#[test]
fn omp_same_result_as_serial() {
    if Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        eprintln!("未確認: gcc が無いので omp の通し試験を飛ばす");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("omp-e2e-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let ext = if cfg!(windows) { ".exe" } else { "" };
    let out = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(["omp"])
        .arg(root.join("tests/samples/hpc"))
        .arg("--out")
        .arg(tmp.join("o"))
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = tmp.join(format!("s{ext}"));
    let p = tmp.join(format!("p{ext}"));
    let g1 = Command::new("gcc")
        .args(["-O2", "-o"])
        .arg(&s)
        .arg(root.join("tests/samples/hpc/vec.c"))
        .output()
        .unwrap();
    assert!(
        g1.status.success(),
        "{}",
        String::from_utf8_lossy(&g1.stderr)
    );
    let g2 = Command::new("gcc")
        .args(["-O2", "-fopenmp", "-o"])
        .arg(&p)
        .arg(tmp.join("o/vec.c"))
        .output()
        .unwrap();
    if !g2.status.success() {
        eprintln!("未確認: -fopenmp でビルドできない");
        return;
    }
    let a = Command::new(&s).output().unwrap().stdout;
    let b = Command::new(&p)
        .env("OMP_NUM_THREADS", "4")
        .output()
        .unwrap()
        .stdout;
    let _ = std::fs::remove_dir_all(&tmp);
    assert_eq!(a, b, "OpenMP 版の出力が元と違う");
}
