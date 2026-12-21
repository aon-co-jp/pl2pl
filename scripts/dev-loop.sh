#!/usr/bin/env bash
# Compare only trusted local fixtures. No downloaded repositories are executed.
set -eu
bin=${1:?usage: dev-loop.sh PL2PL [SAMPLES]}
dir=${2:-tests/mojo}
export PL2PL_AUTO_UPDATE=0 RMOJO_NO_UPDATE=1
for cmd in rustc mojo rmojo "$bin"; do command -v "$cmd" >/dev/null || { echo "missing: $cmd" >&2; exit 2; }; done
work=$(mktemp -d)
ok=0
bad=0
for src in "$dir"/*.rs; do
  test -f "$src" || { echo 'no samples' >&2; exit 2; }
  name=$(basename "$src" .rs)
  d="$work/$name"
  mkdir "$d"
  stage=rustc
  if rustc --edition 2021 "$src" -o "$d/ref" 2>"$d/rust.log" &&
     "$d/ref" >"$d/ref.out" &&
     stage=convert && "$bin" rust2mojo "$src" --out "$d" >"$d/build.log" 2>&1 &&
     stage=mojo && mojo run "$d/$name.mojo" >"$d/mojo.out" 2>"$d/mojo.log" &&
     stage=rmojo && rmojo run "$d/$name.mojo" >"$d/rmojo.out" 2>"$d/rmojo.log" &&
     stage=compare && cmp -s "$d/ref.out" "$d/mojo.out" && cmp -s "$d/ref.out" "$d/rmojo.out"; then
    echo "MATCH $name"
    ok=$((ok+1))
  else
    echo "DIFF $name ($stage)"
    bad=$((bad+1))
  fi
done
echo "match=$ok diff=$bad logs=$work"
test "$bad" = 0
