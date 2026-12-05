#!/usr/bin/env bash
# `pl2pl ir --format fastapi` output for the wildcard sample: start it and check the URLs in expect-fastapi.txt.
# env: PL2PL, UVICORN, WORK / needs: uvicorn with fastapi, curl
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
UVICORN=${UVICORN:-uvicorn}
WORK=${WORK:-$(mktemp -d)}
mkdir -p "$WORK"
sample="$ROOT/tests/samples/ir-path"
out="$WORK/ir-fastapi"
if curl -s -o /dev/null http://127.0.0.1:8000/; then echo "port 8000 is already in use" >&2; exit 2; fi
"$PL2PL" ir "$sample" --format fastapi --out "$out" >"$WORK/gen-fastapi.log" 2>&1 || { tail -3 "$WORK/gen-fastapi.log"; exit 1; }
cd "$out" || exit 1
$UVICORN main:app --host 127.0.0.1 --port 8000 >server.log 2>&1 &
pid=$!
ok=""
for _ in $(seq 150); do curl -s -o /dev/null http://127.0.0.1:8000/ && ok=1 && break; sleep 0.2; done
if [ -z "$ok" ]; then echo "FAIL did not start"; tail -5 server.log; kill $pid 2>/dev/null; exit 1; fi
all=0 bad=0
while read -r url want; do
  case $url in '' | '#'*) continue ;; esac
  all=$((all + 1))
  got=$(curl -s -g -m 10 -o /dev/null -w '%{http_code}' "http://127.0.0.1:8000$url")
  [ "$got" = "${want%$'\r'}" ] || { bad=$((bad + 1)); echo "  expect $url $want got $got"; }
done <"$sample/expect-fastapi.txt"
kill $pid 2>/dev/null
wait $pid 2>/dev/null
echo "$([ $bad = 0 ] && echo ok || echo FAIL)   ir fastapi wildcard sample: checked=$all failed=$bad"
[ $bad = 0 ]
