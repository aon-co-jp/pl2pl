"""EXEC SQL を環境変数 DATABASE_URL の接続(SQLAlchemy)で実行する。

DATABASE_URL が無ければ何も変えない(変換結果の標準の実行先 = sqlite3 のまま)。
1回の呼び出しが1つのまとまり: 正常に終われば COMMIT、例外なら ROLLBACK。プログラム中の COMMIT / ROLLBACK も有効。
"""
import logging
import os
import sys
import threading
from contextlib import contextmanager
from datetime import timedelta

log = logging.getLogger("sqldb")
_local = threading.local()
_engine = None


def named(sql: str, params: list) -> tuple[str, dict]:
    """`?` を SQLAlchemy の名前付き引数にする。文字列の中の `?` は残し、`:` は引数と解釈されないようにする。"""
    out, values, quote = [], {}, ""
    for c in sql:
        if c == ":":
            out.append("\\:")
            continue
        if quote:
            if c == quote:
                quote = ""
        elif c in "'\"":
            quote = c
        elif c == "?":
            name = f"p{len(values)}"
            values[name] = params[len(values)]
            out.append(":" + name)
            continue
        out.append(c)
    return "".join(out), values


def shown(value) -> str:
    """値を文字列にする。MySQL 系の TIME は timedelta で届くので `時:分:秒` の形にそろえる。"""
    if not isinstance(value, timedelta):
        return str(value)
    micros = value // timedelta(microseconds=1)
    sign, micros = ("-", -micros) if micros < 0 else ("", micros)
    seconds, fraction = divmod(micros, 1_000_000)
    text = f"{sign}{seconds // 3600:02}:{seconds // 60 % 60:02}:{seconds % 60:02}"
    return f"{text}.{fraction:06}" if fraction else text


def _connection():
    if getattr(_local, "conn", None) is None:
        _local.conn = _engine.connect()
    return _local.conn


def _handler(null: str):
    def run(sql: str, params: list) -> tuple[int, list]:
        from sqlalchemy import text

        try:
            conn = _connection()
            words = sql.split(None, 1)
            head = words[0].upper().rstrip(";") if words else ""
            if head == "COMMIT":
                conn.commit()
                return 0, []
            if head == "ROLLBACK":
                conn.rollback()
                return 0, []
            if head == "BEGIN":  # まとまりは自動で始まる
                return 0, []
            statement, values = named(sql, [None if x == null else x for x in params])
            result = conn.execute(text(statement), values)
            rows = [[null if v is None else shown(v) for v in r] for r in result.fetchall()] if result.returns_rows else []
            return 0, rows
        except Exception:
            log.exception("SQL failed")
            return -1, []

    return run


@contextmanager
def unit():
    ok = False
    try:
        yield
        ok = True
    finally:
        conn = getattr(_local, "conn", None)
        if conn is not None:
            _local.conn = None
            try:
                conn.commit() if ok else conn.rollback()
            finally:
                conn.close()


def install(programs) -> bool:
    """DATABASE_URL があれば、EXEC SQL を使うプログラムの実行先を差し替える。"""
    global _engine
    url = os.environ.get("DATABASE_URL")
    if not url:
        return False
    from sqlalchemy import create_engine

    # hide_parameters: 失敗の記録に値(個人情報など)を出さない
    _engine = create_engine(url, hide_parameters=True)
    for f in programs:
        module = sys.modules[f.__module__]
        if hasattr(module, "SQL_HANDLER"):
            module.SQL_HANDLER = _handler(module.SQL_NULL)
    return True
