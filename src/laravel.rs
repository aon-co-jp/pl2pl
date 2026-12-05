//! `--backend laravel`: cobol_to の Laravel 出力に、`--db` で選んだ接続の設定例を足す。秘密は書かない。
use crate::stack::Stack;
use std::path::Path;

/// `--db` の名前 → Laravel の (ドライバー, ポート)。Laravel 標準に無い DB は None。
pub fn driver(db: &str) -> Option<(&'static str, u16)> {
    Some(match db {
        "mysql" => ("mysql", 3306),
        "mariadb" => ("mariadb", 3306),
        "tidb" => ("mysql", 4000),
        "postgres" => ("pgsql", 5432),
        "cockroachdb" => ("pgsql", 26257),
        "yugabytedb" | "aruaru-db" => ("pgsql", 5433),
        "redshift" => ("pgsql", 5439),
        "sqlite" => ("sqlite", 0),
        "sqlserver" => ("sqlsrv", 1433),
        _ => return None,
    })
}

pub fn scaffold(dir: &Path, st: &Stack) -> std::io::Result<()> {
    let Some((name, port)) = driver(&st.db) else { return Ok(()) };
    let env = if name == "sqlite" {
        "DB_CONNECTION=sqlite\n# DB_DATABASE=/absolute/path/to/app.sqlite\n".to_string()
    } else {
        format!("DB_CONNECTION={name}\nDB_HOST=127.0.0.1\nDB_PORT={port}\nDB_DATABASE=app\nDB_USERNAME=\nDB_PASSWORD=\n")
    };
    std::fs::write(dir.join(".env.example"), env)?;
    if let Some(d) = crate::db::get(&st.db) {
        std::fs::create_dir_all(dir.join("database"))?;
        std::fs::write(dir.join("database/schema.sql"), d.schema)?;
    }
    let readme = dir.join("README.md");
    let text = std::fs::read_to_string(&readme)?;
    std::fs::write(readme, format!("{text}\n## DB ({})\n\n`.env.example` を `.env` に写して接続先と利用者名・パスワードを記入する(`.env` はコミットしない)。表の例は `database/schema.sql`。実データベースへの接続は未確認。\nCopy `.env.example` to `.env` and fill in the connection and credentials (never commit `.env`). Example table: `database/schema.sql`. Connections to real databases are unverified.\n", st.db))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laravel_drivers() {
        assert_eq!(driver("cockroachdb"), Some(("pgsql", 26257)));
        assert!(driver("oracle").is_none() && driver("snowflake").is_none());
        assert!(Stack::new("laravel", None, Some("mysql")).is_ok());
        assert!(Stack::new("laravel", None, Some("oracle")).is_err());
        assert!(Stack::new("laravel", Some("react-ts"), None).is_err());
    }
}
