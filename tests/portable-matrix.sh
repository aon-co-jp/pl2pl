#!/usr/bin/env bash
set -euo pipefail
tool=$(realpath "$1")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
printf 'x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\nx += 8\nprint(x)\n' > seed
printf '42\n-8\n0\n' > expected
langs=(python cobol perl php rust elixir java go c cpp csharp fsharp vba ruby lua javascript kotlin swift dart scala gleam nim crystal julia typescript tcl raku racket awk bash bc fish scheme ocaml forth)
for src in "${langs[@]}"; do
    "$tool" python "$src" seed > input
    for dst in "${langs[@]}"; do
        [[ $src != "$dst" ]] || continue
        "$tool" "$src" "$dst" input > "$dst.code"
        "$tool" "$dst" python "$dst.code" > roundtrip
        cmp seed roundtrip
        "$tool" python "$dst" seed > canonical
        cmp canonical "$dst.code"
    done
done
# Each canonical target is identical for all source languages.
for dst in python cobol perl php rust elixir java go; do
    case $dst in
        python) python3 python.code ;;
        go) cp go.code main.go; go run main.go ;;
        cobol) cobc -free -x -o calc - < cobol.code && ./calc ;;
        perl) perl perl.code ;;
        php) php php.code ;;
        rust) rustc --crate-name calc rust.code -o calc && ./calc ;;
        elixir) elixir elixir.code ;;
        java) cp java.code Main.java; "${JAVA:-java}" Main.java ;;
    esac | tr -d '\r' > actual
    cmp expected actual
    echo "$dst OK"
done

printf 'x = 5\nx += 1\n' > quiet
"$tool" python go quiet > quiet.go
go run quiet.go > actual
test ! -s actual
"$tool" go python quiet.go > roundtrip
cmp quiet roundtrip
echo "Go without print OK"
