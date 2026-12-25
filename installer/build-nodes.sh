#!/usr/bin/env bash
set -eu
mkdir -p dist/nodes
for triplet in x86_64 aarch64 powerpc64le s390x armv7 riscv64; do
 target=$triplet-unknown-linux-gnu
 prefix=$triplet-linux-gnu
 if [ "$triplet" = armv7 ]; then target=armv7-unknown-linux-gnueabihf; prefix=arm-linux-gnueabihf; fi
 if [ "$triplet" = riscv64 ]; then target=riscv64gc-unknown-linux-gnu; fi
 dir=dist/nodes/$triplet
 mkdir -p "$dir"
 rustc -C target-feature=+crt-static --edition 2021 -C opt-level=1 -C debuginfo=1 -A dead_code --target "$target" -C linker="$prefix-gcc" installer/node.rs -o "$dir/pl2pl-node"
 cmd=("$dir/pl2pl-node")
 if [ "$triplet" != x86_64 ]; then
  emu=$triplet; if [ "$triplet" = armv7 ]; then emu=arm; fi; if [ "$emu" = powerpc64le ]; then emu=ppc64le; fi
  cmd=("qemu-$emu" -L "/usr/$prefix" "${cmd[@]}")
 fi
 echo "$triplet"
 "${cmd[@]}" test
 printf 'x = 5\nx += 37\nprint(x)\n' | "${cmd[@]}" convert python spring-boot | grep 'values.add(x)'
 if readelf -l "$dir/pl2pl-node" | grep -q INTERP; then exit 1; fi
 cp LICENSE installer/install-node.sh "$dir/"
 tar czf "dist/pl2pl-node-$triplet.tar.gz" -C "$dir" pl2pl-node install-node.sh LICENSE
done