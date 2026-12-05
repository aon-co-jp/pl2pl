#!/usr/bin/env bash
# COBOL の見本を java と java-servlet(jsp / react-ts)へ変換し、ビルド・起動して応答を確かめる。
# Convert the COBOL samples to java and java-servlet (jsp / react-ts), build, start and check the HTTP behaviour.
# env: PL2PL, WORK / needs: cobol_to (PATH), javac, java, curl; for servlet apps also mvn, and npm for react-ts
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
WORK=${WORK:-$(mktemp -d)}
mkdir -p "$WORK"
SAMPLES="$ROOT/converters/cobol_to/tests/samples"
VARIANTS=${VARIANTS:-"java java-servlet:jsp java-servlet:react-ts"}
fail=0

# Maven Central の一時的な失敗に備えて3回まで試す(-U で失敗の記憶を取り直す)
package() { # $1=log
  local i
  for i in 1 2 3; do
    mvn -q -B -U package >"$1" 2>&1 && return 0
    grep -qE 'could not be resolved|Could not transfer' "$1" || return 1
    echo "retry $i: Maven download failed" >&2; sleep $((i * 30))
  done
  return 1
}

probe() { # $1=base URL $2=has a page (1/0)
  local ok="" page run miss big get head
  for _ in $(seq 600); do curl -s -o /dev/null "$1/" && ok=1 && break; sleep 0.5; done
  [ -n "$ok" ] || { echo "did not start"; return 1; }
  run=$(curl -s -m 40 -w ' %{http_code}' -d '{"program":"hello"}' "$1/cobol_to.Program/Run")
  miss=$(curl -s -m 10 -o /dev/null -w '%{http_code}' -d '{"program":"nope"}' "$1/cobol_to.Program/Run")
  get=$(curl -s -m 10 -o /dev/null -w '%{http_code}' "$1/cobol_to.Program/Run")
  big=$(head -c 100000 /dev/zero | tr '\0' ' ' | curl -s -m 20 -o /dev/null -w '%{http_code}' --data-binary @- "$1/cobol_to.Program/Run")
  head=$(curl -s -m 10 -D - -o /dev/null -d '{"program":"hello"}' "$1/cobol_to.Program/Run" | grep -ci 'x-content-type-options: nosniff')
  page=200
  if [ "$2" = 1 ]; then
    page=$(curl -s -m 60 -o "$WORK/page.html" -w '%{http_code}' "$1/")
    grep -q 'hello' "$WORK/page.html" || page="$page(no program list)"
  fi
  echo "run=[${run:0:80}] missing=$miss get=$get big=$big nosniff=$head page=$page"
  case $run in *'"output":'*' 200') ;; *) return 1 ;; esac
  [ "$miss" = 404 ] && [ "$get" = 405 ] && [ "$big" = 413 ] && [ "$head" = 1 ] && [ "$page" = 200 ]
}

check() { # run inside the generated app; $1=variant
  local pid result code
  if [ "$1" = java ]; then
    javac -nowarn -d build src/cobolto/*.java >build.log 2>&1 || { tail -15 build.log; return 1; }
    PORT=8080 java -cp build cobolto.Server >server.log 2>&1 &
    pid=$!
    result=$(probe http://127.0.0.1:8080 0)
    code=$?
  else
    if [ -d frontend ]; then
      (cd frontend && npm install --no-audit --no-fund >../npm.log 2>&1 && npm run build >>../npm.log 2>&1) || { tail -15 npm.log; return 1; }
      [ -f src/main/webapp/app/app.js ] || { echo "no app.js"; return 1; }
    fi
    package build.log || { tail -30 build.log; return 1; }
    mvn -B jetty:run >server.log 2>&1 &
    pid=$!
    result=$(probe http://127.0.0.1:8080 1)
    code=$?
    if [ "$code" = 0 ] && [ -d frontend ]; then
      [ "$(curl -s -m 10 -o /dev/null -w '%{http_code}' http://127.0.0.1:8080/app/app.js)" = 200 ] || { result="$result app.js missing"; code=1; }
    fi
  fi
  [ "$code" = 0 ] || tail -20 server.log
  kill $pid 2>/dev/null
  pkill -P $pid 2>/dev/null
  wait $pid 2>/dev/null
  for _ in $(seq 100); do curl -s -o /dev/null http://127.0.0.1:8080/ || break; sleep 0.2; done
  echo "$result"
  return $code
}

if curl -s -o /dev/null http://127.0.0.1:8080/; then echo "port 8080 is already in use" >&2; exit 2; fi
for variant in $VARIANTS; do
  backend=${variant%%:*}
  options=""
  [ "$variant" != "$backend" ] && options="--frontend ${variant#*:}"
  out="$WORK/java-web/${variant/:/-}"
  if ! "$PL2PL" web "$SAMPLES" --backend "$backend" $options --out "$out" >"$WORK/gen-java-web.log" 2>&1; then
    echo "FAIL $variant: $(tail -3 "$WORK/gen-java-web.log")"; fail=1; continue
  fi
  if result=$(cd "$out/cobol" && check "$backend"); then echo "ok   $variant: $result"; else echo "FAIL $variant: $result"; fail=1; fi
done
exit $fail
