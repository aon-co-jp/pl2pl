#!/usr/bin/env bash
# COBOL の見本を `--frontend react-ts` で変換し、React をビルドしてサーバーを起動し、画面と呼び出しを確かめる。
# Convert a COBOL sample with `--frontend react-ts`, build the React page, start the server and check it.
# env: PL2PL, UVICORN, WORK, BACKENDS / needs: cobol_to (PATH), cargo, npm, curl, uvicorn with fastapi, php, composer
set -u
PL2PL=${PL2PL:-pl2pl}
UVICORN=${UVICORN:-uvicorn}
WORK=${WORK:-$(mktemp -d)}
BACKENDS=${BACKENDS:-"rust-axum rust-poem fastapi rfastapi php laravel"}
mkdir -p "$WORK/react-src"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$WORK/target}
printf '       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY "HELLO".\n           STOP RUN.\n' >"$WORK/react-src/hello.cob"
URL=http://127.0.0.1:8080
fail=0

check() { # run inside the generated app; $1=backend
  local pid ok="" run page asset type source
  (cd frontend && npm install --no-audit --no-fund >../npm.log 2>&1 && npm run build >>../npm.log 2>&1) || { tail -15 npm.log; return 1; }
  case $1 in
    fastapi | rfastapi) $UVICORN main:web --host 127.0.0.1 --port 8080 >server.log 2>&1 & ;;
    php) php -S 127.0.0.1:8080 server.php >server.log 2>&1 & ;;
    laravel) composer install --no-interaction --no-progress --quiet >composer.log 2>&1 || { tail -15 composer.log; return 1; }
       php -S 127.0.0.1:8080 -t public public/index.php >server.log 2>&1 & ;;
    *) cargo build >build.log 2>&1 || { grep -m3 -A8 '^error' build.log; return 1; }
       cargo run -q >server.log 2>&1 & ;;
  esac
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "$URL/" && ok=1 && break; sleep 0.2; done
  if [ -z "$ok" ]; then echo "did not start"; tail -5 server.log; kill $pid 2>/dev/null; return 1; fi
  page=$(curl -s -m 10 -w ' %{http_code}' "$URL/")
  asset=$(printf '%s' "$page" | grep -o '/assets/[^"]*\.js' | head -1)
  type=none
  [ -n "$asset" ] && type=$(curl -s -m 10 -o /dev/null -w '%{http_code} %{content_type}' "$URL$asset")
  run=$(curl -s -m 40 -w ' %{http_code}' -H 'content-type: application/json' -d '{"program":"hello"}' "$URL/cobol_to.Program/Run")
  # 画面以外のファイル(ソース)は配らない
  source=$(curl -s -m 10 -o /dev/null -w '%{http_code}' "$URL/assets/..%2f..%2fserver.php")
  kill $pid 2>/dev/null
  pkill -P $pid 2>/dev/null
  wait $pid 2>/dev/null
  for _ in $(seq 100); do curl -s -o /dev/null "$URL/" || break; sleep 0.2; done
  echo "page=${page##* } asset=$asset ($type) run=[$run] source=$source"
  case $1 in php | laravel) [ "$source" = 404 ] || return 1 ;; esac
  [ "${page##* }" = 200 ] || return 1
  case $type in '200 '*javascript*) ;; *) return 1 ;; esac
  case $run in *HELLO*' 200') ;; *) return 1 ;; esac
}

if curl -s -o /dev/null "$URL/"; then echo "port 8080 is already in use" >&2; exit 2; fi
for backend in $BACKENDS; do
  out="$WORK/react/$backend"
  if ! "$PL2PL" web "$WORK/react-src" --backend "$backend" --frontend react-ts --out "$out" >"$WORK/gen-react.log" 2>&1; then
    echo "FAIL $backend: $(tail -3 "$WORK/gen-react.log")"; fail=1; continue
  fi
  if result=$(cd "$out/cobol" && check "$backend"); then echo "ok   react $backend: $result"; else echo "FAIL react $backend: $result"; fail=1; fi
done
exit $fail
