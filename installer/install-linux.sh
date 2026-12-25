#!/bin/sh
set -eu
cd "$(dirname "$0")"
root=${PREFIX:-"$HOME/.local"}/bin
mkdir -p "$root"
case "$(uname -m)" in
 x86_64|amd64) arch=x86_64;;
 aarch64|arm64) arch=aarch64;;
 ppc64le|powerpc64le) arch=powerpc64le;;
 s390x) arch=s390x;;
 armv7*) arch=armv7;;
 riscv64) arch=riscv64;;
 *) arch=other;;
esac
src=nodes/$arch/pl2pl-node
if test -f "$src" && "$src" test; then
 name=pl2pl-node
else
 src=pl2pl-linux.sh
 sh "$src" test
 name=pl2pl-unix
fi
if test -e "$root/$name" || test -L "$root/$name"; then echo "Already installed: $root/$name" >&2; exit 1; fi
(set -C; cat "$src" > "$root/$name")
chmod 755 "$root/$name"
echo "$root/$name"
