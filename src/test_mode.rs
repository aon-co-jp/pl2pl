//! Offline regression checks. No network, compilers or execution of user programs.
use crate::portable::translate;
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

include!("portable_checks.rs");
pub fn run(args: &[String]) -> Result<(), String> {
    let default_dir = || {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("pl2pl")
            .join("TEST")
    };
    let root = match args {
        [] => default_dir(),
        [flag] if flag == "--interactive" => default_dir(),
        [flag, path] if flag == "--out" => PathBuf::from(path),
        _ => return Err("pl2pl test [--out DIR]".into()),
    };
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let file = root.join(format!("test-{stamp}.json"));
    let mut rows = vec![];
    let mut passed = 0;
    println!("pl2pl TEST | Offline code generation / オフライン変換検査");
    #[cfg(pl2pl_rmojo)]
    let jobs = crate::self_rmojo::test_plan()?;
    #[cfg(not(pl2pl_rmojo))]
    let jobs: Vec<(String, String)> = ["cobol", "c", "cpp", "fortran", "pascal", "php", "perl"]
        .into_iter()
        .flat_map(|l| {
            ["spring", "spring-boot", "fastapi", "axum", "poem"].map(|t| (l.into(), t.into()))
        })
        .collect();
    for (lang, target) in &jobs {
        let result = check(lang, target);
        if result.is_ok() {
            passed += 1
        }
        println!(
            "{}  {lang} -> {target}",
            if result.is_ok() { "PASS" } else { "FAIL" }
        );
        rows.push(json!({"from":lang,"to":target,"passed":result.is_ok(),"error":result.err()}));
    }
    let bounds = ["x = 999999999\nx += 1\n", "x = 0\nx -= 999999999\nx -= 1\n"]
        .iter()
        .all(|s| translate("python", "spring", s).is_err());
    let report = json!({"scope":"offline source roundtrip, ordered output statements and framework binding","compiled":false,"executed":false,"passed":passed,"total":rows.len(),"overflow_rejected":bounds,"results":rows});
    let writer = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(writer, &report).map_err(|e| e.to_string())?;
    println!(
        "{passed}/35 | overflow rejected: {bounds}\nReport / 結果: {}",
        file.display()
    );
    if passed != 35 || !bounds {
        return Err("TEST failed / 検査失敗".into());
    }
    Ok(())
}
#[test]
fn offline_matrix() {
    for lang in ["cobol", "c", "cpp", "fortran", "pascal", "php", "perl"] {
        for target in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
            check(lang, target).unwrap()
        }
    }
}
