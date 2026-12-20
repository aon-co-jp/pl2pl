//! Offline regression checks. No network, compilers or execution of user programs.
use crate::portable::translate;
use serde_json::json;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

fn check(lang: &str, target: &str) -> Result<(), String> {
    let reference = "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n";
    let source = translate("python", lang, reference)?;
    if translate(lang, "python", &source)? != reference {
        return Err("source round trip failed".into());
    }
    let code = translate(lang, target, &source)?;
    let (integration, ops) = match target {
        "spring" => (
            "AnnotationConfigApplicationContext",
            [
                "int x = 5;",
                "x += 37;",
                "values.add(x);",
                "x -= 50;",
                "values.add(x);",
            ],
        ),
        "spring-boot" => (
            "SpringApplication",
            [
                "int x = 5;",
                "x += 37;",
                "values.add(x);",
                "x -= 50;",
                "values.add(x);",
            ],
        ),
        "fastapi" => (
            "app.state.calculate",
            [
                "x = 5",
                "x += 37",
                "values.append(x)",
                "x -= 50",
                "values.append(x)",
            ],
        ),
        "axum" | "poem" => (
            if target == "axum" {
                "axum::extract::State"
            } else {
                "poem::Route"
            },
            [
                "let mut x: i32 = 5;",
                "x += 37;",
                "values.push(x);",
                "x -= 50;",
                "values.push(x);",
            ],
        ),
        _ => return Err("invalid target".into()),
    };
    if !code.contains(integration) {
        return Err("missing framework binding".into());
    }
    let mut lines = code.lines().map(str::trim);
    for op in ops {
        if !lines.any(|l| l == op) {
            return Err(format!("missing or out of order: {op}"));
        }
    }
    if translate(lang, target, &format!("{source}\nUNSUPPORTED\n")).is_ok() {
        return Err("invalid input accepted".into());
    }
    Ok(())
}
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
    for lang in ["cobol", "c", "cpp", "fortran", "pascal", "php", "perl"] {
        for target in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
            let result = check(lang, target);
            if result.is_ok() {
                passed += 1
            }
            println!(
                "{}  {lang} -> {target}",
                if result.is_ok() { "PASS" } else { "FAIL" }
            );
            rows.push(
                json!({"from":lang,"to":target,"passed":result.is_ok(),"error":result.err()}),
            );
        }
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
