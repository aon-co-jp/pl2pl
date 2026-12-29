use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    let s = "v1.0.0.bak.bak";
    println!("{}", s.trim_end_matches(".bak"));
    println!("{}", "//a/b".trim_start_matches("/"));
    println!("{}", "AbC".eq_ignore_ascii_case("abc"));
    println!("{}", " ".chars().all(|c| c.is_whitespace()));
    let mut v = vec![1, 1, 2, 2, 2, 3, 1];
    v.dedup();
    v.truncate(3);
    for x in &v {
        println!("{x}");
    }
    let first = "a,b,c".split(",").next().unwrap_or("z");
    println!("{first}");
    let dir = std::env::temp_dir().join("pl2pl_d_sample");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("x.txt");
    std::fs::write(&file, "héllo").unwrap();
    println!("{}", std::fs::read_to_string(&file).unwrap());
    println!("{} {}", file.exists(), file.is_dir());
    let p: PathBuf = PathBuf::from("a").join("b");
    println!("{}", p.display());
    let raw = vec![104u8, 255, 105];
    println!("{}", String::from_utf8_lossy(&raw));
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    println!("{}", secs > 1_700_000_000);
}
