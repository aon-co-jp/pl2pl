#!/usr/bin/env bash
# Compare actual bytes, including invalid UTF-8 and embedded NUL.
set -euo pipefail
export PL2PL_AUTO_UPDATE=0 RMOJO_NO_UPDATE=1
work=$(mktemp -d)
trap 'rm -f "$work"/{reference.rs,reference,check.mojo,main.mojo,rcheck.mojo,denied,actual,expected,util.mojo,PL2PL-REPORT.md} "$work"/file\ *; rmdir "$work"' EXIT
PL2PL_MOJO_NATIVE_IO=1 "$1" rust2mojo src/util.rs --out "$work"
python3 - "$work" <<'PY'
import json, re, sys
from pathlib import Path
w = Path(sys.argv[1])
body = re.search(r'pub fn read\(.*?\n\}', Path('src/util.rs').read_text(), re.S).group()
rs = ['use std::{fs,path::Path};', body, 'fn main() {']
mojo = ['def main():']
cases = [b'', b'ASCII\r\n', '\u6771\u4eac\U0001f600'.encode(), b'\0A\0', b'\xff', b'\xc0\x80',
         b'\xe3\x81', b'\xef\xbb\xbfhello', '\u6771\u4eac'.encode()+b'\xffA', bytes(range(256)), None]
for i, data in enumerate(cases):
    p = w / f'file {i}'
    if data is not None:
        p.write_bytes(data)
    path = json.dumps(str(p))
    rs.append('println!("{}", read(Path::new('+path+')));')
    mojo.append('    print(read('+path+'))')
(w / 'reference.rs').write_text('\n'.join(rs+['}']))
(w / 'main.mojo').write_text('\n'.join(mojo)+'\n')
PY
rustc "$work/reference.rs" -o "$work/reference"
"$work/reference" > "$work/expected"
cat "$work/util.mojo" "$work/main.mojo" > "$work/check.mojo"
mojo run "$work/check.mojo" > "$work/actual"
cmp "$work/expected" "$work/actual"
echo 'Mojo read matched Rust on 11 cases'
if [[ -n ${2:-} ]]; then
    PL2PL_MOJO_NATIVE_IO=rmojo "$1" rust2mojo src/util.rs --out "$work"
    cat "$work/util.mojo" "$work/main.mojo" > "$work/rcheck.mojo"
    if "$2" run "$work/rcheck.mojo" > "$work/actual" 2> "$work/denied"; then
        exit 1
    fi
    grep -q PermissionError "$work/denied"
    args=()
    for i in {0..10}; do args+=(--read-file "$work/file $i"); done
    "$2" run "${args[@]}" "$work/rcheck.mojo" > "$work/actual"
    cmp "$work/expected" "$work/actual"
    echo 'RMojo read matched Rust on 11 cases and denied unlisted input'
fi
