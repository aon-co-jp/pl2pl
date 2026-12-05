#!/usr/bin/env bash
# 本物のデータベースに対して、COBOL の EXEC SQL の見本を Python(FastAPI)と Laravel の出力で実行し、
# SQLite の既定の実行と同じ出力になることを確かめる。見本ごとにデータベースの表を全部消す。
# Run the COBOL EXEC SQL samples against a real database through the Python (FastAPI) and Laravel
# outputs and compare with the default SQLite run. All tables are dropped before each sample.
# Java(Servlet、JDBC)の出力も確かめる(JDBC_URL があるとき)。失敗の SQLCODE は DB ごとの番号なので -1 にそろえて比べる。
# The Java servlet (JDBC) output is checked too when JDBC_URL is set; negative SQLCODEs are vendor codes and are normalised to -1.
# env: DB (--db name), DATABASE_URL, JDBC_URL, DB_CONNECTION / DB_HOST / DB_PORT / DB_DATABASE / DB_USERNAME / DB_PASSWORD,
#      PL2PL, COBOL_TO, PYTHON, WORK / needs: python3 (venv), php, composer, curl; java and mvn for JDBC_URL
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
COBOL_TO=${COBOL_TO:-cobol_to}
PYTHON=${PYTHON:-python3}
WORK=${WORK:-$(mktemp -d)}
SAMPLES="$ROOT/converters/cobol_to/tests/samples"
URL_HTTP=http://127.0.0.1:8080
: "${DB:?}" "${DATABASE_URL:?}"
mkdir -p "$WORK/src"
cp "$SAMPLES"/sql*.cbl "$ROOT"/tests/samples/realdb/*.cbl "$WORK/src/"
"$COBOL_TO" --src "$WORK/src" --target fastapi --out "$WORK/base" >"$WORK/gen.log" 2>&1 || { tail -5 "$WORK/gen.log"; exit 1; }
"$PL2PL" web "$WORK/src" --backend fastapi --db "$DB" --out "$WORK/py" >"$WORK/gen-py.log" 2>&1 || { tail -5 "$WORK/gen-py.log"; exit 1; }
# 生成された requirements.txt だけで接続できることも確かめる
"$PYTHON" -m pip install --quiet -r "$WORK/py/cobol/requirements.txt" || exit 1

reset_db() {
  "$PYTHON" -c 'import os; from sqlalchemy import create_engine, MetaData
e = create_engine(os.environ["DATABASE_URL"]); m = MetaData()
with e.begin() as c:
    m.reflect(c); m.drop_all(c)'
}
expected() { PYTHONPATH="$WORK/base" env -u DATABASE_URL timeout 30 "$PYTHON" -c "import sys; from programs import $1 as m; sys.stdout.write(m.run())" 2>/dev/null; }
names=$(cd "$WORK/src" && ls sql*.cbl | sed 's/\.cbl$//')
fail=0

# Python (FastAPI)
same=0 differ=0
for name in $names; do
  reset_db || { echo "cannot reset the database"; exit 1; }
  want=$(expected "$name")
  got=$(cd "$WORK/py/cobol" && timeout 60 "$PYTHON" -c 'import sys, main; sys.stdout.write(main.run_program({"program": sys.argv[1]})["output"])' "$name" 2>"$WORK/err")
  if [ $? = 0 ] && [ "$want" = "$got" ]; then same=$((same + 1)); else
    differ=$((differ + 1)); echo "DIFF python $name"; grep -m4 -E 'Error|error|SQL failed' "$WORK/err" | cut -c1-300; diff <(printf '%s\n' "$want") <(printf '%s\n' "$got") | head -8
  fi
done
echo "realdb $DB python: same=$same differ=$differ"
[ $differ = 0 ] && [ $same -gt 0 ] || fail=1

# Laravel
if "$PL2PL" web "$WORK/src" --backend laravel --db "$DB" --out "$WORK/lar" >"$WORK/gen-lar.log" 2>&1; then
  APP="$WORK/lar/cobol"
  (cd "$APP" && composer install --no-interaction --no-progress --quiet) || exit 1
  (cd "$APP" && exec php -S 127.0.0.1:8080 -t public public/index.php >"$WORK/server.log" 2>&1) &
  pid=$!
  for _ in $(seq 50); do curl -s -o /dev/null "$URL_HTTP/" && break; sleep 0.2; done
  same=0 differ=0
  for name in $names; do
    reset_db || { echo "cannot reset the database"; exit 1; }
    want=$(expected "$name")
    status=$(curl -s -m 60 -o "$WORK/res" -w '%{http_code}' -d "{\"program\":\"$name\"}" "$URL_HTTP/cobol_to.Program/Run")
    if [ "$status" = 200 ] && [ "$want" = "$("$PYTHON" -c 'import json,sys; sys.stdout.write(json.load(open(sys.argv[1]))["output"])' "$WORK/res")" ]; then same=$((same + 1)); else
      differ=$((differ + 1)); echo "DIFF laravel $name ($status): $(head -c 300 "$WORK/res")"; grep -m3 'SQL failed' "$WORK/server.log" "$APP"/storage/logs/*.log 2>/dev/null | cut -c1-300; : >"$WORK/server.log"
    fi
  done
  kill $pid 2>/dev/null; wait $pid 2>/dev/null
  echo "realdb $DB laravel: same=$same differ=$differ"
  [ $differ = 0 ] && [ $same -gt 0 ] || fail=1
else
  echo "realdb $DB laravel: not available ($(tail -1 "$WORK/gen-lar.log" | cut -c1-120))"
fi

# Java (Servlet + JDBC)
if [ -n "${JDBC_URL:-}" ]; then
  "$PL2PL" web "$WORK/src" --backend java-servlet --db "$DB" --out "$WORK/java" >"$WORK/gen-java.log" 2>&1 || { tail -5 "$WORK/gen-java.log"; exit 1; }
  APP="$WORK/java/cobol"
  # Maven Central の一時的な失敗に備えて3回まで試す
  built=
  for i in 1 2 3; do
    (cd "$APP" && mvn -q -B -U package >"$WORK/mvn.log" 2>&1) && built=1 && break
    grep -qE 'could not be resolved|Could not transfer' "$WORK/mvn.log" || break
    sleep $((i * 30))
  done
  [ -n "$built" ] || { tail -30 "$WORK/mvn.log"; exit 1; }
  for _ in $(seq 50); do curl -s -o /dev/null "$URL_HTTP/" || break; sleep 0.2; done
  (cd "$APP" && DB_URL="$JDBC_URL" exec mvn -B jetty:run >"$WORK/jetty.log" 2>&1) &
  pid=$!
  for _ in $(seq 600); do curl -s -o /dev/null "$URL_HTTP/" && break; sleep 0.5; done
  same=0 differ=0
  for name in $names; do
    reset_db || { echo "cannot reset the database"; exit 1; }
    want=$(expected "$name" | sed -E 's/(SQLCODE=|ERROR )-[0-9]+/\1-1/g')
    status=$(curl -s -m 60 -o "$WORK/res" -w '%{http_code}' -d "{\"program\":\"$name\"}" "$URL_HTTP/cobol_to.Program/Run")
    got=$("$PYTHON" -c 'import json,sys; sys.stdout.write(json.load(open(sys.argv[1])).get("output", ""))' "$WORK/res" 2>/dev/null | sed -E 's/(SQLCODE=|ERROR )-[0-9]+/\1-1/g')
    if [ "$status" = 200 ] && [ "$want" = "$got" ]; then same=$((same + 1)); else
      differ=$((differ + 1)); echo "DIFF java $name ($status)"; diff <(printf '%s\n' "$want") <(printf '%s\n' "$got") | head -8; grep -m3 'SQL failed' "$WORK/jetty.log" | cut -c1-300; : >"$WORK/jetty.log"
    fi
  done
  kill $pid 2>/dev/null; pkill -P $pid 2>/dev/null; wait $pid 2>/dev/null
  echo "realdb $DB java: same=$same differ=$differ"
  [ $differ = 0 ] && [ $same -gt 0 ] || fail=1
fi
# Rust と Go(RUST_BACKENDS があるとき。DATABASE_URL は mysql:// の形にして渡す)
for backend in ${RUST_BACKENDS:-}; do
  out="$WORK/rust-$backend"
  "$PL2PL" web "$WORK/src" --backend "$backend" --db "$DB" --out "$out" >"$WORK/gen-rust.log" 2>&1 || { tail -5 "$WORK/gen-rust.log"; fail=1; continue; }
  APP="$out/cobol"
  if [ "$backend" = go ]; then
    (cd "$APP" && CARGO_TARGET_DIR=target sh build.sh && go build -o srv .) >"$WORK/rust-build.log" 2>&1 || { tail -20 "$WORK/rust-build.log"; fail=1; continue; }
    bin="./srv"
  else
    (cd "$APP" && cargo build -q) >"$WORK/rust-build.log" 2>&1 || { grep -m3 -A8 '^error' "$WORK/rust-build.log"; fail=1; continue; }
    bin="cargo run -q"
  fi
  for _ in $(seq 50); do curl -s -o /dev/null "$URL_HTTP/" || break; sleep 0.2; done
  (cd "$APP" && DATABASE_URL="${RUST_SCHEME:-mysql}://${DATABASE_URL#*://}" exec $bin >"$WORK/rust-server.log" 2>&1) &
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "$URL_HTTP/" && break; sleep 0.2; done
  same=0 differ=0
  for name in $names; do
    reset_db || { echo "cannot reset the database"; exit 1; }
    want=$(expected "$name")
    status=$(curl -s -m 60 -o "$WORK/res" -w '%{http_code}' -H 'content-type: application/json' -H 'x-reaxt: 1' -d "{\"program\":\"$name\"}" "$URL_HTTP/cobol_to.Program/Run")
    if [ "$status" = 200 ] && [ "$want" = "$("$PYTHON" -c 'import json,sys; sys.stdout.write(json.load(open(sys.argv[1]))["output"])' "$WORK/res")" ]; then same=$((same + 1)); else
      differ=$((differ + 1)); echo "DIFF $backend $name ($status): $(head -c 300 "$WORK/res")"; grep -m3 'SQL failed' "$WORK/rust-server.log" | cut -c1-300; : >"$WORK/rust-server.log"
    fi
  done
  kill $pid 2>/dev/null; pkill -P $pid 2>/dev/null; wait $pid 2>/dev/null
  echo "realdb $DB $backend: same=$same differ=$differ"
  [ $differ = 0 ] && [ $same -gt 0 ] || fail=1
done
exit $fail
