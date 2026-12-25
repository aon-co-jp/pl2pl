//! C#(.NET)・F#(.NET)・VC++ の通し試験: 元を `pl2pl net-run`(dotnet / g++)で動かした出力と、
//! cs2rust・fs2rust・vcpp2rust の出力を rustc でビルドして動かした出力を比べる(改行コードは除く)。
//! dotnet・g++・rustc が無い環境では「未確認」と表示して飛ばす。
use std::path::{Path, PathBuf};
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

fn norm(b: &[u8]) -> String {
    String::from_utf8_lossy(b).replace("\r\n", "\n")
}

fn pl2pl(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .args(args)
        .output()
        .unwrap()
}

fn check(sub: &str, src: &Path, t: &Path) {
    let name = src.file_stem().unwrap().to_string_lossy().to_string();
    let orig = pl2pl(&[
        "net-run".as_ref(),
        src.as_os_str(),
        "--work".as_ref(),
        t.join(format!("{name}-orig")).as_os_str(),
    ]);
    assert!(
        orig.status.success(),
        "net-run {name} NG: {}",
        String::from_utf8_lossy(&orig.stderr)
    );
    let out = t.join(format!("{name}-rs"));
    let c = pl2pl(&[
        sub.as_ref(),
        src.as_os_str(),
        "--out".as_ref(),
        out.as_os_str(),
    ]);
    assert!(c.status.success(), "pl2pl {sub} NG");
    let rs = out.join(format!("{name}.rs"));
    let exe = t.join(format!("{name}-rs.exe"));
    let b = Command::new("rustc")
        .args(["--edition", "2021", "-o"])
        .arg(&exe)
        .arg(&rs)
        .output()
        .unwrap();
    assert!(
        b.status.success(),
        "rustc {name} NG: {}",
        String::from_utf8_lossy(&b.stderr)
    );
    let r = Command::new(&exe).output().unwrap();
    assert_eq!(
        norm(&orig.stdout),
        norm(&r.stdout),
        "出力が違う / output differs: {name}"
    );
    assert!(!orig.stdout.is_empty(), "出力が空 / empty output: {name}");
}

fn samples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/net")
}

fn tmp(tag: &str) -> PathBuf {
    let t = std::env::temp_dir().join(format!("net-e2e-{tag}-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&t);
    t
}

#[test]
fn csharp_and_fsharp_match_dotnet() {
    if !have("dotnet", "--version") || !have("rustc", "--version") {
        eprintln!("未確認 / unverified: dotnet か rustc が無いので C#/F# の通し試験を飛ばす");
        return;
    }
    let t = tmp("dotnet");
    check("cs2rust", &samples().join("hello.cs"), &t);
    check("cs2rust", &samples().join("linq.cs"), &t);
    check("cs2rust", &samples().join("linqty.cs"), &t);
    check("fs2rust", &samples().join("hello.fs"), &t);
    check("fs2rust", &samples().join("pipe.fs"), &t);
    check("fs2rust", &samples().join("match.fs"), &t);
    check("fs2rust", &samples().join("list.fs"), &t);
    check("fs2rust", &samples().join("record.fs"), &t);
    check("fs2rust", &samples().join("union.fs"), &t);
    check("fs2rust", &samples().join("listfn.fs"), &t);
    check("fs2rust", &samples().join("fold.fs"), &t);
    check("fs2rust", &samples().join("option.fs"), &t);
    check("fs2rust", &samples().join("optmap.fs"), &t);
    check("fs2rust", &samples().join("arms.fs"), &t);
    check("fs2rust", &samples().join("nested.fs"), &t);
    check("fs2rust", &samples().join("optbind.fs"), &t);
    check("fs2rust", &samples().join("foldml.fs"), &t);
    check("fs2rust", &samples().join("unionret.fs"), &t);
    check("fs2rust", &samples().join("strsplit.fs"), &t);
    check("fs2rust", &samples().join("sortby.fs"), &t);
}

#[test]
fn vcpp_matches_gpp() {
    if !have("g++", "--version") || !have("rustc", "--version") {
        eprintln!("未確認 / unverified: g++ か rustc が無いので VC++ の通し試験を飛ばす");
        return;
    }
    let t = tmp("vcpp");
    check("vcpp2rust", &samples().join("hello_vc.cpp"), &t);
    check("vcpp2rust", &samples().join("wide_vc.cpp"), &t);
    check("vcpp2rust", &samples().join("wide_jp_vc.cpp"), &t);
    check("vcpp2rust", &samples().join("wlen_vc.cpp"), &t);
    check("vcpp2rust", &samples().join("wstring_vc.cpp"), &t);
}
