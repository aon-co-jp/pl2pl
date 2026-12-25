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

/// `--frontend react-ts`: PHP・Laravel の出力に React の画面を足す。入口は web/ に組み立てたファイルを配る。
pub fn react(dir: &Path) -> std::io::Result<()> {
    let files = [
        ("frontend/index.html", include_str!("templates/react/index.html")),
        ("frontend/src/main.tsx", include_str!("templates/react/main.tsx")),
        ("frontend/src/App.tsx", include_str!("templates/react/App.tsx")),
        ("frontend/vite.config.ts", include_str!("templates/react/vite.config.ts")),
        ("frontend/package.json", include_str!("templates/javaweb/package.json")),
        ("frontend/tsconfig.json", include_str!("templates/javaweb/tsconfig.json")),
        ("web/index.html", "<!doctype html>\n<meta charset=\"utf-8\">\n<p>画面は未ビルドです。<code>cd frontend &amp;&amp; npm install &amp;&amp; npm run build</code> を実行してください。<br>The page is not built yet: run the command above.</p>\n"),
    ];
    for (path, text) in files {
        let to = dir.join(path);
        std::fs::create_dir_all(to.parent().unwrap_or(dir))?;
        std::fs::write(to, text)?;
    }
    let readme = dir.join("README.md");
    let text = std::fs::read_to_string(&readme)?;
    std::fs::write(readme, format!("{text}\n## 画面 (React) / Page\n\n```\ncd frontend && npm install && npm run build\n```\n\n`web/` に出力され、サーバーが `/` で配る。/ Builds into `web/`, served at `/`.\n"))
}

pub fn scaffold(dir: &Path, st: &Stack) -> std::io::Result<()> {
    let Some((name, port)) = driver(&st.db) else {
        return Ok(());
    };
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
        assert!(
            Stack::new("laravel", Some("react-ts"), None).is_ok()
                && Stack::new("php", Some("react-ts"), None).is_ok()
        );
        assert!(
            Stack::new("laravel", Some("bootstrap-ts"), None).is_err()
                && Stack::new("php", None, Some("mysql")).is_err()
        );
    }
}
