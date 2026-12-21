#!/usr/bin/env bash
# Run the production line_of body against both generated runtimes.
set -euo pipefail
export PL2PL_AUTO_UPDATE=0 RMOJO_NO_UPDATE=1
w=$(mktemp -d)
"$1" rust2mojo src/util.rs --out "$w" >/dev/null
python3 - "$w" <<'PY'
import re, json, sys
from pathlib import Path
w=Path(sys.argv[1])
rust=re.search(r'pub fn line_of\([^\n]+\{.*?\n\}',Path('src/util.rs').read_text(),re.S).group()
mojo=(w/'util.mojo').read_text()
rs=[rust,'fn main() {']
calls=[]
for text in ['', 'A\nB\n', 'あ\n😀\nZ','é\n漢字\r\n二','\n\n','\u007f\u0080\u07ff\u0800\uffff\U00010000\n末']:
    offsets=[len(text[:i].encode()) for i in range(len(text)+1)]
    for n in offsets+[offsets[-1]+50]:
        expr='line_of('+json.dumps(text,ensure_ascii=False)+', '+str(n)+')'
        rs.append('println!("{}", '+expr+');')
        calls.append('    print('+expr+')')
(w/'reference.rs').write_text('\n'.join(rs+['}']))
(w/'check.mojo').write_text(mojo+'\ndef main() raises:\n'+'\n'.join(calls)+'\n')
(w/'invalid.mojo').write_text(mojo+'\ndef main() raises:\n    print(line_of("あ", 1))\n')
(w/'invalid.rs').write_text(rust+'\nfn main(){println!("{}",line_of("あ",1));}\n')
PY
rustc "$w/reference.rs" -o "$w/reference"
rustc "$w/invalid.rs" -o "$w/invalid"
"$w/reference" >"$w/expected"
if "$w/invalid" >"$w/invalid.out" 2>&1; then exit 1; fi
grep -q 'char boundary' "$w/invalid.out"
for tool in mojo rmojo; do
    "$tool" run "$w/check.mojo" >"$w/$tool.out"
    diff -u "$w/expected" "$w/$tool.out"
    if "$tool" run "$w/invalid.mojo" >"$w/$tool.err" 2>&1; then exit 1; fi
    grep -q 'invalid UTF-8 boundary' "$w/$tool.err"
    echo "$tool: $(wc -l <"$w/expected") positions matched, invalid byte rejected"
done
