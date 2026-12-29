//! `@hasstack … @endif` が対になった Jinja になること(以前は endif だけが残った)。
use std::process::Command;

#[test]
fn hasstack_becomes_a_matched_if() {
    let dir = std::env::temp_dir().join(format!("pl2pl-hasstack-{}", std::process::id()));
    let views = dir.join("resources/views");
    std::fs::create_dir_all(&views).unwrap();
    std::fs::create_dir_all(dir.join("routes")).unwrap();
    std::fs::write(views.join("t.blade.php"), "@hasstack('s') x @endif\n").unwrap();
    std::fs::write(dir.join("routes/web.php"), "<?php\nRoute::get('/', function () { return view('t'); });\n").unwrap();
    std::fs::write(dir.join("composer.json"), r#"{"require":{"laravel/framework":"^11"}}"#).unwrap();
    let out = dir.join("out");
    let status = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg("php")
        .arg(&dir)
        .arg("--out")
        .arg(&out)
        .args(["--target", "fastapi"])
        .status()
        .unwrap();
    assert!(status.success());
    let html = std::fs::read_to_string(out.join("templates/t.html")).unwrap();
    assert!(html.contains("{% if self.stack_s is defined"), "{html}");
    assert!(!html.contains("@hasstack"), "{html}");
}
