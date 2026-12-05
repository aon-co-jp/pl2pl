//! EXEC SQL の実行先: MySQL / MariaDB / TiDB(mysql クレート)。環境変数 DATABASE_URL(mysql://利用者:パスワード@ホスト:ポート/名前)。
//! 1回の呼び出しが1つのまとまり: 正常に終われば COMMIT、異常終了なら ROLLBACK。プログラム中の COMMIT / ROLLBACK も有効。
//! 表を作る・消す文は、データベースの仕様でその時点で確定します。
use mysql::{prelude::Queryable, Conn, Opts, Params, Value};
use std::cell::RefCell;

/// NULL を表す文字列(変換後のプログラムの SQL_NULL と同じ)
const SQL_NULL: &str = "\u{0}NULL";

pub type Handler = fn(&str, Vec<String>) -> (i64, Vec<Vec<String>>);

struct Session {
    connection: Conn,
    open: bool,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

fn connect() -> Result<Session, String> {
    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set".to_string())?;
    // 失敗の内容に接続先(パスワードを含む)を出さない
    let options = Opts::from_url(&url).map_err(|_| "DATABASE_URL is not a mysql:// URL".to_string())?;
    let connection = Conn::new(options).map_err(|e| e.to_string())?;
    Ok(Session { connection, open: false })
}

impl Session {
    fn finish(&mut self, statement: &str) -> mysql::Result<()> {
        if self.open {
            self.connection.query_drop(statement)?;
            self.open = false;
        }
        Ok(())
    }

    fn execute(&mut self, sql: &str, params: Vec<String>) -> mysql::Result<Vec<Vec<String>>> {
        let head = sql.split_whitespace().next().unwrap_or("").trim_end_matches(';').to_ascii_uppercase();
        match head.as_str() {
            "COMMIT" | "ROLLBACK" => return self.finish(&head).map(|()| vec![]),
            "BEGIN" => return Ok(vec![]), // まとまりは自動で始まる
            _ => {}
        }
        if !self.open {
            self.connection.query_drop("START TRANSACTION")?;
            self.open = true;
        }
        let params = if params.is_empty() {
            Params::Empty
        } else {
            Params::Positional(params.into_iter().map(|p| if p == SQL_NULL { Value::NULL } else { Value::from(p) }).collect())
        };
        let mut found = vec![];
        for row in self.connection.exec_iter(sql, params)? {
            found.push(row?.unwrap().into_iter().map(text).collect());
        }
        Ok(found)
    }
}

fn text(value: Value) -> String {
    match value {
        Value::NULL => SQL_NULL.to_string(),
        Value::Bytes(v) => String::from_utf8_lossy(&v).into_owned(),
        Value::Int(v) => v.to_string(),
        Value::UInt(v) => v.to_string(),
        Value::Float(v) => format!("{v:?}"),
        Value::Double(v) => format!("{v:?}"),
        other => other.as_sql(true).trim_matches('\'').to_string(), // 日付と時刻
    }
}

fn call(sql: &str, params: Vec<String>) -> (i64, Vec<Vec<String>>) {
    SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            match connect() {
                Ok(session) => *slot = Some(session),
                Err(error) => {
                    eprintln!("SQL failed: {error}");
                    return (-1, vec![]);
                }
            }
        }
        match slot.as_mut().map(|s| s.execute(sql, params)) {
            Some(Ok(rows)) => (0, rows),
            Some(Err(error)) => {
                eprintln!("SQL failed: {error}");
                (-1, vec![])
            }
            None => (-1, vec![]),
        }
    })
}

/// 呼び出しの終わりに接続を閉じる。COMMIT されていなければ(異常終了なら)データベースが取り消す。
struct Unit;

impl Drop for Unit {
    fn drop(&mut self) {
        SESSION.with(|slot| slot.borrow_mut().take());
    }
}

/// プログラムを1つのまとまりとして実行する。
pub fn unit(register: fn(Handler), run: fn() -> String) -> String {
    register(call);
    let _unit = Unit;
    let output = run();
    SESSION.with(|slot| {
        if let Some(session) = slot.borrow_mut().as_mut() {
            if let Err(error) = session.finish("COMMIT") {
                panic!("COMMIT failed: {error}");
            }
        }
    });
    output
}
