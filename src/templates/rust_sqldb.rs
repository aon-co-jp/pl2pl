//! EXEC SQL の実行先: SQLite(rusqlite)。環境変数 COBOL_SQL_DB のファイル、無ければ呼び出しごとのメモリ上。
//! 1回の呼び出しが1つのまとまり: 正常に終われば COMMIT、異常終了なら ROLLBACK。プログラム中の COMMIT / ROLLBACK も有効。
use rusqlite::{params_from_iter, types::ValueRef, Connection};
use std::cell::RefCell;

/// NULL を表す文字列(変換後のプログラムの SQL_NULL と同じ)
const SQL_NULL: &str = "\u{0}NULL";

pub type Handler = fn(&str, Vec<String>) -> (i64, Vec<Vec<String>>);

thread_local! {
    static CONNECTION: RefCell<Option<Connection>> = const { RefCell::new(None) };
}

fn open() -> rusqlite::Result<Connection> {
    let path = std::env::var("COBOL_SQL_DB").unwrap_or_else(|_| ":memory:".to_string());
    let connection = Connection::open(path)?;
    connection.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(connection)
}

fn finish(connection: &Connection, statement: &str) -> rusqlite::Result<()> {
    if connection.is_autocommit() {
        Ok(())
    } else {
        connection.execute_batch(statement)
    }
}

fn execute(connection: &Connection, sql: &str, params: &[String]) -> rusqlite::Result<Vec<Vec<String>>> {
    let head = sql.split_whitespace().next().unwrap_or("").trim_end_matches(';').to_ascii_uppercase();
    match head.as_str() {
        "COMMIT" | "ROLLBACK" => return finish(connection, &head).map(|()| vec![]),
        "BEGIN" => return Ok(vec![]), // まとまりは自動で始まる
        _ => {}
    }
    if connection.is_autocommit() {
        connection.execute_batch("BEGIN")?;
    }
    let mut statement = connection.prepare(sql)?;
    let columns = statement.column_count();
    let values = params_from_iter(params.iter().map(|p| (p != SQL_NULL).then_some(p)));
    if columns == 0 {
        statement.execute(values)?;
        return Ok(vec![]);
    }
    let mut rows = statement.query(values)?;
    let mut found = vec![];
    while let Some(row) = rows.next()? {
        let mut record = vec![];
        for i in 0..columns {
            record.push(match row.get_ref(i)? {
                ValueRef::Null => SQL_NULL.to_string(),
                ValueRef::Integer(v) => v.to_string(),
                ValueRef::Real(v) => format!("{v:?}"),
                ValueRef::Text(v) | ValueRef::Blob(v) => String::from_utf8_lossy(v).into_owned(),
            });
        }
        found.push(record);
    }
    Ok(found)
}

fn call(sql: &str, params: Vec<String>) -> (i64, Vec<Vec<String>>) {
    CONNECTION.with(|slot| {
        let mut slot = slot.borrow_mut();
        let result = match &*slot {
            Some(connection) => execute(connection, sql, &params),
            None => open().and_then(|connection| execute(slot.insert(connection), sql, &params)),
        };
        match result {
            Ok(rows) => (0, rows),
            Err(error) => {
                eprintln!("SQL failed: {error}");
                (-1, vec![])
            }
        }
    })
}

/// 呼び出しの終わりに接続を閉じる。COMMIT されていなければ(異常終了なら)閉じるときに取り消される。
struct Unit;

impl Drop for Unit {
    fn drop(&mut self) {
        CONNECTION.with(|slot| slot.borrow_mut().take());
    }
}

/// プログラムを1つのまとまりとして実行する。
pub fn unit(register: fn(Handler), run: fn() -> String) -> String {
    register(call);
    let _unit = Unit;
    let output = run();
    CONNECTION.with(|slot| {
        if let Some(connection) = &*slot.borrow() {
            if let Err(error) = finish(connection, "COMMIT") {
                panic!("COMMIT failed: {error}");
            }
        }
    });
    output
}
