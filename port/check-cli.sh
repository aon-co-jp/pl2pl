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
for from in html vue svelte react; do
    sample='<p>東京 TAG-42!</p>'
    if [[ $from == vue ]]; then sample="<template>$sample</template>"; fi
    if [[ $from == react ]]; then sample=$'export default function Page() {\r\n  return <p>東京 TAG-42!</p>;\r\n}'; fi
    printf '%s\r\n' "$sample" > "$work/input"
    for to in html svelte vue react rfarea reaxt; do
        args=(portable "page-$from" "page-$to" "$work/input")
        "$bin" "${args[@]}" > "$work/original"
        "$bin" "${args[@]}" --rmojo > "$work/actual"
        grep -Fq '東京 TAG-42!' "$work/actual"
        cmp "$work/original" "$work/actual"
    done
done
for src in '<p hidden>x</p>' '<p>{code}</p>' '<p><b>x</b></p>'; do
    printf '%s' "$src" > "$work/input"
    if "$bin" portable page-html page-react "$work/input" --rmojo > "$work/actual"; then
        exit 1
    fi
    test ! -s "$work/actual"
done
printf 'export default function Page() {\n  return <p>x</p>;\n}\nrun();' > "$work/input"
if "$bin" portable page-react page-html "$work/input" --rmojo > "$work/actual"; then
    exit 1
fi
test ! -s "$work/actual"
echo "CLI matched 24 conversions and rejected 4 unsupported inputs"
