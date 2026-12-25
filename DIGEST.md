# DIGEST / 再開メッセージ (2026-12-25, Claude Code)

## 状態 / State
- repo: aon-co-jp の pl2pl clone, branch `stars-loop-fix` (tip は `git log -1`)。`git pull` はしない。F:\pl2pl は触らない。`.tmp-*` は add しない。

## 検証済み / Verified (2026-12-25)
- files() ベンチ (Mojo 1.2.0, `scripts/bench-files.py`): sort 化で平坦1万件 433.3→132.8 ms。なお Rust の 3.9〜7.8 倍。
- RMojo `rmojo-pycompat` b5a7c61: read 11 / write 7 / report 5 一致。
- フル `cargo test --release --locked` 終了コード 0、失敗 0 (WSL Ubuntu-24.04; .NET は `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`)。
- Mojo 本体は WSL `/root/mojo-venv/bin/mojo` (`/usr/bin/mojo` は別物)。

## 未実施 / Not done
- RMojo 既定ブランチ (e704acb) には host 関数がなく rmojo モードは失敗。`rmojo-pycompat` のマージは持ち主の判断。
- util.rs の RMojo 実行、RMojo の rmem/iOS/panic=abort、12リポジトリのメジャー更新。
- VPS: pl2pl の clone なし → アップロードなし。

再開: このファイルを読む。DIGEST.md と同一に保つ。認証情報は書かない。
