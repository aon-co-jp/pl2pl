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

#[test]
fn saturating_ops_stop_at_the_type_limits() {
    let dir = std::env::temp_dir().join(format!("pl2pl-sat-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("s.rs"),
        "fn main() {\n    let c: i64 = -5;\n    let u: u32 = 3;\n    println!(\"{} {} {}\", c.saturating_sub(1), u.saturating_sub(9), u.is_power_of_two());\n}\n",
    )
    .unwrap();
    let out = dir.join("out");
    let ok = std::process::Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(["rust2py"])
        .arg(dir.join("s.rs"))
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(ok.success());
    let py = std::process::Command::new("python3").arg(out.join("s.py")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&py.stdout).trim(), "-6 0 false");
}

#[test]
fn checked_and_wrapping_ops_follow_the_declared_type() {
    let dir = std::env::temp_dir().join(format!("pl2pl-chk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("s.rs"),
        "fn main() {\n    let a: u32 = 7;\n    let b: u32 = 10;\n    let c: i64 = -5;\n    println!(\"{:?} {:?}\", a.checked_sub(b), b.checked_mul(a));\n    println!(\"{} {} {}\", a.wrapping_sub(b), c.unsigned_abs(), c.is_positive());\n}\n",
    )
    .unwrap();
    let out = dir.join("out");
    let ok = std::process::Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(["rust2py"])
        .arg(dir.join("s.rs"))
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(ok.success());
    let py = std::process::Command::new("python3").arg(out.join("s.py")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&py.stdout).trim(), "None Some(70)\n4294967293 5 false");
}

#[test]
fn debug_output_of_structs_matches_rust() {
    let dir = std::env::temp_dir().join(format!("pl2pl-dbg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = "#[derive(Debug)]\nstruct P { x: i64, name: String }\n#[derive(Debug)]\nenum K { On, Off }\nfn main() {\n    let v = vec![P { x: 1, name: String::from(\"a\") }];\n    println!(\"{:?}\", v);\n    println!(\"{:?} {:?}\", K::On, vec![K::Off]);\n}\n";
    std::fs::write(dir.join("s.rs"), src).unwrap();
    let out = dir.join("out");
    let ok = std::process::Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(["rust2py"])
        .arg(dir.join("s.rs"))
        .arg("--out")
        .arg(&out)
        .status()
        .unwrap();
    assert!(ok.success());
    let py = std::process::Command::new("python3").arg(out.join("s.py")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&py.stdout).trim(), "[P { x: 1, name: \"a\" }]\nOn [Off]");
}
