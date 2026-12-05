#!/usr/bin/env bash
# `pl2pl ir --format go` の骨組みを、整形・vet・ビルド・起動して、501・404・413・nosniff を確かめる。
# Format, vet, build and start the `pl2pl ir --format go` skeleton and check 501, 404, 413 and nosniff.
# env: PL2PL, WORK / needs: go, curl
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
WORK=${WORK:-$(mktemp -d)}
mkdir -p "$WORK"
fail=0
if curl -s -o /dev/null http://127.0.0.1:8080/; then echo "port 8080 is already in use" >&2; exit 2; fi

check() { # run inside the generated skeleton
  local pid ok="" method path code miss big head
  [ -z "$(gofmt -l .)" ] || { echo "gofmt differs"; return 1; }
  go vet ./... && go build -o skeleton . || return 1
  # 表の最初の行を呼ぶ(引数は 1 に置き換える)
  read -r method path < <(sed -n 's/^\t{"\([A-Z]*\)", "\([^"]*\)".*/\1 \2/p' main.go | head -1 | sed 's/{[^}]*\.\.\.}/1\/2%2F3/g; s/{[^}]*}/1/g')
  [ -n "$method" ] || { echo "no route in main.go"; return 1; }
  ./skeleton >server.log 2>&1 &
  pid=$!
  for _ in $(seq 50); do curl -s -o /dev/null http://127.0.0.1:8080/ && ok=1 && break; sleep 0.2; done
  if [ -z "$ok" ]; then echo "did not start"; tail -3 server.log; kill $pid 2>/dev/null; return 1; fi
  code=$(curl -s -m 10 -o /dev/null -w '%{http_code}' -X "$method" "http://127.0.0.1:8080$path")
  miss=$(curl -s -m 10 -o /dev/null -w '%{http_code}' http://127.0.0.1:8080/pl2pl-no-such-path)
  big=$(head -c 100000 /dev/zero | curl -s -m 20 -o /dev/null -w '%{http_code}' -X "$method" -H 'Transfer-Encoding: chunked' --data-binary @- "http://127.0.0.1:8080$path")
  head=$(curl -s -m 10 -D - -o /dev/null "http://127.0.0.1:8080/" | grep -ci 'x-content-type-options: nosniff')
  # 表のすべての行が 501 を返すこと
  local m p c all=0 bad=0
  while read -r m p; do
    all=$((all + 1))
    c=$(curl -s -g -m 10 -o /dev/null -w '%{http_code}' -X "$m" "http://127.0.0.1:8080$p")
    [ "$c" = 501 ] || { bad=$((bad + 1)); echo "  $m $p -> $c" >>server.log; }
  done < <(sed -n 's/^	{"\([A-Z]*\)", "\([^"]*\)".*/\1 \2/p' main.go | sed 's/{[^}]*\.\.\.}/1\/2%2F3/g; s/{[^}]*}/1/g'
    # same table with encoded characters (slash, space, non-ASCII) in the parameters
    sed -n 's/^\t{"\([A-Z]*\)", "\([^"]*{[^"]*\)".*/\1 \2/p' main.go | sed 's/{[^}]*\.\.\.}/a\/b%20%E3%81%82\/c/g; s/{[^}]*#}/42/g; s/{[^}]*}/a%2Fb%20%E3%81%82/g')
  # sample specific expectations: "URL STATUS" lines in expect.txt of the sample
  if [ -f "$ROOT/$sample/expect.txt" ]; then
    while read -r p c; do
      case $p in '' | '#'*) continue ;; esac
      all=$((all + 1))
      m=$(curl -s -g -m 10 -o /dev/null -w '%{http_code}' "http://127.0.0.1:8080$p")
      [ "$m" = "${c%$'\r'}" ] || { bad=$((bad + 1)); echo "  expect $p $c got $m" >>server.log; }
    done <"$ROOT/$sample/expect.txt"
  fi
  kill $pid 2>/dev/null
  wait $pid 2>/dev/null
  echo "$method $path=$code routes=$all failed=$bad missing=$miss big=$big nosniff=$head"
  [ "$bad" = 0 ] || tail -5 server.log
  [ "$bad" = 0 ] && [ "$code" = 501 ] && [ "$miss" = 404 ] && [ "$big" = 413 ] && [ "$head" = 1 ]
}

for sample in scripts/samples-py/flask scripts/samples-py/django tests/samples/php tests/samples/routes tests/samples/ir-path; do
  out="$WORK/ir-go/${sample##*/}"
  if ! "$PL2PL" ir "$ROOT/$sample" --format go --out "$out" >"$WORK/gen.log" 2>&1; then
    echo "FAIL $sample: $(tail -2 "$WORK/gen.log")"; fail=1; continue
  fi
  if result=$(cd "$out" && check); then echo "ok   $sample: $result"; else echo "FAIL $sample: $result"; fail=1; fi
done
exit $fail
