#!/usr/bin/env bash
# COBOL の見本を Laravel のアプリにして起動し、Connect の応答が Python 版の出力と同じことを確かめる。
# Build the samples as a Laravel app, start it and compare its Connect responses with the Python output.
# env: PL2PL, COBOL_TO, WORK / needs: php, composer, python3, curl
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
COBOL_TO=${COBOL_TO:-cobol_to}
WORK=${WORK:-$(mktemp -d)}
SAMPLES="$ROOT/converters/cobol_to/tests/samples"
mkdir -p "$WORK"
"$PL2PL" web "$SAMPLES" --backend laravel --db sqlite --out "$WORK/lar" >"$WORK/gen.log" 2>&1 || { tail -5 "$WORK/gen.log"; exit 1; }
APP="$WORK/lar/cobol"
[ -f "$APP/.env.example" ] || { echo "no .env.example"; exit 1; }
"$COBOL_TO" --src "$SAMPLES" --target fastapi --out "$WORK/py" >"$WORK/gen-py.log" 2>&1 || { tail -5 "$WORK/gen-py.log"; exit 1; }
(cd "$APP" && composer install --no-interaction --no-progress --quiet) || exit 1
(cd "$APP" && composer show laravel/framework 2>/dev/null | grep -m1 versions; composer audit --no-interaction 2>&1 | tail -3)
(cd "$APP" && DB_CONNECTION=sqlite DB_DATABASE=:memory: exec php -S 127.0.0.1:8080 -t public public/index.php >"$WORK/server.log" 2>&1) &
pid=$!
for _ in $(seq 50); do curl -s -o /dev/null http://127.0.0.1:8080/ && break; sleep 0.2; done
call() { curl -s -m 20 -o "$WORK/res" -w '%{http_code}' -d "{\"program\":\"$1\"}" http://127.0.0.1:8080/cobol_to.Program/Run; }
same=0 differ=0 skipped=0
for py in "$WORK"/py/programs/*.py; do
  name=$(basename "$py" .py)
  [ "$name" = __init__ ] && continue
  rm -rf "$WORK/a"; mkdir -p "$WORK/a"
  cp "$SAMPLES"/*.dat "$SAMPLES"/*.txt "$WORK/a/" 2>/dev/null; cp "$SAMPLES"/*.dat "$SAMPLES"/*.txt "$APP/" 2>/dev/null
  if ! (cd "$WORK/a" && PYTHONPATH="$WORK/py" timeout 20 python3 -c "import sys; from programs import $name as m; sys.stdout.write(m.run())" </dev/null >"$WORK/expected" 2>/dev/null); then
    skipped=$((skipped + 1)); echo "skip $name: Python 版が失敗 / the Python output itself fails"; continue
  fi
  status=$(call "$name")
  if [ "$status" = 200 ] && python3 -c 'import json,sys; sys.exit(json.load(open(sys.argv[1]))["output"] != open(sys.argv[2], newline="").read())' "$WORK/res" "$WORK/expected"; then
    same=$((same + 1))
  else
    differ=$((differ + 1)); echo "DIFF $name ($status): $(head -c 300 "$WORK/res")"
  fi
done
miss=$(call nope)
get=$(curl -s -m 10 -o /dev/null -w '%{http_code}' http://127.0.0.1:8080/cobol_to.Program/Run)
path=$(curl -s -m 10 -w ' %{http_code}' http://127.0.0.1:8080/nothing)
big=$(head -c 100000 /dev/zero | tr '\0' ' ' | curl -s -m 20 -o /dev/null -w '%{http_code}' --data-binary @- http://127.0.0.1:8080/cobol_to.Program/Run)
head_=$(curl -s -m 10 -D - -o /dev/null -d '{"program":"hello"}' http://127.0.0.1:8080/cobol_to.Program/Run | tr -d '\r' | grep -ci '^x-content-type-options: nosniff')
kill $pid 2>/dev/null; wait $pid 2>/dev/null
echo "laravel vs python: same=$same differ=$differ skipped=$skipped"
echo "server: missing=$miss get=$get path=[$path] big=$big nosniff=$head_"
[ $differ = 0 ] || { grep -v 'Accepted\|Closing' "$WORK/server.log" | tail -20; tail -c 2000 "$APP"/storage/logs/*.log 2>/dev/null; }
[ "$miss" = 404 ] && [ "$get" = 405 ] && [ "$big" = 413 ] && [ "$head_" = 1 ] && [ $differ = 0 ] && [ $same -gt 0 ]
