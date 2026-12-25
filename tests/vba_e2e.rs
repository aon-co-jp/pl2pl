//! 書き出した VBA を Python へ変換して実行し、VBA の規則から求めた出力と比べる(Office は使わない)。
use std::process::Command;

const EXPECTED: &str = "total=55\nfact=120\n25\n3 -1 3.5 3\nMID 3 bcd\nok\n1:AL\n2:BO\n4 6 2 3 4\n";

#[test]
fn vba_sample_runs() {
    let python = ["python3", "python"].into_iter().find(|p| {
        Command::new(p)
            .args(["-c", "pass"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    });
    let Some(python) = python else {
        eprintln!("未確認: python が無いので VBA の通し試験を飛ばす");
        return;
    };
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples/vba");
    let out = std::env::temp_dir().join(format!("vba-e2e-{}", std::process::id()));
    let made = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg("vba2py")
        .arg(&src)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("pl2pl");
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let run = Command::new(python)
        .arg("main.py")
        .current_dir(&out)
        .env("PYTHONIOENCODING", "utf-8")
        .output()
        .expect("python");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
        EXPECTED
    );
}
