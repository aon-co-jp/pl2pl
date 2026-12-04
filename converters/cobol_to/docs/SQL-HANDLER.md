# Rust 出力に SQLite の実行先を登録する例 / Registering a SQLite handler in the Rust output

**日本語**: Rust 出力は EXEC SQL の実行先を持ちません。下の例は Python 出力の標準ハンドラと同じ動き(メモリ上の SQLite、失敗は -1)で、見本 sql1〜sql7 の出力が Python と一致しました(2026-12-04、Windows)。依存は `rusqlite = { version = "0.37", features = ["bundled"] }`。`F:/` などの場所は自分の環境に直してください。

**English**: The Rust output has no EXEC SQL handler. This example behaves like the default handler of the Python output (in-memory SQLite, -1 on failure); the output of samples sql1 to sql7 matched Python (2026-12-04, Windows). Dependency: `rusqlite = { version = "0.37", features = ["bundled"] }`.

```rust
use rusqlite::types::{Value, ValueRef};
use rusqlite::Connection;
use std::sync::{Mutex, OnceLock};

static DB: OnceLock<Mutex<Connection>> = OnceLock::new();

// Python 出力の標準ハンドラと同じ動き(メモリ上の sqlite、失敗は -1)
fn sql(text: &str, params: Vec<String>) -> (i64, Vec<Vec<String>>) {
    let db = DB.get_or_init(|| Mutex::new(Connection::open_in_memory().unwrap())).lock().unwrap();
    let head = text.split_whitespace().next().unwrap_or("").to_uppercase();
    let run = || -> rusqlite::Result<Vec<Vec<String>>> {
        if head == "COMMIT" || head == "ROLLBACK" {
            if !db.is_autocommit() {
                db.execute_batch(&head)?;
            }
            return Ok(vec![]);
        }
        let mut st = db.prepare(text)?;
        let n = st.column_count();
        let ps: Vec<Value> = params.iter().map(|p| if p == "\u{0}NULL" { Value::Null } else { Value::Text(p.clone()) }).collect();
        let mut rows = st.query(rusqlite::params_from_iter(ps))?;
        let mut out = vec![];
        while let Some(r) = rows.next()? {
            out.push((0..n).map(|i| match r.get_ref(i).unwrap() {
                ValueRef::Null => "\u{0}NULL".into(),
                ValueRef::Integer(v) => v.to_string(),
                ValueRef::Real(v) => format!("{v:?}"),
                ValueRef::Text(t) | ValueRef::Blob(t) => String::from_utf8_lossy(t).into_owned(),
            }).collect());
        }
        Ok(out)
    };
    match run() {
        Ok(r) => (0, r),
        Err(_) => (-1, vec![]),
    }
}

fn main() {
    use cobol_to_out::programs::*;
    let name = std::env::args().nth(1).unwrap_or_default();
    macro_rules! pick {
        ($($m:ident)*) => { match name.as_str() { $(stringify!($m) => { $m::set_sql_handler(sql); print!("{}", $m::run()) })* _ => std::process::exit(2) } };
    }
    pick!(sql1 sql2 sql3 sql4 sql5 sql6 sql7);
}
```
