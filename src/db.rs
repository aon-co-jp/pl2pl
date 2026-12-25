//! `--db` で選べるデータベースの対応表。接続の方式(JDBC・SQLAlchemy・sqlx)と、例のスキーマをここにまとめる。
//! JDBC の版は 2026-12-05 に Maven Central の maven-metadata.xml で確認した。実データベースへの接続は未確認。

pub struct Db {
    pub name: &'static str,
    /// Java: (groupId, artifactId, version, ドライバーのクラス名, DB_URL の例)
    pub jdbc: (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ),
    /// Python: (requirements に足す行, DATABASE_URL の例)
    pub python: (&'static str, &'static str),
    /// Rust の sqlx の feature。sqlx が対応していない DB は None
    pub sqlx: Option<&'static str>,
    /// PostgreSQL の通信方式(文字列の引数の型をサーバーに決めさせる)
    pub postgres_wire: bool,
    pub schema: &'static str,
}

const MYSQL_SCHEMA: &str = "-- COBOL のプログラムの実行記録(例)。必要に応じて直してください。\nCREATE TABLE IF NOT EXISTS program_runs (\n  id BIGINT PRIMARY KEY AUTO_INCREMENT,\n  program VARCHAR(64) NOT NULL,\n  output TEXT,\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";
const SQLITE_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id INTEGER PRIMARY KEY AUTOINCREMENT,\n  program TEXT NOT NULL,\n  output TEXT,\n  ran_at TEXT DEFAULT CURRENT_TIMESTAMP\n);\n";
const PG_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id BIGSERIAL PRIMARY KEY,\n  program VARCHAR(64) NOT NULL,\n  output TEXT,\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";
const ORACLE_SCHEMA: &str = "CREATE TABLE program_runs (\n  id NUMBER GENERATED ALWAYS AS IDENTITY PRIMARY KEY,\n  program VARCHAR2(64) NOT NULL,\n  output CLOB,\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";
const SQLSERVER_SCHEMA: &str = "IF OBJECT_ID('program_runs') IS NULL\nCREATE TABLE program_runs (\n  id BIGINT IDENTITY(1,1) PRIMARY KEY,\n  program NVARCHAR(64) NOT NULL,\n  output NVARCHAR(MAX),\n  ran_at DATETIME2 DEFAULT SYSUTCDATETIME()\n);\n";
const DB2_SCHEMA: &str = "CREATE TABLE program_runs (\n  id BIGINT NOT NULL GENERATED ALWAYS AS IDENTITY PRIMARY KEY,\n  program VARCHAR(64) NOT NULL,\n  output CLOB,\n  ran_at TIMESTAMP DEFAULT CURRENT TIMESTAMP\n);\n";
const SNOWFLAKE_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id BIGINT AUTOINCREMENT PRIMARY KEY,\n  program VARCHAR(64) NOT NULL,\n  output VARCHAR,\n  ran_at TIMESTAMP_NTZ DEFAULT CURRENT_TIMESTAMP()\n);\n";
const REDSHIFT_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS program_runs (\n  id BIGINT IDENTITY(1,1) PRIMARY KEY,\n  program VARCHAR(64) NOT NULL,\n  output VARCHAR(65535),\n  ran_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP\n);\n";

const PG_DRIVER: (&str, &str, &str, &str) = (
    "org.postgresql",
    "postgresql",
    "42.7.15",
    "org.postgresql.Driver",
);
const MYSQL_DRIVER: (&str, &str, &str, &str) = (
    "com.mysql",
    "mysql-connector-j",
    "26.10.0",
    "com.mysql.cj.jdbc.Driver",
);
const PSYCOPG: &str = "sqlalchemy>=2,<3\npsycopg[binary]>=3.2,<4\n";
const PYMYSQL: &str = "sqlalchemy>=2,<3\npymysql>=1.1,<2\n";

const fn pg(
    name: &'static str,
    jdbc_url: &'static str,
    python: &'static str,
    python_url: &'static str,
) -> Db {
    Db {
        name,
        jdbc: (PG_DRIVER.0, PG_DRIVER.1, PG_DRIVER.2, PG_DRIVER.3, jdbc_url),
        python: (python, python_url),
        sqlx: Some("postgres"),
        postgres_wire: true,
        schema: PG_SCHEMA,
    }
}

const fn mysql(name: &'static str, jdbc_url: &'static str, python_url: &'static str) -> Db {
    Db {
        name,
        jdbc: (
            MYSQL_DRIVER.0,
            MYSQL_DRIVER.1,
            MYSQL_DRIVER.2,
            MYSQL_DRIVER.3,
            jdbc_url,
        ),
        python: (PYMYSQL, python_url),
        sqlx: Some("mysql"),
        postgres_wire: false,
        schema: MYSQL_SCHEMA,
    }
}

pub const ALL: &[Db] = &[
    mysql(
        "mysql",
        "jdbc:mysql://127.0.0.1:3306/app",
        "mysql+pymysql://user:password@127.0.0.1:3306/app",
    ),
    Db {
        name: "mariadb",
        jdbc: (
            "org.mariadb.jdbc",
            "mariadb-java-client",
            "3.5.11",
            "org.mariadb.jdbc.Driver",
            "jdbc:mariadb://127.0.0.1:3306/app",
        ),
        python: (PYMYSQL, "mysql+pymysql://user:password@127.0.0.1:3306/app"),
        sqlx: Some("mysql"),
        postgres_wire: false,
        schema: MYSQL_SCHEMA,
    },
    mysql(
        "tidb",
        "jdbc:mysql://127.0.0.1:4000/app",
        "mysql+pymysql://user:password@127.0.0.1:4000/app",
    ),
    pg(
        "postgres",
        "jdbc:postgresql://127.0.0.1:5432/app",
        PSYCOPG,
        "postgresql+psycopg://user:password@127.0.0.1:5432/app",
    ),
    pg(
        "cockroachdb",
        "jdbc:postgresql://127.0.0.1:26257/app",
        "sqlalchemy>=2,<3\nsqlalchemy-cockroachdb>=2,<3\npsycopg[binary]>=3.2,<4\n",
        "cockroachdb+psycopg://user:password@127.0.0.1:26257/app",
    ),
    pg(
        "yugabytedb",
        "jdbc:postgresql://127.0.0.1:5433/app",
        PSYCOPG,
        "postgresql+psycopg://user:password@127.0.0.1:5433/app",
    ),
    pg(
        "aruaru-db",
        "jdbc:postgresql://127.0.0.1:5433/app",
        PSYCOPG,
        "postgresql+psycopg://user:password@127.0.0.1:5433/app",
    ),
    Db {
        name: "redshift",
        jdbc: (
            "com.amazon.redshift",
            "redshift-jdbc42",
            "2.3.0",
            "com.amazon.redshift.jdbc42.Driver",
            "jdbc:redshift://CLUSTER.REGION.redshift.amazonaws.com:5439/app",
        ),
        python: (
            PSYCOPG,
            "postgresql+psycopg://user:password@CLUSTER.REGION.redshift.amazonaws.com:5439/app",
        ),
        sqlx: None,
        postgres_wire: true,
        schema: REDSHIFT_SCHEMA,
    },
    Db {
        name: "sqlite",
        jdbc: (
            "org.xerial",
            "sqlite-jdbc",
            "3.54.1.0",
            "org.sqlite.JDBC",
            "jdbc:sqlite:app.db",
        ),
        python: ("sqlalchemy>=2,<3\n", "sqlite:///app.db"),
        sqlx: Some("sqlite"),
        postgres_wire: false,
        schema: SQLITE_SCHEMA,
    },
    Db {
        name: "oracle",
        jdbc: (
            "com.oracle.database.jdbc",
            "ojdbc17",
            "23.26.4.0.0",
            "oracle.jdbc.OracleDriver",
            "jdbc:oracle:thin:@//127.0.0.1:1521/FREEPDB1",
        ),
        python: (
            "sqlalchemy>=2,<3\noracledb>=2\n",
            "oracle+oracledb://user:password@127.0.0.1:1521/?service_name=FREEPDB1",
        ),
        sqlx: None,
        postgres_wire: false,
        schema: ORACLE_SCHEMA,
    },
    Db {
        name: "sqlserver",
        jdbc: (
            "com.microsoft.sqlserver",
            "mssql-jdbc",
            "13.6.3.jre11",
            "com.microsoft.sqlserver.jdbc.SQLServerDriver",
            "jdbc:sqlserver://127.0.0.1:1433;databaseName=app;encrypt=true",
        ),
        python: (
            "sqlalchemy>=2,<3\npymssql>=2.3\n",
            "mssql+pymssql://user:password@127.0.0.1:1433/app",
        ),
        sqlx: None,
        postgres_wire: false,
        schema: SQLSERVER_SCHEMA,
    },
    Db {
        name: "db2",
        jdbc: (
            "com.ibm.db2",
            "jcc",
            "12.1.5.0",
            "com.ibm.db2.jcc.DB2Driver",
            "jdbc:db2://127.0.0.1:50000/app",
        ),
        python: (
            "sqlalchemy>=2,<3\nibm_db_sa>=0.4\n",
            "db2+ibm_db://user:password@127.0.0.1:50000/app",
        ),
        sqlx: None,
        postgres_wire: false,
        schema: DB2_SCHEMA,
    },
    Db {
        name: "snowflake",
        jdbc: (
            "net.snowflake",
            "snowflake-jdbc",
            "4.4.1",
            "net.snowflake.client.api.driver.SnowflakeDriver",
            "jdbc:snowflake://ACCOUNT.snowflakecomputing.com/?db=APP&schema=PUBLIC",
        ),
        python: (
            "snowflake-sqlalchemy>=1.7\n",
            "snowflake://user:password@ACCOUNT/APP/PUBLIC",
        ),
        sqlx: None,
        postgres_wire: false,
        schema: SNOWFLAKE_SCHEMA,
    },
];

pub fn get(name: &str) -> Option<&'static Db> {
    ALL.iter().find(|d| d.name == name)
}

/// `--db` に指定できる名前(none を含む)。
pub fn names() -> String {
    std::iter::once("none")
        .chain(ALL.iter().map(|d| d.name))
        .collect::<Vec<_>>()
        .join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_database_has_complete_settings() {
        for d in ALL {
            assert!(
                d.jdbc.4.starts_with("jdbc:")
                    && d.python.1.contains("://")
                    && d.schema.contains("program_runs"),
                "{}",
                d.name
            );
            assert_eq!(ALL.iter().filter(|x| x.name == d.name).count(), 1);
        }
        assert!(
            get("oracle").unwrap().sqlx.is_none()
                && get("aruaru-db").unwrap().postgres_wire
                && get("nope").is_none()
        );
    }
}
