//! EXEC SQL の実行先: MySQL / MariaDB / TiDB(mysql クレート)。環境変数 DATABASE_URL(mysql://利用者:パスワード@ホスト:ポート/名前)。
//! 1回の呼び出しが1つのまとまり: 正常に終われば COMMIT、異常終了なら ROLLBACK。プログラム中の COMMIT / ROLLBACK も有効。
//! 表を作る・消す文は、データベースの仕様でその時点で確定します。
//! 暗号化(TLS)は DATABASE_URL の末尾の ?sslmode=require(ssl-mode=REQUIRED も可)で使い、指定が無いか disable なら使わない。
//! TLS を使うときは証明書と名前を必ず確かめる(信頼先は OS の設定。自己署名なら Linux では SSL_CERT_FILE で指定)。
use mysql::{prelude::Queryable, Conn, Opts, OptsBuilder, Params, SslOpts, Value};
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
    let (url, tls) = tls_mode(&url)?;
    let options = Opts::from_url(&url).map_err(|_| "DATABASE_URL is not a mysql:// URL".to_string())?;
    let mut options = OptsBuilder::from_opts(options);
    if tls {
        // 手元の接続でソケットに切り替わると暗号化されないので、TCP のままにする
        options = options.prefer_socket(false).ssl_opts(SslOpts::default());
    }
    let connection = Conn::new(options).map_err(|e| e.to_string())?;
    Ok(Session { connection, open: false })
}

/// DATABASE_URL から暗号化の指定(sslmode / ssl-mode)を取り出し、残りの URL と「暗号化するか」を返す。
fn tls_mode(url: &str) -> Result<(String, bool), String> {
    let Some((base, query)) = url.split_once('?') else { return Ok((url.to_string(), false)) };
    let (mut tls, mut rest) = (false, vec![]);
    for pair in query.split('&') {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        if !key.eq_ignore_ascii_case("sslmode") && !key.eq_ignore_ascii_case("ssl-mode") {
            rest.push(pair);
            continue;
        }
        tls = match value.to_ascii_lowercase().replace('_', "-").as_str() {
            "disable" | "disabled" => false,
            "require" | "required" | "verify-full" | "verify-identity" => true,
            // 分からない指定は、暗号化なしにせず止める
            _ => return Err("sslmode in DATABASE_URL must be disable or require".to_string()),
        };
    }
    let url = if rest.is_empty() { base.to_string() } else { format!("{base}?{}", rest.join("&")) };
    Ok((url, tls))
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
        Value::Time(negative, days, hours, minutes, seconds, micros) => time(negative, days * 24 + u32::from(hours), minutes, seconds, micros),
        other => other.as_sql(true).trim_matches('\'').to_string(), // 日付
    }
}

/// TIME を `時:分:秒` にする(時は2桁以上。端数があれば6桁を足す)。
fn time(negative: bool, hours: u32, minutes: u8, seconds: u8, micros: u32) -> String {
    let mut out = format!("{}{hours:02}:{minutes:02}:{seconds:02}", if negative { "-" } else { "" });
    if micros != 0 {
        out.push_str(&format!(".{micros:06}"));
    }
    out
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!(text(Value::Time(false, 0, 9, 5, 0, 0)), "09:05:00");
        assert_eq!(text(Value::Time(true, 2, 1, 0, 7, 5)), "-49:00:07.000005");
    }

    #[test]
    fn tls_setting() {
        assert_eq!(tls_mode("mysql://u@h/d"), Ok(("mysql://u@h/d".into(), false)));
        assert_eq!(tls_mode("mysql://u@h/d?sslmode=require"), Ok(("mysql://u@h/d".into(), true)));
        assert_eq!(tls_mode("mysql://u@h/d?ssl-mode=REQUIRED&prefer_socket=false"), Ok(("mysql://u@h/d?prefer_socket=false".into(), true)));
        assert_eq!(tls_mode("mysql://u@h/d?ssl-mode=DISABLED"), Ok(("mysql://u@h/d".into(), false)));
        assert!(tls_mode("mysql://u@h/d?sslmode=prefer").is_err());
    }
}
