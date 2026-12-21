use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=page.mojo");
    println!("cargo:rerun-if-env-changed=PL2PL_ENGINE");
    let engine = env::var("PL2PL_ENGINE").unwrap_or_else(|_| "rmojo".into());
    assert!(matches!(engine.as_str(), "mojo" | "rmojo"));
    let out = Command::new(&engine)
        .args(["run", "page.mojo"])
        .env("RMOJO_NO_UPDATE", "1")
        .output()
        .expect("Install the selected Mojo runtime");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let data = String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n");
    let parts: Vec<_> = data.trim_end().split("\n---\n").collect();
    assert_eq!(parts.len(), 5);
    for p in &parts {
        assert!(p.contains("TAG") && p.matches("@@").count() == 1 && !p.contains("TODO"));
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("templates.rs"),
        format!("{parts:?}"),
    )
    .unwrap();
}
