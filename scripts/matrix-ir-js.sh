#!/usr/bin/env bash
# `pl2pl ir` の Next.js・Nuxt・NestJS の骨組みを実際にビルドして起動し、各ルートが 501 を返すことを確かめる。
# jQuery の呼び出し用ファイルは、偽の $.ajax で URL とメソッドを確かめる。
# Build and start the generated Next.js, Nuxt and NestJS skeletons; every route must answer 501.
# env: PL2PL, WORK / needs: node, npm, curl
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
WORK=${WORK:-$(mktemp -d)}
URL=http://127.0.0.1:8080
SRC="$ROOT/tests/samples/irjs"
fail=0
export NEXT_TELEMETRY_DISABLED=1 NUXT_TELEMETRY_DISABLED=1

check() { # $1 = 名前, $2 = メソッド, $3 = パス
  got=$(curl -s -m 30 -D "$WORK/head" -o "$WORK/body" -w '%{http_code}' -X "$2" "$URL$3")
  if [ "$got" = 501 ] && grep -qi '^x-content-type-options: nosniff' "$WORK/head" && grep -q 'app.rb:' "$WORK/body"; then
    echo "ok $1 $2 $3"
  else
    echo "FAIL $1 $2 $3 ($got): $(head -c 200 "$WORK/body")"; fail=1
  fi
}

for fw in ${FRAMEWORKS:-nextjs nestjs nuxt}; do
  out="$WORK/$fw"
  "$PL2PL" ir "$SRC" --format "$fw" --out "$out" || { fail=1; continue; }
  (cd "$out" && npm install --no-audit --no-fund --loglevel=error && npm run build) >"$WORK/$fw.build.log" 2>&1 || { echo "FAIL $fw build"; tail -30 "$WORK/$fw.build.log"; fail=1; continue; }
  if curl -s -o /dev/null "$URL/"; then echo "port 8080 is already in use"; exit 2; fi
  (cd "$out" && exec setsid npm start) >"$WORK/$fw.log" 2>&1 &
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "$URL/" && break; sleep 0.4; done
  check $fw GET /
  check $fw GET /p/7
  check $fw GET /p/new
  check $fw POST /orders
  check $fw DELETE /orders/3
  check $fw GET /files/a/b.txt
  kill -- -$pid 2>/dev/null; kill $pid 2>/dev/null; wait $pid 2>/dev/null
  for _ in $(seq 50); do curl -s -o /dev/null "$URL/" || break; sleep 0.2; done
done

"$PL2PL" ir "$SRC" --format jquery --out "$WORK/jquery" || fail=1
cat >"$WORK/jquery/check.js" <<'JS'
const assert = require("assert");
const { createApi } = require("./client.js");
const api = createApi({ ajax: (o) => o }, "http://x");
assert.strictEqual(api.get_p_by_id("a b/c").url, "http://x/p/a%20b%2Fc");
assert.strictEqual(api.get_files_by_path("a b/c").url, "http://x/files/a%20b/c");
const post = api.post_orders({ n: 1 });
assert.deepStrictEqual([post.method, post.data], ["POST", '{"n":1}']);
assert.strictEqual(api.delete_orders_by_order(3).method, "DELETE");
console.log("ok jquery client");
JS
node "$WORK/jquery/check.js" || fail=1
exit $fail
