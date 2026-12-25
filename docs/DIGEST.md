# DIGEST / 再開メッセージ (2026-12-25, Claude Code)

## 状態 / State
- repo: aon-co-jp/pl2pl の clone、branch `stars-loop-fix` (tip は `git log -1`)。push は `HEAD:stars-loop-fix HEAD:main`。`git pull` はしない。F:\pl2pl は触らない。`.tmp-*` は add しない。`rm -rf` 禁止。
- VPS: `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'` (鍵は読まない、ディスク使用率 91%)。
- Work on branch `stars-loop-fix`, push to both refs, then fast-forward the VPS. Reply in Japanese; keep output small.

## 直近 / Latest (2026-12-25)
ブラウザ版変換器 (`webpage/converter`) の wasm ビルドが失敗していました (CI "Publish easy-web documentation")。原因は `lib.rs` の `mod mojo_struct;` / `mod util;` の不足と、`Cargo.toml` の `walkdir` (rstd-walk) 依存の不足です。追加して修正しました。`src/` に `mod` や依存を増やすときは `webpage/converter` にも反映してください。
実測: wasm ビルド成功、`test.cjs` 成功、`fortran-test.cjs` 14/14、ネイティブ `cargo test --release --locked` 319 passed / 0 failed。

The wasm build of the browser converter (`webpage/converter`) was failing (CI "Publish easy-web documentation"). `lib.rs` lacked `mod mojo_struct;` / `mod util;` and `Cargo.toml` lacked the `walkdir` (rstd-walk) dependency; both were added. When adding a `mod` or dependency under `src/`, mirror it in `webpage/converter`.
Measured: wasm build OK, `test.cjs` OK, `fortran-test.cjs` 14/14, native `cargo test --release --locked` 319 passed / 0 failed.

## 検証済み / Verified
- `scripts/mojo-diff.sh` 7/7 (Mojo 1.2.0, WSL `/root/mojo-venv/bin/mojo`; `/usr/bin/mojo` は別物 / is a different program)。
- files() ベンチ / bench: 平坦1万件 433.3→132.8 ms (Rust の 3.9〜7.8 倍 / 3.9–7.8x Rust)。
- RMojo は main にマージ済み / merged (9fcbd05)。rmojo モード / mode: read 11, write 7, report 5 一致 / match。
- テスト環境 / test env: WSL、`PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`。

## 未実施 / Not done
- RMojo auto-repair の失敗側分岐は本物の Actions で未確認 / failure branch unverified on real Actions。
- util.rs の RMojo 実行、RMojo の rmem/iOS/panic=abort、12リポジトリのメジャー更新、aruaru-db の libsqlite3-sys、aruaru-llm。
  (Same items: util.rs on RMojo, RMojo rmem/iOS/panic=abort, 12-repo major bumps, aruaru-db libsqlite3-sys, aruaru-llm.)

再開: このファイルを読む。認証情報は書かない。 / Resume by reading this file. No credentials here.

## 2026-12-25 文書公開 CI の修正

`scripts/guide-site/build.cjs` が `<h2>ダウンロード` を完全一致で探していたため、`<h2 id="download">` で失敗していた。属性付きの見出しにも一致するようにした。ローカルで `build.cjs pl2pl <出力先>` が終了コード 0。GitHub Actions 上の結果は push 後に確認する。

## 2026-12-25 Documentation publish CI fix

`scripts/guide-site/build.cjs` looked for the literal `<h2>ダウンロード` and failed on `<h2 id="download">`. It now matches the heading with attributes. Locally, `build.cjs pl2pl <out>` exits 0. The GitHub Actions result is checked after the push.
