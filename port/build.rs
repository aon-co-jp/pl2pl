use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=page.mojo");
    println!("cargo:rerun-if-env-changed=PL2PL_ENGINE");
    let engine = env::var("PL2PL_ENGINE").unwrap_or_else(|_| "embedded".into());
    let data = if engine == "embedded" {
        use rmojo::Value::{Int, Str};
        let (code, _) = include_str!("page.mojo").split_once("def main()").unwrap();
        let program = rmojo::compile_source(&rmojo::mojo_syntax::to_python(code).unwrap()).unwrap();
        (0..5)
            .map(|i| {
                match program
                    .call("convert", &[Str("TAG".into()), Str("@@".into()), Int(i)])
                    .unwrap()
                {
                    Str(text) => text,
                    _ => panic!("invalid template"),
                }
            })
            .collect::<Vec<_>>()
            .join("\n---\n")
    } else {
        assert!(matches!(engine.as_str(), "mojo" | "rmojo"));
        let out = Command::new(engine)
            .args(["run", "page.mojo"])
            .env("RMOJO_NO_UPDATE", "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n")
    };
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
