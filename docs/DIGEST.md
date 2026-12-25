# DIGEST (2026-12-25) — これだけ読む。追記せず全体を書き直す / Read only this; rewrite, never append

- main `5d0769a` push 済み。cargo test 331/0、mojo-diff 7/7。
- 禁止: `git pull`、`rm -rf`、`F:\pl2pl` 変更、鍵の読取、`.tmp-*` add、stash 削除。
- テスト: WSL で `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet cargo test --release --locked`
- VPS: `ssh conoha 'cd /root/repository/pl2pl && git fetch -q && git merge --ff-only origin/main'`
- `src/` の mod/依存追加は `webpage/converter` にも反映。`src/util.rs` は rustfmt 禁止。
- 未対応: util.rs の RMojo 実行、RMojo rmem/iOS/panic=abort、auto-repair 失敗分岐、依存12リポのメジャー更新、aruaru-db/llm、VPS 実アップロード。
