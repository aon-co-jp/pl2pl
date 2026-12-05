//! EXEC SQL の実行先: PostgreSQL / CockroachDB / YugabyteDB(postgres クレート)。環境変数 DATABASE_URL(postgres://利用者:パスワード@ホスト:ポート/名前)。
//! 値はサーバー側の引数として渡す(SQL の文には埋め込まない)。
//! 暗号化(TLS)は接続先の sslmode に従う: disable は使わない、require は必須、指定が無ければサーバーが対応していれば使う。
//! TLS を使うときは証明書と名前を必ず確かめる(信頼先は OS の設定。自己署名なら SSL_CERT_FILE などで指定するか sslmode=disable)。
//! 1回の呼び出しが1つのまとまり: 正常に終われば COMMIT、異常終了なら ROLLBACK。プログラム中の COMMIT / ROLLBACK も有効。
use postgres::types::{private::BytesMut, to_sql_checked, Format, FromSql, IsNull, ToSql, Type};
use postgres::Client;
use postgres_native_tls::MakeTlsConnector;
use std::cell::RefCell;
use std::error::Error;

/// NULL を表す文字列(変換後のプログラムの SQL_NULL と同じ)
const SQL_NULL: &str = "\u{0}NULL";

pub type Handler = fn(&str, Vec<String>) -> (i64, Vec<Vec<String>>);

/// 文字列のまま送る引数。型はサーバーが決める。
#[derive(Debug)]
struct Text(Option<String>);

impl ToSql for Text {
    fn to_sql(&self, _: &Type, out: &mut BytesMut) -> Result<IsNull, Box<dyn Error + Sync + Send>> {
        match &self.0 {
            Some(v) => {
                out.extend_from_slice(v.as_bytes());
                Ok(IsNull::No)
            }
            None => Ok(IsNull::Yes),
        }
    }
    fn accepts(_: &Type) -> bool {
        true
    }
    fn encode_format(&self, _: &Type) -> Format {
        Format::Text
    }
    to_sql_checked!();
}

/// 結果の1項目を文字列にする。
struct Shown(String);

impl<'a> FromSql<'a> for Shown {
    fn from_sql(ty: &Type, raw: &'a [u8]) -> Result<Self, Box<dyn Error + Sync + Send>> {
        Ok(Shown(match *ty {
            Type::INT2 => i16::from_sql(ty, raw)?.to_string(),
            Type::INT4 => i32::from_sql(ty, raw)?.to_string(),
            Type::INT8 => i64::from_sql(ty, raw)?.to_string(),
            Type::FLOAT4 => format!("{:?}", f32::from_sql(ty, raw)?),
            Type::FLOAT8 => format!("{:?}", f64::from_sql(ty, raw)?),
            Type::BOOL => (if bool::from_sql(ty, raw)? { "1" } else { "0" }).to_string(),
            Type::NUMERIC => numeric(raw).ok_or("unsupported numeric value")?,
            Type::DATE => date(i32::from_be_bytes(raw.try_into()?) as i64),
            Type::TIMESTAMP => timestamp(i64::from_be_bytes(raw.try_into()?)),
            Type::TIME => time(i64::from_be_bytes(raw.try_into()?)),
            Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME | Type::UNKNOWN => String::from_utf8_lossy(raw).into_owned(),
            _ => return Err(format!("column type {ty} is not supported").into()),
        }))
    }
    fn from_sql_null(_: &Type) -> Result<Self, Box<dyn Error + Sync + Send>> {
        Ok(Shown(SQL_NULL.to_string()))
    }
    fn accepts(_: &Type) -> bool {
        true
    }
}

/// NUMERIC の通信形式(1万進数)を10進の文字列にする。NaN と無限大は None。
fn numeric(raw: &[u8]) -> Option<String> {
    let word = |i: usize| raw.get(i * 2..i * 2 + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let (count, weight, sign, scale) = (word(0)? as usize, word(1)? as i16 as i64, word(2)?, word(3)? as usize);
    if sign != 0 && sign != 0x4000 {
        return None;
    }
    let digit = |i: i64| if i >= 0 && (i as usize) < count { word(4 + i as usize).unwrap_or(0) } else { 0 };
    let mut out = String::from(if sign == 0x4000 { "-" } else { "" });
    if weight < 0 {
        out.push('0');
    } else {
        out.push_str(&digit(0).to_string());
        for i in 1..=weight {
            out.push_str(&format!("{:04}", digit(i)));
        }
    }
    if scale > 0 {
        let fraction: String = (1..=scale.div_ceil(4) as i64).map(|i| format!("{:04}", digit(weight + i))).collect();
        out.push('.');
        out.push_str(&fraction[..scale]);
    }
    Some(out)
}

/// 2000-01-01 からの日数を `年-月-日` にする。
fn date(days: i64) -> String {
    let z = days + 10957 + 719468; // 0000-03-01 からの日数
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{month:02}-{day:02}", yoe + era * 400 + i64::from(month <= 2))
}

/// 0時からのマイクロ秒を `時:分:秒` にする(端数があれば6桁を足す)。
fn time(micros: i64) -> String {
    let seconds = micros / 1_000_000;
    let mut out = format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60);
    if micros % 1_000_000 != 0 {
        out.push_str(&format!(".{:06}", micros % 1_000_000));
    }
    out
}

/// 2000-01-01 00:00:00 からのマイクロ秒を `年-月-日 時:分:秒` にする(端数があれば6桁を足す)。
fn timestamp(micros: i64) -> String {
    let seconds = micros.div_euclid(1_000_000);
    let (day, rest) = (seconds.div_euclid(86400), seconds.rem_euclid(86400));
    let mut out = format!("{} {:02}:{:02}:{:02}", date(day), rest / 3600, rest / 60 % 60, rest % 60);
    let fraction = micros.rem_euclid(1_000_000);
    if fraction != 0 {
        out.push_str(&format!(".{fraction:06}"));
    }
    out
}

/// 引数の `?` を `$1` の形にする。文字列の中の `?` はそのまま。
fn numbered(sql: &str) -> String {
    let (mut out, mut quote, mut n) = (String::new(), None, 0);
    for c in sql.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => quote = Some(c),
            None if c == '?' => {
                n += 1;
                out.push_str(&format!("${n}"));
                continue;
            }
            None => {}
        }
        out.push(c);
    }
    out
}

struct Session {
    client: Client,
    open: bool,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
}

fn connect() -> Result<Session, String> {
    let url = std::env::var("DATABASE_URL").map_err(|_| "DATABASE_URL is not set".to_string())?;
    // 失敗の内容に接続先(パスワードを含む)を出さない
    let config: postgres::Config = url.parse().map_err(|_| "DATABASE_URL is not a postgres:// URL".to_string())?;
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    let client = config.connect(MakeTlsConnector::new(tls)).map_err(|e| {
        // 原因(証明書など)まで記録する
        let mut text = e.to_string();
        let mut cause = e.source();
        while let Some(c) = cause {
            text.push_str(&format!(": {c}"));
            cause = c.source();
        }
        text
    })?;
    Ok(Session { client, open: false })
}

impl Session {
    fn finish(&mut self, statement: &str) -> Result<(), postgres::Error> {
        if self.open {
            self.client.batch_execute(statement)?;
            self.open = false;
        }
        Ok(())
    }

    fn execute(&mut self, sql: &str, params: Vec<String>) -> Result<Vec<Vec<String>>, postgres::Error> {
        let head = sql.split_whitespace().next().unwrap_or("").trim_end_matches(';').to_ascii_uppercase();
        match head.as_str() {
            "COMMIT" | "ROLLBACK" => return self.finish(&head).map(|()| vec![]),
            "BEGIN" => return Ok(vec![]), // まとまりは自動で始まる
            _ => {}
        }
        if !self.open {
            self.client.batch_execute("BEGIN")?;
            self.open = true;
        }
        let values: Vec<Text> = params.into_iter().map(|p| Text((p != SQL_NULL).then_some(p))).collect();
        let refs: Vec<&(dyn ToSql + Sync)> = values.iter().map(|v| v as &(dyn ToSql + Sync)).collect();
        let mut found = vec![];
        for row in self.client.query(numbered(sql).as_str(), &refs)? {
            let mut record = vec![];
            for i in 0..row.len() {
                record.push(row.try_get::<_, Shown>(i)?.0);
            }
            found.push(record);
        }
        Ok(found)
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
                eprintln!("SQL failed: {error}: {}", error.as_db_error().map_or("", |d| d.message()));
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
    fn dates() {
        assert_eq!((date(0), date(-1), date(59), date(9835)), ("2000-01-01".into(), "1999-12-31".into(), "2000-02-29".into(), "2026-12-05".into()));
        assert_eq!(timestamp(9835 * 86_400_000_000 + 49_530_000_000), "2026-12-05 13:45:30");
        assert_eq!(timestamp(-1), "1999-12-31 23:59:59.999999");
        assert_eq!((time(0), time(32_700_000_000), time(86_399_000_001)), ("00:00:00".into(), "09:05:00".into(), "23:59:59.000001".into()));
    }

    #[test]
    fn placeholders_and_numeric() {
        assert_eq!(numbered("SELECT '?' FROM t WHERE a = ? AND b = ?"), "SELECT '?' FROM t WHERE a = $1 AND b = $2");
        // -12345.50 / 0.0007 / 0
        let wire = |words: &[u16]| words.iter().flat_map(|w| w.to_be_bytes()).collect::<Vec<u8>>();
        assert_eq!(numeric(&wire(&[3, 1, 0x4000, 2, 1, 2345, 5000])).as_deref(), Some("-12345.50"));
        assert_eq!(numeric(&wire(&[1, 0xffff, 0, 4, 7])).as_deref(), Some("0.0007"));
        assert_eq!(numeric(&wire(&[0, 0, 0, 0])).as_deref(), Some("0"));
    }
}
