#!/usr/bin/env bash
# 暗号化(TLS)を使うデータベース(DB=postgres|mysql|mariadb)に、Rust の出力が証明書を確かめてつながることを確認する。
# Check that the Rust output connects over TLS and verifies the certificate.
# env: TLS_URL (postgres://...?sslmode=require), CA (CA certificate file), PL2PL, WORK / needs: cargo, curl, python3
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PL2PL=${PL2PL:-pl2pl}
WORK=${WORK:-$(mktemp -d)}
URL_HTTP=http://127.0.0.1:8080
: "${TLS_URL:?}" "${CA:?}"
rm -rf "$WORK/tls"; mkdir -p "$WORK/tls/src"
cp "$ROOT"/tests/samples/realdb/sqltypes.cbl "$WORK/tls/src/"
"$PL2PL" web "$WORK/tls/src" --backend rust-axum --db "${DB:-postgres}" --out "$WORK/tls/out" >"$WORK/tls/gen.log" 2>&1 || { tail -5 "$WORK/tls/gen.log"; exit 1; }
cd "$WORK/tls/out/cobol" || exit 1
cargo build -q >"$WORK/tls/build.log" 2>&1 || { grep -m3 -A8 '^error' "$WORK/tls/build.log"; exit 1; }

run() { # $1 = 信頼する CA のファイル(空なら指定しない)
  if curl -s -o /dev/null "$URL_HTTP/"; then echo "port 8080 is already in use" >&2; exit 2; fi
  if [ -n "$1" ]; then SSL_CERT_FILE="$1" DATABASE_URL="$TLS_URL" cargo run -q >"$WORK/tls/server.log" 2>&1 &
  else DATABASE_URL="$TLS_URL" cargo run -q >"$WORK/tls/server.log" 2>&1 & fi
  pid=$!
  for _ in $(seq 150); do curl -s -o /dev/null "$URL_HTTP/" && break; sleep 0.2; done
  curl -s -m 60 -H 'content-type: application/json' -H 'x-reaxt: 1' -d '{"program":"sqltypes"}' "$URL_HTTP/cobol_to.Program/Run"
  kill $pid 2>/dev/null; pkill -P $pid 2>/dev/null; wait $pid 2>/dev/null
  for _ in $(seq 50); do curl -s -o /dev/null "$URL_HTTP/" || break; sleep 0.2; done
}

trusted=$(run "$CA")
untrusted=$(run "")
reason=$(grep -m1 'SQL failed' "$WORK/tls/server.log" | cut -c1-200)
echo "tls trusted: $trusted"
echo "tls untrusted: $untrusted ($reason)"
case $trusted in *'2026-12-05 2026-12-05 13:45:30 12.50 ALICE'*'19.75 0'*) ;; *) echo "FAIL: trusted connection"; exit 1 ;; esac
case $untrusted in *ALICE*) echo "FAIL: an untrusted certificate was accepted"; exit 1 ;; esac
case $reason in *[Cc]ertificate* | *tls* | *TLS*) ;; *) echo "FAIL: the failure was not about the certificate"; exit 1 ;; esac
echo "tls ok"
