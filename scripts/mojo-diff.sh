#!/bin/bash
# rustc の出力と、pl2pl rust2mojo → mojo run の出力を比べる。使い方: scripts/mojo-diff.sh PL2PL_BIN SAMPLE_DIR
# Compare rustc output with pl2pl rust2mojo -> mojo run output. Usage: scripts/mojo-diff.sh PL2PL_BIN SAMPLE_DIR
BIN="$1"; DIR="$2"; W=$(mktemp -d); ok=0; ng=0
for f in "$DIR"/*.rs; do
  n=$(basename "$f" .rs)
  rustc -O -o "$W/$n.bin" "$f" 2>/dev/null || { echo "SKIP $n (rustc failed)"; continue; }
  "$W/$n.bin" > "$W/$n.exp" 2>&1
  mkdir -p "$W/$n"; "$BIN" rust2mojo "$f" --out "$W/$n" >/dev/null 2>&1
  if [ ! -f "$W/$n/$n.mojo" ]; then echo "FAIL $n (no .mojo)"; ng=$((ng+1)); continue; fi
  mojo run "$W/$n/$n.mojo" > "$W/$n.got" 2>/dev/null
  if cmp -s "$W/$n.exp" "$W/$n.got"; then echo "MATCH $n"; ok=$((ok+1)); else echo "DIFF  $n"; ng=$((ng+1)); fi
done
echo "match=$ok diff=$ng (work dir $W)"
