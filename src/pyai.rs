//! `pl2pl pyai`: Python 2 / Python 3 の判定と、Python 2 → 3 の安全な機械変換、AI ライブラリ(numpy・torch など)の
//! Rust 側の対応先の案内。Python 3 のファイルは書き換えない。変換しきれない Python 2 の書き方は報告に残す。
use regex::Regex;

/// Python 2 の特徴(数が多いほど Python 2 らしい)。
fn py2_score(src: &str) -> usize {
    let pats = [
        r"(?m)^\s*print\s+[^(\s=]",
        r"(?m)^\s*print\s*$",
        r"\bxrange\s*\(",
        r"\braw_input\s*\(",
        r"\bunicode\s*\(",
        r"\.(iteritems|itervalues|iterkeys|has_key)\s*\(",
        r"(?m)^\s*except\s+[\w.()]+\s*,\s*\w+\s*:",
        r"<>",
        r"(?m)^\s*raise\s+\w+\s*,",
        r"\bbasestring\b",
        r"\bimport\s+(urllib2|urlparse|ConfigParser|Queue|cPickle|StringIO)\b",
    ];
    pats.iter()
        .filter(|p| Regex::new(p).unwrap().is_match(src))
        .count()
}

/// 1 行を Python 3 の書き方に直す。(直した行, 直した箇所の数)
fn fix_line(l: &str) -> (String, usize) {
    let t = l.trim_start();
    if t.starts_with('#') {
        return (l.to_string(), 0);
    }
    let mut s = l.to_string();
    let mut n = 0;
    fn sub1(s: &mut String, re: &str, to: &str) -> usize {
        let r = Regex::new(re).unwrap();
        if r.is_match(s) {
            *s = r.replace_all(s, to).to_string();
            1
        } else {
            0
        }
    }
    macro_rules! sub {
        ($s:expr, $re:expr, $to:expr) => {
            n += sub1($s, $re, $to)
        };
    }
    // print 文(`print >>f, x` と末尾が , の形は安全に直せないので触らない)
    let pr = Regex::new(r"^(\s*)print\s+(.+?)\s*$").unwrap();
    if let Some(c) = pr.captures(&s.clone()) {
        let body = c[2].to_string();
        if !body.starts_with('(')
            && !body.starts_with(">>")
            && !body.ends_with(',')
            && !body.starts_with('=')
        {
            s = format!("{}print({})", &c[1], body);
            n += 1;
        }
    } else if Regex::new(r"^\s*print\s*$").unwrap().is_match(&s) {
        s = format!("{}print()", &s[..s.len() - s.trim_start().len()]);
        n += 1;
    }
    sub!(&mut s, r"\bxrange\s*\(", "range(");
    sub!(&mut s, r"\braw_input\s*\(", "input(");
    sub!(&mut s, r"\bunicode\s*\(", "str(");
    sub!(&mut s, r"\blong\s*\(", "int(");
    sub!(&mut s, r"\bbasestring\b", "str");
    sub!(&mut s, r"\.iteritems\s*\(\s*\)", ".items()");
    sub!(&mut s, r"\.itervalues\s*\(\s*\)", ".values()");
    sub!(&mut s, r"\.iterkeys\s*\(\s*\)", ".keys()");
    sub!(
        &mut s,
        r"([\w.\]\)]+)\.has_key\(\s*([^()]+?)\s*\)",
        "($2 in $1)"
    );
    sub!(
        &mut s,
        r"^(\s*)except\s+([\w.()]+)\s*,\s*(\w+)\s*:",
        "${1}except $2 as $3:"
    );
    for (old, new) in STDLIB_RENAMES {
        let re = format!(r"^(\s*)import\s+{old}\b(\s+as\s+\w+)?\s*$");
        let r = Regex::new(&re).unwrap();
        if let Some(c) = r.captures(&s.clone()) {
            let alias = c
                .get(2)
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| format!(" as {old}"));
            s = format!("{}import {new}{alias}", &c[1]);
            n += 1;
        }
    }
    sub!(&mut s, r"<>", "!=");
    sub!(
        &mut s,
        r"^(\s*)raise\s+(\w+)\s*,\s*(.+?)\s*$",
        "${1}raise $2($3)"
    );
    (s, n)
}

/// 変換しきれない Python 2 の書き方(報告用)。
fn leftovers(src: &str) -> Vec<String> {
    let mut v = vec![];
    for (re, msg) in [
        (r"(?m)^\s*print\s*>>", "print >>file, ... は print(..., file=file) へ手で直してください"),
        (r"(?m)^\s*print\s+.*,\s*$", "末尾が , の print(改行しない)は print(..., end=' ') へ手で直してください"),
        (r#"(?m)^\s*exec\s+["'\w]"#,"exec 文は exec(...) 関数へ手で直してください"),
        (r"\bimport\s+(urllib2|urlparse|ConfigParser|Queue|cPickle|StringIO)\b", "標準ライブラリの改名(urllib2→urllib.request、ConfigParser→configparser、Queue→queue、cPickle→pickle、StringIO→io)を手で直してください"),
        (r#"\bur["']"#,"ur\"..\" の文字列は Python 3 に無いので直してください"),
        (r"\b0[0-7]+\b", "0777 形式の 8 進数は 0o777 へ直してください(該当しない場合は無視)"),
        (r"\.(keys|values|items)\(\)\s*(\[|\.sort|\+)", "keys()/values()/items() はリストでなくなりました。list(...) で包んでください"),
        (r"\b(map|filter|zip)\s*\([^)]*\)\s*(\[|\+|\.sort)", "map/filter/zip はイテレーターになりました。list(...) で包んでください"),
        (r"(?m)^(?:[^#\n]*\b\w+\s*/\s*\w+)", "整数どうしの / は Python 3 で小数になります。切り捨てが要る所は // へ(該当しない場合は無視)"),
        (r"`[^`\n]+`","バッククォートの repr は repr(...) へ直してください"),
    ] {
        if Regex::new(re).unwrap().is_match(src) {
            v.push(msg.to_string());
        }
    }
    v
}

/// Python 2 → 3 で名前だけ変わった標準ライブラリ(`import 旧 [as x]` を安全に直せるもの)。
/// 別名が無い場合は `as 旧` を付けて、以降の `旧.関数()` をそのまま動かす。
const STDLIB_RENAMES: &[(&str, &str)] = &[
    ("ConfigParser", "configparser"),
    ("Queue", "queue"),
    ("cPickle", "pickle"),
    ("Tkinter", "tkinter"),
    ("httplib", "http.client"),
    ("urlparse", "urllib.parse"),
    ("SocketServer", "socketserver"),
    ("cookielib", "http.cookiejar"),
    ("commands", "subprocess"),
];

/// Python の片方の版でしか動かない第三者ライブラリ → 代わりの道。
/// どちらの版にも代替が無い場合は、Rust(必要なら RPoem / RPoRea を組み合わせて)自作する候補として報告する。
const VERSION_ONLY: &[(&str, &str)] = &[
    (
        "MySQLdb",
        "Python 2 専用。mysqlclient か PyMySQL(Python 3)へ。Rust なら sqlx(RPoem の DB 層)",
    ),
    (
        "urllib2",
        "Python 2 専用。urllib.request / requests へ。Rust なら reqwest",
    ),
    ("PIL", "Pillow(Python 3)へ。Rust なら image クレート"),
    (
        "mechanize",
        "Python 2 専用で後継なし。Rust(reqwest + scraper)で自作、画面付きは RPoRea",
    ),
    (
        "twisted",
        "古い版は Python 2 専用。新しい版は Python 3。Rust なら tokio(+ RPoem)",
    ),
    ("gevent", "Python 3 版あり。Rust なら tokio"),
    (
        "asyncio",
        "Python 3 専用(3.4+)。Python 2 側へは戻せないので Rust(tokio)側へ寄せる",
    ),
    ("dataclasses", "Python 3.7+ 専用。Rust の struct + serde へ"),
    (
        "typing",
        "Python 3 専用の型ヒント。Rust の型へそのまま写せる",
    ),
    ("pathlib", "Python 3 専用。Rust の std::path"),
    ("fastapi", "Python 3 専用。RFastAPI(自前、Rust 実装)へ"),
    (
        "flask",
        "Python 3 でも動く。RPoem / RPoRea へ 2poem・2RPoRea で変換",
    ),
    (
        "django",
        "Python 3 でも動く。RPoem / RPoRea へ 2poem・2RPoRea で変換",
    ),
];

/// import 名 → (Rust 側の対応先, 自前の部品や補足)。
const AI_LIBS: &[(&str, &str, &str)] = &[
    (
        "numpy",
        "ndarray / nalgebra",
        "配列・行列。open-cuda / open-cpu の BLAS も使える",
    ),
    ("pandas", "polars", "表形式データ"),
    (
        "scipy",
        "nalgebra / ndarray-linalg / statrs",
        "線形代数・統計",
    ),
    ("sklearn", "linfa / smartcore", "古典的な機械学習"),
    (
        "torch",
        "candle / burn / tch",
        "推論は aruaru-llm・open-cuda-llm(自前)でも動かせる",
    ),
    (
        "tensorflow",
        "burn / tract(ONNX)",
        "モデルを ONNX に書き出して tract / ort で推論",
    ),
    (
        "keras",
        "burn / tract(ONNX)",
        "モデルを ONNX に書き出して推論",
    ),
    (
        "transformers",
        "candle-transformers / rust-bert",
        "Qwen・Whisper 等は aruaru-llm・rs-whisper(自前)",
    ),
    ("onnxruntime", "ort / tract", "ONNX の推論"),
    (
        "tokenizers",
        "tokenizers",
        "Rust 製がそのまま使える(Python 版は Rust のラッパー)",
    ),
    ("huggingface_hub", "hf-hub", "モデル取得"),
    ("sentencepiece", "sentencepiece", ""),
    ("openai", "async-openai", "API クライアント"),
    (
        "anthropic",
        "anthropic の Rust クライアント(コミュニティ製)/ reqwest で直接",
        "",
    ),
    ("langchain", "rig / llm-chain", "対応は部分的"),
    ("whisper", "whisper-rs / rs-whisper(自前)", "音声認識"),
    ("cv2", "opencv / imageproc", "画像処理"),
    ("matplotlib", "plotters", "作図"),
    ("xgboost", "xgboost / smartcore", ""),
    ("lightgbm", "lightgbm", ""),
    ("faiss", "hnsw_rs / instant-distance", "近傍探索"),
];

fn ai_libs(src: &str) -> Vec<(&'static str, &'static str, &'static str)> {
    let re = Regex::new(r"(?m)^\s*(?:import|from)\s+([A-Za-z_][\w]*)").unwrap();
    let mut seen: Vec<&str> = vec![];
    let mut v = vec![];
    for c in re.captures_iter(src) {
        let m = c.get(1).unwrap().as_str();
        if let Some(e) = AI_LIBS.iter().find(|e| e.0 == m) {
            if !seen.contains(&e.0) {
                seen.push(e.0);
                v.push(*e);
            }
        }
    }
    v
}

pub fn convert(src: &str, name: &str, rep: &mut Vec<String>) -> Vec<(String, String)> {
    let score = py2_score(src);
    let mut out_files = vec![];
    let libs = ai_libs(src);
    for (lib, rust, note) in &libs {
        rep.push(format!(
            "{name}: AI/数値ライブラリ {lib} → Rust: {rust}{}",
            if note.is_empty() {
                String::new()
            } else {
                format!("({note})")
            }
        ));
    }
    let imp = Regex::new(r"(?m)^\s*(?:import|from)\s+([A-Za-z_]\w*)").unwrap();
    let mut seen_v: Vec<String> = vec![];
    for c in imp.captures_iter(src) {
        let m = c[1].to_string();
        if let Some((_, how)) = VERSION_ONLY.iter().find(|e| e.0 == m) {
            if !seen_v.contains(&m) {
                rep.push(format!("{name}: 版に依存するライブラリ {m} → {how}"));
                seen_v.push(m);
            }
        }
    }
    if !seen_v.is_empty() {
        rep.push(format!("{name}: 自作する場合の届け方: Rust で作り、RPoRea の C ABI(検証済み: Python・Mojo・Android)を通して Rust・Python(ctypes)・Mojo/RMojo のどこからも同じ部品を呼べるようにする(サーバー機能は RPoem、画面・連携は RPoRea を併用)。JavaScript・TypeScript・RTypeScript・RHTML・RCSS からは、RPoRea 経由の Connect 呼び出し(fetch)か WASM で使う設計(未検証)"));
    }
    if score == 0 {
        rep.push(format!("{name}: Python 3(変更なし)"));
        return out_files;
    }
    let (mut fixed, mut total) = (String::new(), 0);
    for l in src.lines() {
        let (s, n) = fix_line(l);
        total += n;
        fixed.push_str(&s);
        fixed.push('\n');
    }
    rep.push(format!(
        "{name}: Python 2 を検出(特徴 {score} 種)→ Python 3 へ {total} 箇所変換"
    ));
    for m in leftovers(&fixed) {
        rep.push(format!("{name}: TODO(pyai) {m}"));
    }
    out_files.push((String::new(), fixed));
    out_files
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn py2_to_3() {
        let mut r = vec![];
        let src = "import numpy as np\nd = {}\nfor i in xrange(3):\n    print i, d.has_key(i)\ntry:\n    x = raw_input()\nexcept ValueError, e:\n    raise ValueError, \"bad\"\nif 1 <> 2:\n    print\n";
        let o = convert(src, "a.py", &mut r);
        let t = &o[0].1;
        assert!(
            t.contains("range(3)")
                && t.contains("print(i, (i in d))")
                && t.contains("input()")
                && t.contains("except ValueError as e:")
                && t.contains("raise ValueError(\"bad\")")
                && t.contains("1 != 2")
                && t.contains("print()"),
            "{t}"
        );
        assert!(
            r.iter()
                .any(|x| x.contains("numpy") && x.contains("ndarray")),
            "{r:?}"
        );
    }
    #[test]
    fn renames_and_version_only() {
        let mut r = vec![];
        let o = convert(
            "import ConfigParser\nimport urllib2\nimport Queue as q\nprint 1\n",
            "c.py",
            &mut r,
        );
        let t = &o[0].1;
        assert!(
            t.contains("import configparser as ConfigParser") && t.contains("import queue as q"),
            "{t}"
        );
        assert!(
            r.iter()
                .any(|x| x.contains("urllib2") && x.contains("reqwest")),
            "{r:?}"
        );
    }
    #[test]
    fn py3_untouched() {
        let mut r = vec![];
        let o = convert("import torch\nprint('x')\n", "b.py", &mut r);
        assert!(
            o.is_empty()
                && r.iter().any(|x| x.contains("Python 3"))
                && r.iter().any(|x| x.contains("candle"))
        );
    }
}
