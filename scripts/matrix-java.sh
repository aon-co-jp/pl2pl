#!/usr/bin/env bash
# Build and start `pl2pl web` output for the Java samples with every backend, and check basic HTTP behaviour.
# Java の見本 x 出力先の総当たり。起動すること、無い URL が 404、実在するルートへの 100KB の本文が 413(分割時は 429/411)を確認する。
# usage: matrix-java.sh [-b "rpoem fastapi"]   env: PL2PL, RPOEM_DIR, UVICORN, WORK / needs: cargo, java_to, curl, uvicorn
set -u
BACKENDS="rust-axum rust-poem rpoem rporea fastapi rfastapi"
while getopts "b:" o; do case $o in b) BACKENDS=$OPTARG ;; *) exit 2 ;; esac; done
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
UVICORN=${UVICORN:-uvicorn}
WORK=${WORK:-$(mktemp -d)}
mkdir -p "$WORK"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$WORK/target}
fail=0

check() { # run inside the generated app directory
  local port pid ok="" miss big verb path
  case $1 in
    fastapi | rfastapi) port=8000; $UVICORN main:app --host 127.0.0.1 --port $port >server.log 2>&1 & ;;
    *) port=3000
       cargo build >build.log 2>&1 || { grep -m3 -A5 '^error' build.log; return 1; }
       cargo run -q >server.log 2>&1 & ;;
  esac
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "http://127.0.0.1:$port/" && ok=1 && break; sleep 0.2; done
  if [ -z "$ok" ]; then echo "did not start"; tail -3 server.log; kill $pid 2>/dev/null; return 1; fi
  miss=$(curl -s -m 10 -o /dev/null -w '%{http_code}' "http://127.0.0.1:$port/no-such-route")
  # README のルート表の最初の行を使う。引数の部分は 1 にする
  read -r verb path < <(awk -F'|' '/^\| (GET|POST|PUT|DELETE|PATCH) /{gsub(/[ `]/,""); print $2, $3; exit}' README.md)
  path=$(printf '%s' "$path" | sed -E 's/\{[^}]*\}|:[A-Za-z_]+/1/g')
  big=$(head -c 100000 /dev/zero | tr '\0' ' ' |
    curl -s -m 20 -o /dev/null -w '%{http_code}' -H 'content-type: application/json' -X "$verb" --data-binary @- "http://127.0.0.1:$port$path")
  kill $pid 2>/dev/null
  pkill -P $pid 2>/dev/null
  wait $pid 2>/dev/null
  for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$port/" || break; sleep 0.2; done
  echo "unknown=$miss $verb $path big=$big"
  [ "$miss" = 404 ] && { [ "$big" = 413 ] || [ "$big" = 429 ] || [ "$big" = 411 ]; }
}

for p in 3000 8000; do
  if curl -s -o /dev/null "http://127.0.0.1:$p/"; then echo "port $p is already in use" >&2; exit 2; fi
done
for dir in "$ROOT"/converters/java_to/tests/samples/*/; do
  sample=$(basename "$dir")
  for backend in $BACKENDS; do
    out="$WORK/$sample/$backend"
    if ! "$PL2PL" web "$dir" --backend "$backend" --out "$out" >"$WORK/gen.log" 2>&1; then
      echo "FAIL $sample x $backend: $(tail -2 "$WORK/gen.log")"; fail=1; continue
    fi
    if result=$(cd "$out/java" && check "$backend"); then
      echo "ok   $sample x $backend: $result"
    else
      echo "FAIL $sample x $backend: $result"; fail=1
    fi
  done
done
echo "work: $WORK"
exit $fail
