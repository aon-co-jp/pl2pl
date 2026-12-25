//! 言語間変換(c2cpp・cpp2c・rust2c、gfortran があれば c2f・rust2f・f2c)の通し試験。
//! シェル `tests/xlang-check.sh` の Rust 版。元と変換後を実際にビルド・実行し、標準出力を比べる。
//! ツールが無いものは「未確認」と表示して飛ばす。
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn have(t: &str) -> bool {
    Command::new(t)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn build(cc: &str, args: &[&str], src: &Path, exe: &Path) -> Result<(), String> {
    let o = Command::new(cc)
        .args(args)
        .arg("-o")
        .arg(exe)
        .arg(src)
        .output()
        .map_err(|e| e.to_string())?;
    if o.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{cc} NG {}: {}",
            src.display(),
            String::from_utf8_lossy(&o.stderr)
        ))
    }
}

fn run(exe: &Path) -> Vec<u8> {
    Command::new(exe).output().expect("run").stdout
}

fn convert(sub: &str, input: &Path, out: &Path) -> PathBuf {
    let s = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg(sub)
        .arg(input)
        .arg("--out")
        .arg(out)
        .output()
        .unwrap();
    assert!(s.status.success(), "pl2pl {sub} NG");
    out.to_path_buf()
}

fn first_with(dir: &Path, ext: &str) -> PathBuf {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map(|x| x == ext).unwrap_or(false))
        .min()
        .expect("出力ファイル")
}

#[test]
fn xlang_outputs_match() {
    if !have("gcc") || !have("g++") || !have("rustc") {
        eprintln!("未確認: gcc / g++ / rustc のどれかが無いので言語間変換の通し試験を飛ばす");
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let s = root.join("tests/samples/xlang");
    let t = std::env::temp_dir().join(format!("xlang-e2e-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&t);
    let mut bad: Vec<String> = vec![];
    let mut check =
        |name: &str, a: Result<Vec<u8>, String>, b: Result<Vec<u8>, String>| match (a, b) {
            (Ok(a), Ok(b)) if a == b => {}
            (Ok(_), Ok(_)) => bad.push(format!("不一致 {name}")),
            (Err(e), _) | (_, Err(e)) => bad.push(e),
        };
    let ok = |r: Result<(), String>, exe: &Path| r.map(|_| run(exe));
    // c1.c: gcc ↔ g++(c2cpp)
    let c1 = t.join("c1");
    let a = ok(
        build(
            "gcc",
            &["-std=c11", "-fsigned-char", "-Wall"],
            &s.join("c1.c"),
            &c1,
        ),
        &c1,
    );
    let d = convert("c2cpp", &s.join("c1.c"), &t.join("c2cpp"));
    let c1pp = t.join("c1pp");
    let b = ok(
        build("g++", &["-Wall"], &first_with(&d, "cpp"), &c1pp),
        &c1pp,
    );
    check("c2cpp", a.clone(), b);
    // cpp1.cpp: g++ ↔ gcc(cpp2c)
    let cp = t.join("cpp1");
    let a2 = ok(build("g++", &["-Wall"], &s.join("cpp1.cpp"), &cp), &cp);
    let d = convert("cpp2c", &s.join("cpp1.cpp"), &t.join("cpp2c"));
    let cpc = t.join("cpp1c");
    let b2 = ok(
        build(
            "gcc",
            &["-std=c11", "-fsigned-char", "-Wall"],
            &first_with(&d, "c"),
            &cpc,
        ),
        &cpc,
    );
    check("cpp2c", a2, b2);
    // r1.rs: rustc ↔ gcc(rust2c)
    let r1 = t.join("r1");
    let a3 = ok(build("rustc", &["-O"], &s.join("r1.rs"), &r1), &r1);
    let d = convert("rust2c", &s.join("r1.rs"), &t.join("rust2c"));
    let r1c = t.join("r1c");
    let b3 = ok(
        build(
            "gcc",
            &["-std=c11", "-fsigned-char", "-Wall"],
            &first_with(&d, "c"),
            &r1c,
        ),
        &r1c,
    );
    check("rust2c", a3.clone(), b3);
    // c2.c / r2.rs: break と continue
    let c2 = s.join("c2.c");
    let e = t.join("c2");
    let a4 = ok(
        build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c2, &e),
        &e,
    );
    let r2 = t.join("r2");
    let a5 = ok(build("rustc", &["-O"], &s.join("r2.rs"), &r2), &r2);
    let d = convert("rust2c", &s.join("r2.rs"), &t.join("rust2c-jump"));
    let e = t.join("r2c");
    check(
        "rust2c jump",
        a5.clone(),
        ok(
            build(
                "gcc",
                &["-std=c11", "-fsigned-char", "-Wall"],
                &first_with(&d, "c"),
                &e,
            ),
            &e,
        ),
    );
    // python3 があるときだけ
    if have("python3") {
        let py_run = |p: PathBuf| {
            let o = Command::new("python3")
                .arg(&p)
                .output()
                .map_err(|e| e.to_string())?;
            if o.status.success() {
                Ok(o.stdout)
            } else {
                Err(format!(
                    "python3 NG {}: {}",
                    p.display(),
                    String::from_utf8_lossy(&o.stderr)
                ))
            }
        };
        let fnc = root.join("tests/samples/c2f_fn.c");
        let e = t.join("fnc-py");
        let fa = ok(build("gcc", &["-std=c11", "-fsigned-char"], &fnc, &e), &e);
        let c3 = s.join("c3.c");
        let e = t.join("c3");
        let c3a = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c3, &e),
            &e,
        );
        let c4 = s.join("c4.c");
        let e = t.join("c4");
        let c4a = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c4, &e),
            &e,
        );
        let c5 = s.join("c5.c");
        let e = t.join("c5");
        let c5a = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c5, &e),
            &e,
        );
        let c6 = s.join("c6.c");
        let e = t.join("c6");
        let c6a = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c6, &e),
            &e,
        );
        let c7 = s.join("c7.c");
        let e = t.join("c7-py-src");
        let c7a = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c7, &e),
            &e,
        );
        let cases = [
            ("c2py mixed types", "c2py", c7, c7a),
            ("c2py out params", "c2py", s.join("c14.c"), {
                let e = t.join("c14-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c14.c"), &e),
                    &e,
                )
            }),
            ("c2py pointer params", "c2py", s.join("c13.c"), {
                let e = t.join("c13-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c13.c"), &e),
                    &e,
                )
            }),
            ("c2py ifdef", "c2py", s.join("c12.c"), {
                let e = t.join("c12-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c12.c"), &e),
                    &e,
                )
            }),
            ("c2py define", "c2py", s.join("c11.c"), {
                let e = t.join("c11-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c11.c"), &e),
                    &e,
                )
            }),
            ("c2py switch", "c2py", s.join("c10.c"), {
                let e = t.join("c10-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c10.c"), &e),
                    &e,
                )
            }),
            ("c2py do-while and ternary", "c2py", s.join("c9.c"), {
                let e = t.join("c9-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c9.c"), &e),
                    &e,
                )
            }),
            ("c2py comparison as int", "c2py", s.join("c8.c"), {
                let e = t.join("c8-py-src");
                ok(
                    build("gcc", &["-std=c11", "-fsigned-char"], &s.join("c8.c"), &e),
                    &e,
                )
            }),
            ("c2py array param", "c2py", c5, c5a),
            ("c2py 2d array", "c2py", c6, c6a),
            ("c2py array", "c2py", c4, c4a),
            ("c2py", "c2py", s.join("c1.c"), a.clone()),
            ("c2py fn", "c2py", fnc, fa),
            ("c2py jump", "c2py", c2.clone(), a4.clone()),
            ("c2py int", "c2py", c3, c3a),
            ("rust2py", "rust2py", s.join("r1.rs"), a3.clone()),
            ("rust2py jump", "rust2py", s.join("r2.rs"), a5.clone()),
        ];
        for (i, (label, sub, src, want)) in cases.into_iter().enumerate() {
            let d = convert(sub, &src, &t.join(format!("py{i}")));
            check(label, want, py_run(first_with(&d, "py")));
        }
    } else {
        eprintln!("未確認: c2py / rust2py(python3 がありません)");
    }
    // go があるときだけ(go は --version を持たないので version で調べる)
    if Command::new("go")
        .arg("version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        let go_run = |p: PathBuf| {
            let o = Command::new("go")
                .arg("run")
                .arg(&p)
                .output()
                .map_err(|e| e.to_string())?;
            if o.status.success() {
                Ok(o.stdout)
            } else {
                Err(format!(
                    "go NG {}: {}",
                    p.display(),
                    String::from_utf8_lossy(&o.stderr)
                ))
            }
        };
        let d = convert("c2go", &s.join("c1.c"), &t.join("c2go"));
        check("c2go", a.clone(), go_run(first_with(&d, "go")));
        let fnc = root.join("tests/samples/c2f_fn.c");
        let e = t.join("fnc");
        let fa = ok(build("gcc", &["-std=c11", "-fsigned-char"], &fnc, &e), &e);
        let d = convert("c2go", &fnc, &t.join("c2go-fn"));
        check("c2go fn", fa, go_run(first_with(&d, "go")));
        let c4 = s.join("c4.c");
        let e = t.join("c4-go-src");
        let c4g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c4, &e),
            &e,
        );
        let d = convert("c2go", &c4, &t.join("c2go-array"));
        check("c2go array", c4g, go_run(first_with(&d, "go")));
        let c5 = s.join("c5.c");
        let e = t.join("c5-go-src");
        let c5g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c5, &e),
            &e,
        );
        let d = convert("c2go", &c5, &t.join("c2go-array-param"));
        check("c2go array param", c5g, go_run(first_with(&d, "go")));
        let c6 = s.join("c6.c");
        let e = t.join("c6-go-src");
        let c6g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c6, &e),
            &e,
        );
        let d = convert("c2go", &c6, &t.join("c2go-2d-array"));
        check("c2go 2d array", c6g, go_run(first_with(&d, "go")));
        let c8 = s.join("c8.c");
        let e = t.join("c8-go-src");
        let c8g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c8, &e),
            &e,
        );
        let d = convert("c2go", &c8, &t.join("c2go-bool"));
        check("c2go comparison as int", c8g, go_run(first_with(&d, "go")));
        let c9 = s.join("c9.c");
        let e = t.join("c9-go-src");
        let c9g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c9, &e),
            &e,
        );
        let d = convert("c2go", &c9, &t.join("c2go-dowhile"));
        check(
            "c2go do-while and ternary",
            c9g,
            go_run(first_with(&d, "go")),
        );
        let c10 = s.join("c10.c");
        let e = t.join("c10-go-src");
        let c10g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c10, &e),
            &e,
        );
        let d = convert("c2go", &c10, &t.join("c2go-switch"));
        check("c2go switch", c10g, go_run(first_with(&d, "go")));
        let c11 = s.join("c11.c");
        let e = t.join("c11-go-src");
        let c11g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c11, &e),
            &e,
        );
        let d = convert("c2go", &c11, &t.join("c2go-define"));
        check("c2go define", c11g, go_run(first_with(&d, "go")));
        let c12 = s.join("c12.c");
        let e = t.join("c12-go-src");
        let c12g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c12, &e),
            &e,
        );
        let d = convert("c2go", &c12, &t.join("c2go-ifdef"));
        check("c2go ifdef", c12g, go_run(first_with(&d, "go")));
        let c13 = s.join("c13.c");
        let e = t.join("c13-go-src");
        let c13g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c13, &e),
            &e,
        );
        let d = convert("c2go", &c13, &t.join("c2go-pointer"));
        check("c2go pointer params", c13g, go_run(first_with(&d, "go")));
        let c14 = s.join("c14.c");
        let e = t.join("c14-go-src");
        let c14g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c14, &e),
            &e,
        );
        let d = convert("c2go", &c14, &t.join("c2go-out"));
        check("c2go out params", c14g, go_run(first_with(&d, "go")));
        let c7 = s.join("c7.c");
        let e = t.join("c2go-mixed-src");
        let c7g = ok(
            build("gcc", &["-std=c11", "-fsigned-char", "-Wall"], &c7, &e),
            &e,
        );
        let d = convert("c2go", &c7, &t.join("c2go-mixed"));
        check("c2go mixed types", c7g, go_run(first_with(&d, "go")));
        let d = convert("rust2go", &s.join("r1.rs"), &t.join("rust2go"));
        check("rust2go", a3.clone(), go_run(first_with(&d, "go")));
        let d = convert("c2go", &c2, &t.join("c2go-jump"));
        check("c2go jump", a4.clone(), go_run(first_with(&d, "go")));
        let d = convert("rust2go", &s.join("r2.rs"), &t.join("rust2go-jump"));
        check("rust2go jump", a5.clone(), go_run(first_with(&d, "go")));
    } else {
        eprintln!("未確認: c2go / rust2go(go がありません)");
    }
    // gfortran があるときだけ
    if have("gfortran") {
        let d = convert("c2f", &c2, &t.join("c2f-jump"));
        let e = t.join("c2f2");
        check(
            "c2f jump",
            a4,
            ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
        );
        let d = convert("rust2f", &s.join("r2.rs"), &t.join("rust2f-jump"));
        let e = t.join("r2f");
        check(
            "rust2f jump",
            a5,
            ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
        );
        let d = convert("c2f", &s.join("c1.c"), &t.join("c2f"));
        let e = t.join("c1f");
        check(
            "c2f",
            a.clone(),
            ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
        );
        let d = convert("rust2f", &s.join("r1.rs"), &t.join("rust2f"));
        let e = t.join("r1f");
        check(
            "rust2f",
            a3,
            ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
        );
        let f1 = t.join("f1");
        let fa = ok(build("gfortran", &[], &s.join("f1.f90"), &f1), &f1);
        let d = convert("f2c", &s.join("f1.f90"), &t.join("f2c"));
        let e = t.join("f1c");
        check(
            "f2c",
            fa,
            ok(
                build(
                    "gcc",
                    &["-std=c11", "-fsigned-char", "-Wall"],
                    &first_with(&d, "c"),
                    &e,
                ),
                &e,
            ),
        );
    } else {
        eprintln!("未確認: c2f / rust2f / f2c(gfortran がありません)");
    }
    // Rust の整数の `!`(ビット反転)。bool の `!` は論理否定のまま
    let src = s.join("rust_bitnot.rs");
    let e = t.join("bitnot");
    let want = ok(build("rustc", &["-O"], &src, &e), &e);
    let d = convert("rust2c", &src, &t.join("bitnot-c"));
    let e = t.join("bitnot-cexe");
    check(
        "rust2c bit not",
        want.clone(),
        ok(
            build(
                "gcc",
                &["-std=c11", "-fsigned-char"],
                &first_with(&d, "c"),
                &e,
            ),
            &e,
        ),
    );
    for (sub, ext, tool) in [("rust2py", "py", "python3"), ("rust2go", "go", "go")] {
        let d = convert(sub, &src, &t.join(sub.to_string() + "-bitnot"));
        let args: &[&str] = if tool == "go" { &["run"] } else { &[] };
        match Command::new(tool)
            .args(args)
            .arg(first_with(&d, ext))
            .output()
        {
            Ok(o) if o.status.success() => check(sub, want.clone(), Ok(o.stdout)),
            Ok(o) => check(
                sub,
                want.clone(),
                Err(format!(
                    "{sub} bit not NG: {}",
                    String::from_utf8_lossy(&o.stderr)
                )),
            ),
            Err(_) => eprintln!("未確認: {sub}({tool} がありません)"),
        }
    }
    if have("gfortran") {
        let d = convert("rust2f", &src, &t.join("bitnot-f"));
        let e = t.join("bitnot-fexe");
        check(
            "rust2f bit not",
            want,
            ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
        );
    }
    // Rust と C の優先順位の違い(`a & 1 == 0`)
    let src = s.join("rust_bitprec.rs");
    let e = t.join("bitprec");
    let want = ok(build("rustc", &["-O"], &src, &e), &e);
    let d = convert("rust2c", &src, &t.join("bitprec-c"));
    let e = t.join("bitprec-cexe");
    check(
        "rust2c precedence",
        want.clone(),
        ok(
            build(
                "gcc",
                &["-std=c11", "-fsigned-char"],
                &first_with(&d, "c"),
                &e,
            ),
            &e,
        ),
    );
    for (sub, ext, tool) in [("rust2py", "py", "python3"), ("rust2go", "go", "go")] {
        let d = convert(sub, &src, &t.join(sub.to_string() + "-bitprec"));
        let args: &[&str] = if tool == "go" { &["run"] } else { &[] };
        match Command::new(tool)
            .args(args)
            .arg(first_with(&d, ext))
            .output()
        {
            Ok(o) if o.status.success() => check(sub, want.clone(), Ok(o.stdout)),
            Ok(o) => check(
                sub,
                want.clone(),
                Err(format!(
                    "{sub} precedence NG: {}",
                    String::from_utf8_lossy(&o.stderr)
                )),
            ),
            Err(_) => eprintln!("未確認: {sub}({tool} がありません)"),
        }
    }
    // ビット演算を Fortran の iand / ior / ieor / ishft へ
    if have("gfortran") {
        for (sub, file, compiler) in [
            ("c2f", "fbits.c", "gcc"),
            ("c2f", "fbool.c", "gcc"),
            ("c2f", "farray.c", "gcc"),
            ("rust2f", "rust_bitprec.rs", "rustc"),
        ] {
            let src = s.join(file);
            let e = t.join(format!("{file}-bits-src"));
            let args: &[&str] = if compiler == "gcc" {
                &["-std=c11", "-fsigned-char"]
            } else {
                &["-O"]
            };
            let want = ok(build(compiler, args, &src, &e), &e);
            let d = convert(sub, &src, &t.join(format!("{file}-bits")));
            let e = t.join(format!("{file}-bits-exe"));
            check(
                sub,
                want,
                ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
            );
        }
    }
    // 関数の引数・戻り値に比較やビット演算を使う C
    for file in [
        "fnbool",
        "forgeneral",
        "forbare",
        "braceless",
        "multicond",
        "comments",
        "increments",
        "whileinc",
        "ifinc",
        "elseinc",
        "casts",
        "fflags",
        "fcall",
        "fargs",
        "trunc",
        "longfn",
        "arrparam",
        "outparam",
        "fstrings",
        "fstrlen",
        "strvv",
        "fstrcpy",
        "fsprintf",
        "fsprintfd",
        "fstrparam",
        "fstrret",
        "strcalls",
        "fsprintfx",
        "fprintx",
        "ffmtf",
        "funsigned",
        "uvars",
        "ucond",
        "uparam",
        "ureturn",
        "uprint",
        "ufor",
    ] {
        let src = s.join(format!("{file}.c"));
        let e = t.join(file);
        let want = ok(build("gcc", &["-std=c11", "-fsigned-char"], &src, &e), &e);
        for (sub, ext, tool) in [("c2py", "py", "python3"), ("c2go", "go", "go")] {
            let d = convert(sub, &src, &t.join(format!("{sub}-{file}")));
            let args: &[&str] = if tool == "go" { &["run"] } else { &[] };
            match Command::new(tool)
                .args(args)
                .arg(first_with(&d, ext))
                .output()
            {
                Ok(o) if o.status.success() => check(sub, want.clone(), Ok(o.stdout)),
                Ok(o) => check(
                    sub,
                    want.clone(),
                    Err(format!(
                        "{sub} fnbool NG: {}",
                        String::from_utf8_lossy(&o.stderr)
                    )),
                ),
                Err(_) => eprintln!("未確認: {sub}({tool} がありません)"),
            }
        }
        if have("gfortran") {
            let d = convert("c2f", &src, &t.join(format!("c2f-{file}")));
            let e = t.join(format!("{file}-fexe"));
            check(
                "c2f",
                want,
                ok(build("gfortran", &[], &first_with(&d, "f90"), &e), &e),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&t);
    assert!(bad.is_empty(), "xlang 通し試験の失敗:\n{}", bad.join("\n"));
}
