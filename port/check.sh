#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target="${CARGO_TARGET_DIR:-target}"
for engine in mojo rmojo; do
  export PL2PL_ENGINE="$engine"
  cargo test --locked
  cargo build --locked
  python3 check.py "$target/debug/pl2pl-port"
done
cargo build --locked --lib --target wasm32-unknown-unknown
