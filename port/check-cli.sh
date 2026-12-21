#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PL2PL_AUTO_UPDATE=0 RMOJO_NO_UPDATE=1
target="${CARGO_TARGET_DIR:-$PWD/target}"
export CARGO_TARGET_DIR="$target"
cargo build --locked --bin pl2pl
cargo build --locked --manifest-path port/Cargo.toml
bin="$target/debug/pl2pl"
work=$(mktemp -d)
trap 'rm -f "$work"/{input,original,actual}; rmdir "$work"' EXIT
printf '<p>東京 TAG-42!</p>\r\n' > "$work/input"
for to in html svelte vue react rfarea reaxt; do
    args=(portable page-html "page-$to" "$work/input")
    "$bin" "${args[@]}" > "$work/original"
    "$bin" "${args[@]}" --rmojo > "$work/actual"
    test -s "$work/actual"
    cmp "$work/original" "$work/actual"
done
for from in vue svelte; do
    sample='<p>Tokyo</p>'
    if [[ $from == vue ]]; then sample="<template>$sample</template>"; fi
    printf '%s' "$sample" > "$work/input"
    "$bin" portable "page-$from" page-html "$work/input" --rmojo > "$work/actual"
    grep -Fxq '<p>Tokyo</p>' "$work/actual"
done
for src in '<p hidden>x</p>' '<p>{code}</p>' '<p><b>x</b></p>'; do
    printf '%s' "$src" > "$work/input"
    if "$bin" portable page-html page-react "$work/input" --rmojo > "$work/actual"; then
        exit 1
    fi
    test ! -s "$work/actual"
done
echo "CLI matched 3 inputs, 6 targets and rejected 3 unsupported inputs"
