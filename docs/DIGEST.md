# DIGEST (2026-12-25) — 毎回これだけ読み、作業後は追記せず全体を書き直す

- repo aon-co-jp/pl2pl、clone の branch `stars-loop-fix`。push: `HEAD:stars-loop-fix HEAD:main`。
- VPS: `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'`(ディスク 91%)。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` の変更、鍵の読み取り、`.tmp-*` の add。
- 返答は日本語、出力は小さく。テストは WSL(`PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`)。
- `src/` に mod や依存を増やしたら `webpage/converter` にも反映。

## 再開 (シャットダウンで中断)
- 次: util.rs を RMojo で実行 (未確認)。WSL で裏で実行: pl2pl をビルド → `PL2PL_MOJO_NATIVE_IO=rmojo ./target/debug/pl2pl self-port rmojo src/util.rs /tmp/util_rm.py` → `/root/rmojo-head/target/release/rmojo run /tmp/util_rm.py`。
- util.rs に低メモリ操作は無い (非移植部分は std::fs / walkdir / regex だけ)。`src/emit_py.rs` が関数本体を完全一致で認識するため、util.rs の関数本体は変えない。

## 実測済み
- wasm ビルド、test.cjs、fortran-test.cjs 14/14、cargo test 319/0。mojo-diff.sh 7/7(`/root/mojo-venv/bin/mojo`)。
- 文書公開 CI は ff21531 で成功。CI "test": queued。
- files() 1万件 132.8 ms。RMojo は main にマージ済み。

## 未実施
- RMojo auto-repair の失敗分岐(本物の Actions)、RMojo の rmem/iOS/panic=abort。
- 12 リポジトリのメジャー更新、aruaru-db の libsqlite3-sys、aruaru-llm。

## English
Read only this file; rewrite it whole (do not append). Interrupted by shutdown: running util.rs on RMojo is still unverified (commands above). util.rs has no low-level memory operations. Push to both refs, fast-forward the VPS.
