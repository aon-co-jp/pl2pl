//! cport の通し試験(`tests/ci.sh` の cport 部分の Rust 版)。
//! `pl2pl cport` の出力 `legacy.c` を gcc -Wall でビルドして実行し、正常終了することを確かめる。gcc が無ければ「未確認」で飛ばす。
use std::path::PathBuf;
use std::process::Command;

#[test]
fn cport_output_builds_and_runs() {
    if Command::new("gcc")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        eprintln!("未確認: gcc が無いので cport の通し試験を飛ばす");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("cport-e2e-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let o = tmp.join("o");
    let c = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg("cport")
        .arg(root.join("tests/samples/cport"))
        .arg("--out")
        .arg(&o)
        .output()
        .unwrap();
    assert!(c.status.success());
    let exe = tmp.join(if cfg!(windows) {
        "legacy.exe"
    } else {
        "legacy"
    });
    let g = Command::new("gcc")
        .arg("-Wall")
        .arg("-o")
        .arg(&exe)
        .arg(o.join("legacy.c"))
        .arg("-I")
        .arg(&o)
        .output()
        .unwrap();
    assert!(g.status.success(), "{}", String::from_utf8_lossy(&g.stderr));
    let r = Command::new(&exe).output().unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(r.status.success(), "cport の出力の実行が失敗");
}
