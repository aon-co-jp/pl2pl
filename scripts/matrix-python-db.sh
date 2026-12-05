#!/usr/bin/env bash
# `--backend fastapi --db sqlite` の出力で EXEC SQL が DATABASE_URL の接続を使うことを確かめる。
# Check that EXEC SQL in `--backend fastapi --db sqlite` output goes through the DATABASE_URL connection.
# env: PL2PL, PYTHON, WORK / needs: cobol_to (PATH), python with fastapi and sqlalchemy
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
PYTHON=${PYTHON:-python3}
WORK=${WORK:-$(mktemp -d)}
mkdir -p "$WORK/src"
cp "$ROOT"/converters/cobol_to/tests/samples/sql*.cbl "$WORK/src/"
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
"$PL2PL" web "$WORK/src" --backend fastapi --db sqlite --out "$WORK/out" >"$WORK/gen.log" 2>&1 || { tail -5 "$WORK/gen.log"; exit 1; }
cd "$WORK/out/cobol" || exit 1
[ -f sqldb.py ] && grep -qi sqlalchemy requirements.txt || { echo "no sqldb.py or sqlalchemy"; exit 1; }
call='import sys, main; r = main.run_program({"program": sys.argv[1]}); sys.stdout.write(r["output"])'
same=0 differ=0
for py in programs/sql*.py; do
  name=$(basename "$py" .py)
  expected=$(env -u DATABASE_URL timeout 30 "$PYTHON" -c "$call" "$name" 2>"$WORK/err") || { echo "default run failed $name"; tail -3 "$WORK/err"; differ=$((differ + 1)); continue; }
  rm -f "$WORK/t.db"
  actual=$(DATABASE_URL="sqlite:///$WORK/t.db" timeout 30 "$PYTHON" -c "$call" "$name" 2>"$WORK/err")
  if [ $? = 0 ] && [ "$expected" = "$actual" ] && [ -s "$WORK/t.db" ]; then
    same=$((same + 1))
  else
    differ=$((differ + 1)); echo "DIFF $name"; tail -3 "$WORK/err"; diff <(printf '%s\n' "$expected") <(printf '%s\n' "$actual") | head -6
  fi
done
rm -f "$WORK/t.db"
unit=$(DATABASE_URL="sqlite:///$WORK/t.db" "$PYTHON" -c "$call" unit1 2>"$WORK/err")
kept=$("$PYTHON" -c 'import sqlite3,sys; print(sqlite3.connect(sys.argv[1]).execute("select group_concat(ID) from U").fetchone()[0])' "$WORK/t.db")
echo "python db: same=$same differ=$differ unit=[$unit] kept=[$kept]"
[ $differ = 0 ] && [ $same -gt 0 ] && [ "$unit" = 001 ] && [ "$kept" = 1 ]
