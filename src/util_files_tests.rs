//! util::files の挙動確認(深い階層・Unicode・除外ディレクトリ・順序・大量ファイル)。
//! util.rs 本体は認識対象の本文なので変更せず、テストは別ファイルに置く。
use crate::util::files;
use std::fs;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("pl2pl-utilfiles-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn deep_tree_unicode_and_exclusions() {
    let d = tmp("deep");
    let mut deep = d.clone();
    for i in 0..40 {
        deep = deep.join(format!("d{i}"));
    }
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("深い.RS"), "x").unwrap();
    fs::create_dir_all(d.join("日本語")).unwrap();
    fs::write(d.join("日本語").join("b.rs"), "x").unwrap();
    fs::write(d.join("a.rs"), "x").unwrap();
    fs::write(d.join("skip.txt"), "x").unwrap();
    for ex in ["target", ".git", "node_modules", "venv"] {
        fs::create_dir_all(d.join(ex)).unwrap();
        fs::write(d.join(ex).join("no.rs"), "x").unwrap();
    }
    let v = files(&d, &["rs"]);
    let rels: Vec<String> = v.iter().map(|x| x.1.to_string_lossy().replace('\\', "/")).collect();
    assert_eq!(rels.len(), 3, "{rels:?}");
    assert!(rels.windows(2).all(|w| w[0] <= w[1]), "sorted: {rels:?}");
    assert!(rels.iter().any(|r| r.ends_with("深い.RS")));
    assert!(rels.contains(&"日本語/b.rs".to_string()));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn single_file_and_missing_dir() {
    let d = tmp("single");
    let f = d.join("one.rs");
    fs::write(&f, "x").unwrap();
    assert_eq!(files(&f, &["rs"]).len(), 1);
    assert!(files(&d.join("nope"), &["rs"]).is_empty());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn many_files_order_is_deterministic() {
    let d = tmp("many");
    for i in (0..2000).rev() {
        fs::write(d.join(format!("f{i:05}.rs")), "x").unwrap();
    }
    let a = files(&d, &["rs"]);
    let b = files(&d, &["rs"]);
    assert_eq!(a.len(), 2000);
    assert_eq!(a, b);
    assert!(a.windows(2).all(|w| w[0].1 <= w[1].1));
    let _ = fs::remove_dir_all(&d);
}
