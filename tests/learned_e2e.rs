//! 覚えた規則(knowledge/rules.json)が変換器に効くこと。
use std::process::Command;

#[test]
fn learned_rules_are_used_by_the_converter() {
    let dir = std::env::temp_dir().join(format!("pl2pl-learned-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() {\n    let n: i64 = 7;\n    println!(\"{} {}\", n.count_ones(), n.trailing_zeros());\n}\n",
    )
    .unwrap();
    let out = dir.join("out");
    let status = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(["rust2py"])
        .arg(dir.join("src"))
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success());
    let py = std::fs::read_to_string(out.join("main.py")).unwrap();
    assert!(!py.contains("NotImplementedError"), "{py}");
}

/// 行単位の変換が main を丸ごと落とすときは、TODO(例外)として残し、黙って消さない。
#[test]
fn unsupported_statement_does_not_empty_main() {
    let d = std::env::temp_dir().join(format!("pl2pl_empty_main_{}", std::process::id()));
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::write(
        d.join("src/main.rs"),
        "fn main(){ let mut n=10u64; while let Some(m)=n.checked_sub(3){ n=m; } println!(\"{n}\"); }",
    )
    .unwrap();
    let ok = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg("rust2py")
        .arg(d.join("src"))
        .arg("--out")
        .arg(d.join("py"))
        .status()
        .unwrap();
    assert!(ok.success());
    let py = std::fs::read_to_string(d.join("py/main.py")).unwrap();
    assert!(py.contains("raise NotImplementedError"), "{py}");
}
