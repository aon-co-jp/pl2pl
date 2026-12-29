//! rust2py(構文木版): 変換した Python の出力が rustc の出力と一致することを確かめる。
use std::process::Command;

#[test]
fn rust2py_matches_rustc() {
    let python = ["python3", "python"]
        .into_iter()
        .find(|p| Command::new(p).arg("--version").output().is_ok_and(|o| o.status.success()));
    let Some(python) = python else {
        eprintln!("python が無いので省略");
        return;
    };
    let root = std::env::temp_dir().join(format!("pl2pl-rsast-{}", std::process::id()));
    for name in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "s", "t", "u"] {
        let dir = root.join(name);
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::copy(format!("tests/rust2py_ast/{name}.rs"), src.join("main.rs")).unwrap();
        let out = dir.join("py");
        assert!(Command::new(env!("CARGO_BIN_EXE_pl2pl"))
            .arg("rust2py")
            .arg(&src)
            .arg("--out")
            .arg(&out)
            .status()
            .unwrap()
            .success());
        let bin = dir.join("bin");
        assert!(Command::new("rustc")
            .args(["--edition", "2021", "-o"])
            .arg(&bin)
            .arg(src.join("main.rs"))
            .status()
            .unwrap()
            .success());
        let want = Command::new(&bin).output().unwrap().stdout;
        let got = Command::new(python)
            .env("PYTHONUTF8", "1")
            .arg(out.join("main.py"))
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&got.stdout).replace("\r\n", "\n"),
            String::from_utf8_lossy(&want),
            "{name}: {}",
            String::from_utf8_lossy(&got.stderr)
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}
