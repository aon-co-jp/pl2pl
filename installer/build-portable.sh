#!/bin/sh
# Native build for POSIX hosts. Set PREFIX for user installations.
set -eu
cd "$(dirname "$0")/.."
prefix=${PREFIX:-"$HOME/.local"}
tmp=$(mktemp -d)
trap 'rm -f "$tmp/tool" "$tmp/input" "$tmp/output"; rmdir "$tmp"' EXIT
rustc --edition 2021 -O installer/portable.rs -o "$tmp/tool"
printf 'x = 40\nx += 2\nprint(x)\n' > "$tmp/input"
"$tmp/tool" python elixir "$tmp/input" > "$tmp/output"
test "$(cat "$tmp/output")" = "$(printf 'x = 40\nx = x + 2\nIO.puts(x)')"
mkdir -p "$prefix/bin"
cp "$tmp/tool" "$prefix/bin/pl2pl-portable"
