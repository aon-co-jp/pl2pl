//! 標準入力を読む C を Python・Go へ変換し、同じ入力で gcc の出力と比べる。
//! gcc・python3 が無い環境では飛ばす(go の比較は go があるときだけ)。
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// 組がそろう間だけ繰り返す loop.c 用
const LOOP_INPUTS: [&str; 4] = ["1 2\n3 4\n-1 9\n5 5\n", "7 8 9", "", "1 2 x"];
/// getc.c 用。日本語(複数バイト)と区切りの `!` を含む
const GETC_INPUTS: [&str; 4] = ["abc 123\nde f9\n", "x日本語 7\n!残り EOF\n", "", "q"];
/// fgets.c 用。大きさを超える行・最後の改行なし・空
const FGETS_INPUTS: [&str; 4] = [
    "name\n 42x\n10\n123456789012\nend\nrest 1\nrest 2",
    "ab\n\n-3\n-4",
    "",
    "only",
];
/// words.c 用。全角の空白は区切りではない
const WORD_INPUTS: [&str; 4] = [
    "taro 3\n a 12\tb\n\n7x end rest",
    "山田　太郎 5 一 二　三 4",
    "",
    "solo",
];
/// scanc.c 用。幅を超える語・空白の読み取り・日本語のバイト
const SCANC_INPUTS: [&str; 4] = [
    "alexander\n + abcdef x y\tz ! longwordhere ok\n",
    "bo x 12 q!\n山田 太郎",
    "",
    "a",
];
/// 空・途中で切れる・改行と空白が混ざる入力
const INPUTS: [&str; 4] = ["3 1.5\n1 2 3\n42\n", "2 2\n10\n\n   20", "", "4 1.0\n5\n"];

fn have(cmd: &str, arg: &str) -> bool {
    Command::new(cmd)
        .arg(arg)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn feed(cmd: &mut Command, input: &str) -> String {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    // 読み終える前に終了してもよい
    let _ = child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes());
    let o = child.wait_with_output().expect("wait");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn convert(sub: &str, src: &PathBuf, out: &PathBuf, ext: &str) -> PathBuf {
    let s = Command::new(env!("CARGO_BIN_EXE_pl2pl"))
        .arg(sub)
        .arg(src)
        .arg("--out")
        .arg(out)
        .output()
        .expect("pl2pl");
    assert!(s.status.success(), "pl2pl {sub} NG");
    std::fs::read_dir(out)
        .expect("out")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().is_some_and(|x| x == ext))
        .expect("出力ファイル")
}

#[test]
fn stdin_outputs_match() {
    if !have("gcc", "--version") || !have("python3", "--version") {
        eprintln!("未確認: gcc / python3 が無いので標準入力の通し試験を飛ばす");
        return;
    }
    for (name, inputs) in [
        ("sum", INPUTS),
        ("loop", LOOP_INPUTS),
        ("strvar", INPUTS),
        ("strfn", INPUTS),
        ("strret", INPUTS),
        ("chararr", INPUTS),
        ("strlen", INPUTS),
        ("strcpy", INPUTS),
        ("sprintf", INPUTS),
        ("sprintffmt", INPUTS),
        ("sprintfxc", INPUTS),
        ("sprintfuog", INPUTS),
        ("printffmt", INPUTS),
        ("charlit", INPUTS),
        ("charvar", INPUTS),
        ("charfn", INPUTS),
        ("strncpy", INPUTS),
    ] {
        compare(name, inputs);
    }
    compare("getc", GETC_INPUTS);
    compare("fgets", FGETS_INPUTS);
    compare("fgetsnull", FGETS_INPUTS);
    compare("words", WORD_INPUTS);
    compare("scanc", SCANC_INPUTS);
    compare("structs", INPUTS);
    compare("enums", INPUTS);
    compare("bits", INPUTS);
    compare("loopvar", INPUTS);
}

fn compare(name: &str, inputs: [&str; 4]) {
    let src =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/samples/stdin/{name}.c"));
    let t = std::env::temp_dir().join(format!("stdin-e2e-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&t).expect("tmp");
    let exe = t.join("sum");
    assert!(Command::new("gcc")
        .args(["-std=c11", "-fsigned-char", "-o"])
        .arg(&exe)
        .arg(&src)
        .status()
        .expect("gcc")
        .success());
    let py = convert("c2py", &src, &t.join("py"), "py");
    let go = have("go", "version").then(|| convert("c2go", &src, &t.join("go"), "go"));
    for input in inputs {
        let want = feed(&mut Command::new(&exe), input);
        assert_eq!(
            feed(Command::new("python3").arg(&py), input),
            want,
            "python, input {input:?}"
        );
        if let Some(go) = &go {
            assert_eq!(
                feed(Command::new("go").arg("run").arg(go), input),
                want,
                "go, input {input:?}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&t);
}
