//! コマンドライン引数を使う C を Python・Go へ変換し、gcc の出力と比べる。
//! ツールが無いものは「未確認」と表示して飛ばす。
use std::process::{Command, Stdio};

fn have(t: &str, a: &str) -> bool {
    Command::new(t)
        .arg(a)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn stdout(mut c: Command) -> String {
    let o = c.output().expect("run");
    assert!(
        o.status.success(),
        "{c:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn args_outputs_match() {
    if !have("gcc", "--version") {
        eprintln!("未確認: gcc が無いので引数の通し試験を飛ばす");
        return;
    }
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples/xlang/args.c");
    let t = std::env::temp_dir().join(format!("args-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&t).unwrap();
    let exe = t.join("a");
    stdout({
        let mut c = Command::new("gcc");
        c.arg("-fsigned-char");
        c.arg("-o").arg(&exe).arg(&src);
        c
    });
    for sub in ["c2py", "c2go"] {
        let mut c = Command::new(env!("CARGO_BIN_EXE_pl2pl"));
        c.arg(sub).arg(&src).arg("--out").arg(t.join(sub));
        stdout(c);
    }
    let cases: [&[&str]; 4] = [
        &[],
        &["5"],
        &["3.75", "-2", "x", "-v"],
        &["12abc", " 7", "+4"],
    ];
    for args in cases {
        let mut c = Command::new(&exe);
        c.args(args);
        let want = stdout(c);
        if have("python3", "--version") {
            let mut c = Command::new("python3");
            c.arg(t.join("c2py/args.py")).args(args);
            assert_eq!(stdout(c), want, "c2py {args:?}");
        }
        if have("go", "version") {
            let mut c = Command::new("go");
            c.arg("run").arg(t.join("c2go/args.go")).args(args);
            assert_eq!(stdout(c), want, "c2go {args:?}");
        }
    }
}
