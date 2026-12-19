#!/usr/bin/env bash
set -eu
tool=$(realpath "$1")
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
cd "$d"
printf 'x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\nx += 8\nprint(x)\n' >seed
printf '42\n-8\n0\n' >expected
for key in tcl raku racket awk bash bc fish scheme ocaml forth; do
  "$tool" python "$key" seed >calc.ml
  "$tool" "$key" python calc.ml >back
  cmp seed back
  case $key in
    tcl) tclsh calc.ml ;;
    awk) awk -f calc.ml </dev/null ;;
    scheme) guile --no-auto-compile calc.ml ;;
    forth) gforth calc.ml ;;
    bc) bc -q calc.ml </dev/null ;;
    *) "$key" calc.ml ;;
  esac >actual
  cmp expected actual
  echo "$key OK"
done
