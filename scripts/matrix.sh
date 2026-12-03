#!/usr/bin/env bash
# Build and run `pl2pl web` output for every source language x backend, and check the HTTP behaviour.
# 入力言語 x backend の総当たりで、生成物をビルド・起動して応答を確認する。
#
# usage: matrix.sh [-l "c cobol"] [-b "rust-axum go"]
# env:   PL2PL (binary), RPOEM_DIR, RPOREA_DIR, UVICORN (default: uvicorn), WORK (default: new temp dir)
# needs: cargo, gcc, g++, gfortran, go, php, python3, cobol_to (on PATH), go, curl; uvicorn + fastapi for the Python backends
set -u
LANGS="c cpp fortran cobol go php python"
BACKENDS="rust-axum rust-poem rpoem rporea fastapi rfastapi go"
while getopts "l:b:" o; do
  case $o in l) LANGS=$OPTARG ;; b) BACKENDS=$OPTARG ;; *) exit 2 ;; esac
done
PL2PL=${PL2PL:-pl2pl}
UVICORN=${UVICORN:-uvicorn}
WORK=${WORK:-$(mktemp -d)}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$WORK/target}
URL=http://127.0.0.1:8080
fail=0

sample() { # $1=language $2=dir ; every sample prints HELLO and is called "hello"
  case $1 in
    c) printf '#include <stdio.h>\nint main(void) { puts("HELLO"); return 0; }\n' >"$2/hello.c" ;;
    cpp) printf '#include <iostream>\nint main() { std::cout << "HELLO" << std::endl; }\n' >"$2/hello.cpp" ;;
    fortran) printf 'program hello\n  print "(A)", "HELLO"\nend program hello\n' >"$2/hello.f90" ;;
    cobol) printf '       IDENTIFICATION DIVISION.\n       PROGRAM-ID. HELLO.\n       PROCEDURE DIVISION.\n           DISPLAY "HELLO".\n           STOP RUN.\n' >"$2/hello.cob" ;;
    go) printf 'package main\n\nimport "fmt"\n\nfunc main() { fmt.Println("HELLO") }\n' >"$2/hello.go" ;;
    php) printf '<?php\necho "HELLO\\n";\n' >"$2/hello.php" ;;
    python) printf 'print("HELLO")\n' >"$2/hello.py" ;;
  esac
}

call() { # $1=program name, $2=curl output format
  curl -s -m 40 -H 'content-type: application/json' -H 'x-reaxt: 1' -d "{\"program\":\"$1\"}" \
    -w "$2" "$URL/cobol_to.Program/Run"
}

check() { # run inside a generated app directory
  local backend=$1 pid ok="" big miss page body
  case $backend in
    fastapi | rfastapi) $UVICORN main:web --port 8080 >server.log 2>&1 & ;;
    go) go build -o app . >build.log 2>&1 || { echo "go build failed"; return 1; }
        ./app >server.log 2>&1 & ;;
    *) cargo build >build.log 2>&1 || { grep -m3 -A5 '^error' build.log; return 1; }
       cargo run -q >server.log 2>&1 & ;;
  esac
  pid=$!
  for _ in $(seq 100); do curl -s -o /dev/null "$URL/" && ok=1 && break; sleep 0.2; done
  if [ -z "$ok" ]; then echo "did not start"; tail -3 server.log; kill $pid 2>/dev/null; return 1; fi
  body=$(call hello ' %{http_code}')
  miss=$(call nothing '%{http_code}' | tail -c 3)
  page=$(curl -s -o /dev/null -w '%{http_code}' "$URL/")
  big=$(head -c 100000 /dev/zero | tr '\0' ' ' |
    curl -s -m 20 -o /dev/null -w '%{http_code}' -H 'content-type: application/json' -H 'x-reaxt: 1' \
      --data-binary @- "$URL/cobol_to.Program/Run")
  kill $pid 2>/dev/null
  pkill -P $pid 2>/dev/null
  wait $pid 2>/dev/null
  for _ in $(seq 50); do curl -s -o /dev/null "$URL/" || break; sleep 0.2; done
  echo "call=[$body] unknown=$miss page=$page big=$big"
  case "$body" in *HELLO*200) ;; *) return 1 ;; esac
  [ "$miss" = 404 ] && [ "$page" = 200 ] && { [ "$big" = 413 ] || [ "$big" = 429 ]; }
}

if curl -s -o /dev/null "$URL/"; then echo "port 8080 is already in use" >&2; exit 2; fi
for lang in $LANGS; do
  mkdir -p "$WORK/$lang/in"
  sample "$lang" "$WORK/$lang/in"
  for backend in $BACKENDS; do
    out="$WORK/$lang/$backend"
    if ! "$PL2PL" web "$WORK/$lang/in" --backend "$backend" --out "$out" >"$WORK/gen.log" 2>&1; then
      echo "FAIL $lang x $backend: $(tail -2 "$WORK/gen.log")"
      fail=1
      continue
    fi
    if [ "$lang" = cobol ]; then app="$out/cobol"; else app="$out/legacy"; fi
    if [ ! -d "$app" ]; then echo "SKIP $lang x $backend: no app generated"; continue; fi
    if [ -f "$app/build.sh" ] && ! (cd "$app" && sh build.sh >build-legacy.log 2>&1); then
      echo "FAIL $lang x $backend: build.sh"
      fail=1
      continue
    fi
    if result=$(cd "$app" && check "$backend"); then
      echo "ok   $lang x $backend: $result"
    else
      echo "FAIL $lang x $backend: $result"
      fail=1
    fi
  done
done
echo "work: $WORK"
exit $fail
