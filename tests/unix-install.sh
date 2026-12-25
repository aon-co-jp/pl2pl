#!/usr/bin/env bash
set -euo pipefail
d=$(mktemp -d)
mkdir -p "$d/package/nodes"
cp installer/install-linux.sh dist/pl2pl-linux.sh LICENSE "$d/package/"
for arch in x86_64 aarch64 armv7 riscv64 powerpc64le s390x; do
 mkdir "$d/package/nodes/$arch"
 cp "dist/nodes/$arch/pl2pl-node" "$d/package/nodes/$arch/"
done
tar -czf dist/pl2pl-linux-universal.tar.gz -C "$d/package" .
mkdir "$d/install"
tar -xzf dist/pl2pl-linux-universal.tar.gz -C "$d/install"
PREFIX="$d/local" sh "$d/install/install-linux.sh"
"$d/local/bin/pl2pl-node" test
for os in solaris hpux linux; do
 HOME="$d/$os" sh "dist/pl2pl-$os.sh" install
 sh "$d/$os/.local/bin/pl2pl-unix" test
done
mkdir -p "$d/in" "$d/work/pl2pl/通販サイト/OpenCalc" "$d/bin"
for i in 1 2 3 4; do printf 'x = %d\nprint(x)\n' "$i" > "$d/in/$i"; done
for i in 0 1; do
 SLURM_NTASKS=2 SLURM_PROCID=$i "$d/local/bin/pl2pl-node" batch python fastapi "$d/in" "$d/out"
done
test "$(ls "$d/out" | wc -l)" = 4
printf '#!/bin/sh\npwd\n' > "$d/bin/test-tool"
chmod +x "$d/bin/test-tool"
HOME="$d/work" PL2PL_GROK_BIN="$d/bin/test-tool" "$d/local/bin/pl2pl-node" workspace grok "$(printf '通販サイト/OpenCalc' | od -An -tx1 | tr -d ' \n')" | grep OpenCalc
if HOME="$d/work" PL2PL_GROK_BIN="$d/bin/test-tool" "$d/local/bin/pl2pl-node" workspace grok 2e2e; then exit 1; fi
if "$d/local/bin/pl2pl-node" ssh '-oProxyCommand' tools; then exit 1; fi
echo "install and job tests passed"