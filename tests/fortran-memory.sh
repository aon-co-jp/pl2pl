#!/usr/bin/env bash
# From pl2pl, pass the sibling RMojo-Memory repository as the first argument.
set -euo pipefail
d=$(mktemp -d)
lib=$(realpath "${1:-../RMojo-Memory}")
rustc --edition 2021 installer/portable.rs -o "$d/convert"
rustc --edition 2021 --crate-type cdylib --crate-name rmojo_memory "$lib/src/lib.rs" -o "$d/librmojo_memory.so"
rustc --edition 2021 --crate-type staticlib --crate-name rmojo_memory "$lib/src/lib.rs" -o "$d/librmojo_memory.a"
cat > "$d/edge.mojo" <<'EOF'
import rmem
a = rmem.alloc(8)
b = rmem.alloc(8)
rmem.memset(a, 0, 255, 8)
rmem.memset(b, 0, 128, 8)
print(rmem.memcmp(a, 0, b, 0, 8))
rmem.write_u32_le(a, 4, 4294967295)
print(rmem.read_u32_le(a, 4))
print(rmem.get(b, 7))
rmem.memmove(a, 0, a, 1, 7)
print(rmem.memcmp(b, 0, a, 0, 8))
EOF
for seed in tests/buffers.mojo tests/fixtures/buffers-raw-ptr.rs "$d/edge.mojo"; do
 from=rmojo
 if [[ $seed == *.rs ]];then from=mem-rust;fi
 "$d/convert" "$from" mem-python "$seed" > "$d/reference.py"
 python3 "$d/reference.py" > "$d/expected"
 "$d/convert" "$from" mem-fortran "$seed" > "$d/array.f90"
 "$d/convert" mem-fortran mem-fortran-rust "$d/array.f90" > "$d/abi.f90"
 "$d/convert" mem-fortran-rust mem-fortran "$d/abi.f90" > "$d/again.f90"
 cmp "$d/array.f90" "$d/again.f90"
 gfortran -std=f2008 -fcheck=all "$d/array.f90" -o "$d/native"
 gfortran -std=f2008 -fcheck=all "$d/abi.f90" -L"$d" -lrmojo_memory -Wl,-rpath,"$d" -o "$d/shared"
 gfortran -std=f2008 -fcheck=all "$d/abi.f90" "$d/librmojo_memory.a" -ldl -lpthread -lm -o "$d/static"
 for kind in native shared static; do
  "$d/$kind" > "$d/got"
  diff -u "$d/expected" "$d/got"
  echo "$seed: $kind OK"
 done
done
printf 'allocate(a(0:2-1),source=0_int8)\ncall put_le(a,0,42_int64)\n' > "$d/invalid.f90"
if "$d/convert" mem-fortran mem-fortran-rust "$d/invalid.f90";then exit 1;fi
echo 'Invalid range rejected'
