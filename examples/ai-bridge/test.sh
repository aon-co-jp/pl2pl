#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export PL2PL_AI_DIR="$PWD"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
"${PL2PL_PYTHON:-python3}" - <<'PY'
from infer import predict
assert predict("iris", [5.1, 3.5, 1.4, 0.2]) == "setosa"
assert predict("iris", [6.3, 3.3, 6.0, 2.5]) == "virginica"
for bad in ([], [float("inf")]*4, [-1]*4):
    try:
        predict("iris", bad)
    except ValueError:
        continue
    raise AssertionError(bad)
print("Python OK")
PY
rustc --edition 2021 --test client.rs -o "$tmp/test"
"$tmp/test"
node <<'JS'
const {predict}=require('./client.cjs')
const assert=require('node:assert/strict')
;(async()=>{
  assert.equal(await predict('iris',[5.1,3.5,1.4,0.2]),'setosa')
  assert.equal(await predict('iris',[6.3,3.3,6.0,2.5]),'virginica')
  await assert.rejects(predict('missing',[0,0,0,0]))
  await assert.rejects(predict('iris',[NaN,0,0,0]))
  console.log('Node.js OK')
})().catch(e=>{console.error(e);process.exitCode=1})
JS
