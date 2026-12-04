#!/usr/bin/env bash
# Build and start `pl2pl web` output for the Flask / Django samples with every backend.
# Python の見本(Flask・Django)x 出力先。/hello と /add/4 の応答、100KB の本文が 413 であることを確認する。
# usage: matrix-python.sh [-b "rpoem fastapi"]   env: PL2PL, RPOEM_DIR, UVICORN, WORK / needs: cargo, 2poem, 2fastapi, curl, uvicorn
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

check() { # $1=backend $2=sample ; run inside the generated app directory
  local port pid ok="" hello add big entry
  case $1 in
    fastapi | rfastapi)
      port=8000; entry=app; [ "$2" = django ] && entry=main
      $UVICORN $entry:app --host 127.0.0.1 --port $port >server.log 2>&1 & ;;
    *) port=3000
       cargo build >build.log 2>&1 || { grep -m3 -A5 '^error' build.log; return 1; }
       cargo run -q >server.log 2>&1 & ;;
  esac
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "http://127.0.0.1:$port/" && ok=1 && break; sleep 0.2; done
  if [ -z "$ok" ]; then echo "did not start"; tail -3 server.log; kill $pid 2>/dev/null; return 1; fi
  hello=$(curl -s -m 10 -w ' %{http_code}' "http://127.0.0.1:$port/hello")
  add=$(curl -s -m 10 -w ' %{http_code}' "http://127.0.0.1:$port/add/4")
  big=$(head -c 100000 /dev/zero | tr '\0' ' ' |
    curl -s -m 20 -o /dev/null -w '%{http_code}' -X GET -H 'content-type: application/json' --data-binary @- "http://127.0.0.1:$port/hello")
  kill $pid 2>/dev/null
  pkill -P $pid 2>/dev/null
  wait $pid 2>/dev/null
  for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$port/" || break; sleep 0.2; done
  echo "hello=[$hello] add=[$add] big=$big"
  [ "$hello" = "HELLO 200" ] && [ "$add" = '{"result":5} 200' ] && [ "$big" = 413 ]
}

for p in 3000 8000; do
  if curl -s -o /dev/null "http://127.0.0.1:$p/"; then echo "port $p is already in use" >&2; exit 2; fi
done
for sample in flask django; do
  for backend in $BACKENDS; do
    out="$WORK/$sample/$backend"
    if ! "$PL2PL" web "$ROOT/scripts/samples-py/$sample" --backend "$backend" --out "$out" >"$WORK/gen.log" 2>&1; then
      echo "FAIL $sample x $backend: $(tail -2 "$WORK/gen.log")"; fail=1; continue
    fi
    case $backend in fastapi | rfastapi) app="$out/python-$sample" ;; *) app="$out/python" ;; esac
    if result=$(cd "$app" && check "$backend" "$sample"); then
      echo "ok   $sample x $backend: $result"
    else
      echo "FAIL $sample x $backend: $result"; fail=1
    fi
  done
done
echo "work: $WORK"
exit $fail
