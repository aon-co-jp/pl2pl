# DIGEST (2026-12-25) — 毎回これだけ読み、作業後は追記せず全体を書き直す

- repo aon-co-jp/pl2pl、clone の branch `stars-loop-fix`。push: `HEAD:stars-loop-fix HEAD:main`。
- VPS: `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'`(ディスク 91%)。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` の変更、鍵の読み取り、`.tmp-*` の add。
- 返答は日本語、出力は小さく。テストは WSL(`PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`)。
- `src/` に mod や依存を増やしたら `webpage/converter` にも反映。

## 実測済み
- wasm ビルド、test.cjs、fortran-test.cjs 14/14、cargo test 319/0。mojo-diff.sh 7/7(`/root/mojo-venv/bin/mojo`)。
- 文書公開 CI は ff21531 で成功。CI "test": queued 。
- files() 1万件 132.8 ms。RMojo は main にマージ済み。

## 未実施
- RMojo auto-repair の失敗分岐(本物の Actions)、util.rs の RMojo 実行、RMojo の rmem/iOS/panic=abort。
- 12 リポジトリのメジャー更新、aruaru-db の libsqlite3-sys、aruaru-llm。

## English
Read only this file; rewrite it whole (do not append). Work on `stars-loop-fix`, push to both refs, fast-forward the VPS. Measured results and open items are listed above.
