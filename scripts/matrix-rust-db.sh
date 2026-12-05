#!/usr/bin/env bash
# Rust の出力(`--db sqlite`)で EXEC SQL が SQLite に届くことを、Python 版の出力と比べて確かめる。
# Check that EXEC SQL in Rust output (`--db sqlite`) reaches SQLite, comparing with the Python output.
# env: PL2PL, COBOL_TO, WORK, BACKENDS / needs: cargo, python3, curl, a C compiler, go (for the go backend)
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
COBOL_TO=${COBOL_TO:-cobol_to}
WORK=${WORK:-$(mktemp -d)}
BACKENDS=${BACKENDS:-"rust-axum rust-poem"}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$WORK/target}
URL=http://127.0.0.1:8080
rm -rf "$WORK/src" "$WORK/py"; mkdir -p "$WORK/src"
cp "$ROOT"/converters/cobol_to/tests/samples/sql*.cbl "$ROOT"/converters/cobol_to/tests/samples/hello.* "$WORK/src/"
# COMMIT した行は残り、ROLLBACK した行は消える
cat >"$WORK/src/unit1.cob" <<'E'
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNIT1.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-N PIC 9(3) VALUE 0.
       PROCEDURE DIVISION.
           EXEC SQL CREATE TABLE U (ID INTEGER) END-EXEC.
           EXEC SQL INSERT INTO U VALUES (1) END-EXEC.
           EXEC SQL COMMIT END-EXEC.
           EXEC SQL INSERT INTO U VALUES (2) END-EXEC.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL SELECT COUNT(*) INTO :WS-N FROM U END-EXEC.
           DISPLAY WS-N.
           STOP RUN.
E
"$COBOL_TO" --src "$WORK/src" --target fastapi --out "$WORK/py" >"$WORK/gen-py.log" 2>&1 || { tail -5 "$WORK/gen-py.log"; exit 1; }
if curl -s -o /dev/null "$URL/"; then echo "port 8080 is already in use" >&2; exit 2; fi

start() { # $1 = server log
  if [ "$backend" = go ]; then ./srv >"$1" 2>&1 & else cargo run -q >"$1" 2>&1 & fi
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "$URL/" && return 0; sleep 0.2; done
  tail -5 "$1"; return 1
}
stop() {
  kill $pid 2>/dev/null; pkill -P $pid 2>/dev/null; wait $pid 2>/dev/null
  for _ in $(seq 100); do curl -s -o /dev/null "$URL/" || break; sleep 0.2; done
}
call() { curl -s -m 40 -o "$WORK/res" -w '%{http_code}' -H 'content-type: application/json' -H 'x-reaxt: 1' -d "{\"program\":\"$1\"}" "$URL/cobol_to.Program/Run"; }
output() { python3 -c 'import json,sys; sys.stdout.write(json.load(open(sys.argv[1]))["output"])' "$WORK/res"; }

fail=0
for backend in $BACKENDS; do
  out="$WORK/rustdb/$backend"; rm -rf "$out"
  "$PL2PL" web "$WORK/src" --backend "$backend" --db sqlite --out "$out" >"$WORK/gen.log" 2>&1 || { echo "FAIL $backend: $(tail -3 "$WORK/gen.log")"; fail=1; continue; }
  cd "$out/cobol" || exit 1
  if [ "$backend" = go ]; then
    { CARGO_TARGET_DIR=target sh build.sh && go build -o srv .; } >build.log 2>&1 || { echo "FAIL $backend build"; tail -15 build.log; fail=1; continue; }
  else
    cargo build -q >build.log 2>&1 || { echo "FAIL $backend build"; grep -m3 -A8 '^error' build.log; fail=1; continue; }
  fi
  same=0 differ=0
  unset COBOL_SQL_DB
  start server.log || { fail=1; continue; }
  for name in sql1 sql2 sql3 sql4 sql5 sql6 sql7 hello; do
    expected=$(PYTHONPATH="$WORK/py" python3 -c "import sys; from programs import $name as m; sys.stdout.write(m.run())" 2>/dev/null)
    status=$(call "$name")
    if [ "$status" = 200 ] && [ "$(output)" = "$expected" ]; then same=$((same + 1)); else differ=$((differ + 1)); echo "DIFF $name ($status): $(head -c 300 "$WORK/res")"; fi
  done
  stop
  rm -f "$WORK/t.db"
  export COBOL_SQL_DB="$WORK/t.db"
  start server2.log || { fail=1; continue; }
  status=$(call unit1); unit=$(output)
  stop
  unset COBOL_SQL_DB
  kept=$(python3 -c 'import sqlite3,sys; print(sqlite3.connect(sys.argv[1]).execute("select group_concat(ID) from U").fetchone()[0])' "$WORK/t.db")
  echo "rust db $backend: same=$same differ=$differ unit=$status [$unit] kept=[$kept]"
  [ $differ = 0 ] && [ "$unit" = 1 ] && [ "$kept" = 1 ] || fail=1
  [ $differ = 0 ] || grep 'SQL failed' server.log | head -5
done
exit $fail
