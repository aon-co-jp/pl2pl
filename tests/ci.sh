#!/bin/bash
# CI 用の通し試験(Linux): cargo test(OpenMP・cport・c2rust・xlang の通し試験を含む) + COBOL/JCL 実行 + PHP→FastAPI
set -eo pipefail
cd "$(dirname "$0")/.."
cargo test --locked -q 2>&1 | grep "test result"
cargo build --release --locked -q
B=$PWD/target/release/pl2pl
rm -rf /tmp/o3
$B cobol tests/samples/cobol --out /tmp/o3 >/dev/null
( cd /tmp/o3 && bash build.sh && mkdir -p data && printf 'A\nB\nC\n' > data/PROD.PAY.DATA && bash PAY.sh | grep -q "RECORDS=0003" ) && echo "cobol+jcl: OK"
B=$B bash tests/run-php.sh
