#!/usr/bin/env bash
# COBOL の見本を PHP と Python へ変換して実行し、出力が同じことを確かめる。PHP の入口(Connect)も起動して確かめる。
# Convert the COBOL samples to PHP and Python, run both and compare; also start the PHP entry point.
# env: COBOL_TO, WORK, PHPOUT / PYOUT (already converted folders) / needs: php, python3, curl
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COBOL_TO=${COBOL_TO:-cobol_to}
WORK=${WORK:-$(mktemp -d)}
SAMPLES="$ROOT/converters/cobol_to/tests/samples"
mkdir -p "$WORK"
PHPOUT=${PHPOUT:-$WORK/php}
PYOUT=${PYOUT:-$WORK/py}
[ -d "$PHPOUT/src" ] || "$COBOL_TO" --src "$SAMPLES" --target php --out "$PHPOUT" >"$WORK/gen-php.log" 2>&1 || { tail -5 "$WORK/gen-php.log"; exit 1; }
[ -d "$PYOUT/programs" ] || "$COBOL_TO" --src "$SAMPLES" --target fastapi --out "$PYOUT" >"$WORK/gen-py.log" 2>&1 || { tail -5 "$WORK/gen-py.log"; exit 1; }
same=0 differ=0 skipped=0
for py in "$PYOUT"/programs/*.py; do
  name=$(basename "$py" .py)
  [ "$name" = __init__ ] && continue
  class=$(grep -o "'$name' => [A-Za-z0-9]*" "$PHPOUT/src/cobolto/programs.php" | awk '{print $3}')
  rm -rf "$WORK/a" "$WORK/b"; mkdir -p "$WORK/a" "$WORK/b"
  cp "$SAMPLES"/*.dat "$SAMPLES"/*.txt "$WORK/a/" 2>/dev/null; cp "$SAMPLES"/*.dat "$SAMPLES"/*.txt "$WORK/b/" 2>/dev/null
  expected=$(cd "$WORK/a" && PYTHONPATH="$PYOUT" timeout 20 python3 -c "import sys; from programs import $name as m; sys.stdout.write(m.run())" </dev/null 2>"$WORK/py.err"); py_code=$?
  actual=$(cd "$WORK/b" && timeout 20 php -d display_errors=stderr -d error_reporting=E_ALL "$PHPOUT/src/cobolto/$class.php" </dev/null 2>"$WORK/php.err"); php_code=$?
  if [ $py_code != 0 ]; then
    skipped=$((skipped + 1)); echo "skip $name: Python 版が失敗 / the Python output itself fails: $(tail -1 "$WORK/py.err")"
  elif [ $php_code = 0 ] && [ "$expected" = "$actual" ] && ! grep -qE 'Warning|Notice|Deprecated' "$WORK/php.err"; then
    same=$((same + 1))
  else
    differ=$((differ + 1)); echo "DIFF $name (php exit $php_code): $(head -3 "$WORK/php.err")"; diff <(printf '%s\n' "$expected") <(printf '%s\n' "$actual") | head -6
  fi
done
echo "php vs python: same=$same differ=$differ skipped=$skipped"

# 入口の確認 / entry point
(cd "$PHPOUT" && exec php -S 127.0.0.1:8080 server.php >"$WORK/server.log" 2>&1) &
pid=$!
for _ in $(seq 50); do curl -s -o /dev/null http://127.0.0.1:8080/ && break; sleep 0.2; done
run=$(curl -s -m 10 -w ' %{http_code}' -d '{"program":"hello"}' http://127.0.0.1:8080/cobol_to.Program/Run)
miss=$(curl -s -m 10 -o /dev/null -w '%{http_code}' -d '{"program":"nope"}' http://127.0.0.1:8080/cobol_to.Program/Run)
get=$(curl -s -m 10 -o /dev/null -w '%{http_code}' http://127.0.0.1:8080/cobol_to.Program/Run)
big=$(head -c 100000 /dev/zero | tr '\0' ' ' | curl -s -m 20 -o /dev/null -w '%{http_code}' --data-binary @- http://127.0.0.1:8080/cobol_to.Program/Run)
kill $pid 2>/dev/null; wait $pid 2>/dev/null
echo "server: run=[$run] missing=$miss get=$get big=$big"
case $run in *'"output":'*' 200') ;; *) differ=$((differ + 1)) ;; esac
[ "$miss" = 404 ] && [ "$get" = 405 ] && [ "$big" = 413 ] && [ $differ = 0 ] && [ $same -gt 0 ]
