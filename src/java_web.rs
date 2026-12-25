//! COBOL → Java の出力先。`--backend java`(JDK だけのアプリ。cobol_to の出力そのまま)と
//! `--backend java-servlet`(Servlet + JSP + HTML5/CSS3 + Bootstrap の WAR。画面は `jsp` か `react-ts`、DB は JDBC)。
//! 呼び出しは Connect 単純呼び出し(POST /cobol_to.Program/Run)だけで、REST は作らない。
use crate::stack::Stack;
use std::path::Path;

macro_rules! template {
    ($name:literal) => {
        include_str!(concat!("templates/javaweb/", $name))
    };
}

/// 生成された Server.java の登録表から (プログラム名, クラス名) を取り出す。
pub fn programs(server_java: &str) -> Vec<(String, String)> {
    let re = regex::Regex::new(r#"Map\.entry\("([A-Za-z0-9_]+)", (\w+)::run\)"#).unwrap();
    re.captures_iter(server_java)
        .map(|c| (c[1].to_string(), c[2].to_string()))
        .collect()
}

/// cobol_to の Java 出力(`dir`)を、選んだ組み合わせの Servlet アプリに組み替える。書いたファイル数を返す。
pub fn scaffold_servlet(dir: &Path, st: &Stack) -> std::io::Result<usize> {
    let old = dir.join("src").join("cobolto");
    let found = programs(&std::fs::read_to_string(old.join("Server.java"))?);
    let java = dir.join("src/main/java");
    std::fs::create_dir_all(java.join("cobolto"))?;
    let mut sql_classes = vec![];
    let mut written = 0;
    for (_, class) in &found {
        let from = old.join(format!("{class}.java"));
        let text = std::fs::read_to_string(&from)?;
        if text.contains("setSqlHandler(") {
            sql_classes.push(class.clone());
        }
        std::fs::write(java.join("cobolto").join(format!("{class}.java")), text)?;
        std::fs::remove_file(from)?;
        written += 1;
    }
    std::fs::remove_file(old.join("Server.java"))?;
    let _ = std::fs::remove_dir(&old);

    let mut put = |path: &str, text: String| -> std::io::Result<()> {
        let to = dir.join(path);
        std::fs::create_dir_all(to.parent().unwrap_or(dir))?;
        std::fs::write(to, text)?;
        written += 1;
        Ok(())
    };
    let entries: Vec<String> = found
        .iter()
        .map(|(name, class)| format!("        Map.entry({name:?}, cobolto.{class}::run)"))
        .collect();
    put(
        "src/main/java/app/Programs.java",
        template!("Programs.java").replace("__ENTRIES__", &entries.join(",\n")),
    )?;
    put(
        "src/main/java/app/RunServlet.java",
        template!("RunServlet.java").to_string(),
    )?;
    put(
        "src/main/java/app/PageServlet.java",
        template!("PageServlet.java").to_string(),
    )?;
    put(
        "src/main/java/app/SafetyFilter.java",
        template!("SafetyFilter.java").to_string(),
    )?;
    let react = st.frontend == "react-ts";
    let page = if react {
        template!("react.jsp")
    } else {
        template!("index.jsp")
    };
    put("src/main/webapp/WEB-INF/views/index.jsp", page.to_string())?;
    put(
        "src/main/webapp/css/style.css",
        template!("style.css").to_string(),
    )?;
    if react {
        for (path, text) in [
            ("frontend/package.json", template!("package.json")),
            ("frontend/tsconfig.json", template!("tsconfig.json")),
            ("frontend/vite.config.ts", template!("vite.config.ts")),
            ("frontend/src/main.tsx", template!("main.tsx")),
            ("frontend/src/App.tsx", template!("App.tsx")),
        ] {
            put(path, text.to_string())?;
        }
    } else {
        put("src/main/webapp/js/app.js", template!("app.js").to_string())?;
    }
    let mut dependency = String::new();
    let mut setup = String::new();
    if let Some(d) = crate::db::get(&st.db) {
        let (group, artifact, version, class, url) = d.jdbc;
        dependency = format!("\n    <dependency>\n      <groupId>{group}</groupId>\n      <artifactId>{artifact}</artifactId>\n      <version>{version}</version>\n      <scope>runtime</scope>\n    </dependency>");
        let bind = if d.postgres_wire {
            "p.setObject(i + 1, params[i], Types.OTHER);"
        } else {
            "p.setString(i + 1, params[i]);"
        };
        put(
            "src/main/java/app/Db.java",
            template!("Db.java").replace("__BIND__", bind),
        )?;
        let register: String = sql_classes
            .iter()
            .map(|c| format!("        cobolto.{c}.setSqlHandler(Db::call);\n"))
            .collect();
        put(
            "src/main/java/app/DbSetup.java",
            template!("DbSetup.java")
                .replace("__DRIVER__", class)
                .replace("        // __REGISTER__\n", &register),
        )?;
        setup = format!("\n\n## DB ({}) / Database\n\n環境変数 `DB_URL`(例 `{url}`)・`DB_USER`・`DB_PASSWORD` を設定してから起動します。未設定なら EXEC SQL は SQLCODE=-1。\nSet `DB_URL` (for example `{url}`), `DB_USER` and `DB_PASSWORD` before starting; without them EXEC SQL returns SQLCODE -1.\n文ごとに接続する自動コミットで、COMMIT / ROLLBACK のまとまりは保たれません。/ Each statement uses its own auto-commit connection; COMMIT / ROLLBACK units are not preserved.\n失敗したときの SQLCODE は、データベースの番号に負号を付けた値です(例: MySQL の文法エラーは -1064。Python・PHP の出力は -1)。/ On failure SQLCODE is the negated vendor error code (for example -1064 for a MySQL syntax error; the Python and PHP outputs give -1).\n", st.db);
    }
    put(
        "pom.xml",
        template!("pom.xml").replace("__DRIVER__", &dependency),
    )?;
    let front = if react {
        "```\ncd frontend\nnpm install\nnpm run build      # → src/main/webapp/app\ncd ..\n```\n\n"
    } else {
        ""
    };
    put("README.md", format!("# COBOL → Java Servlet + {} + Bootstrap\n\nJava 17 以上と Maven が要ります。/ Needs Java 17+ and Maven.\n\n{front}```\nmvn package        # → target/app.war (Tomcat 10.1+ / Jetty 12 ee10)\nmvn jetty:run      # → http://127.0.0.1:8080/\n```\n\n呼び出し / Call: `POST /cobol_to.Program/Run` `{{\"program\":\"名前\"}}`(Connect、REST なし / no REST)。本文は 64KiB まで、30 秒で打ち切り。\n{setup}", if react { "JSP + React (TypeScript)" } else { "JSP" }))?;
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servlet_app_is_built_from_the_java_output() {
        assert_eq!(
            programs("Map.entry(\"a_b\", PAB::run),\nMap.entry(\"c\", PC::run)"),
            [
                ("a_b".to_string(), "PAB".to_string()),
                ("c".to_string(), "PC".to_string())
            ]
        );
        let d = std::env::temp_dir().join(format!("pl2pl-javaweb-{}", std::process::id()));
        let src = d.join("src/cobolto");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("Server.java"), "Map.entry(\"pay\", PPay::run)").unwrap();
        std::fs::write(
            src.join("PPay.java"),
            "public static void setSqlHandler(SqlHandler h) {}",
        )
        .unwrap();
        let st = Stack::new("java-servlet", Some("react-ts"), Some("mysql")).unwrap();
        scaffold_servlet(&d, &st).unwrap();
        let read = |p: &str| std::fs::read_to_string(d.join(p)).unwrap();
        assert!(read("pom.xml").contains("mysql-connector-j"));
        assert!(read("src/main/java/app/DbSetup.java")
            .contains("cobolto.PPay.setSqlHandler(Db::call);"));
        assert!(read("src/main/java/app/Programs.java")
            .contains("Map.entry(\"pay\", cobolto.PPay::run)"));
        assert!(
            d.join("frontend/src/App.tsx").is_file()
                && d.join("src/main/java/cobolto/PPay.java").is_file()
                && !src.exists()
        );
        std::fs::remove_dir_all(&d).ok();
    }
}
