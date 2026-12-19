#!/usr/bin/env bash
set -euo pipefail
tool=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
printf 'x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\nx += 8\nprint(x)\n' > seed
printf '42\n-8\n0\n' > expected
mkdir src
cat > gleam.toml <<'EOF'
name = "calc"
version = "1.0.0"
[dependencies]
gleam_stdlib = "0.44.0"
EOF
for lang in julia nim crystal gleam; do
    case "$lang" in
        julia) file=calc.jl ;;
        nim) file=calc.nim ;;
        crystal) file=calc.cr ;;
        gleam) file=src/calc.gleam ;;
    esac
    "$tool" python "$lang" seed > "$file"
    "$tool" "$lang" python "$file" > back
    cmp seed back
    case "$lang" in
        julia) julia --startup-file=no "$file" ;;
        nim) nim c --hints:off -r "$file" ;;
        crystal) crystal run "$file" ;;
        gleam) gleam run --target erlang ;;
    esac > actual
    cmp expected actual
    echo "$lang OK"
done
