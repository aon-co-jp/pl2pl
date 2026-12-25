# DIGEST / 再開メッセージ (2026-12-25, Claude Code)

## 2026-12-25 `stars-loop-fix` を `main` へ統合

`main` (studio、インストーラー、Android ラッパー、同梱 RMojo、回帰チェック、変換器の改善) と `stars-loop-fix` を統合しました。`src/py2rust.rs` の競合は `main` 側を採用し、`Regex::new` はキャッシュ版の `rxc` にしました。文書は両方を残し、先頭にこのダイジェスト、続けて README 全文を置いています。

## 2026-12-25 Merge of `stars-loop-fix` into `main`

`main` (studio, installer, Android wrapper, vendored RMojo, regression checks, converter improvements) and `stars-loop-fix` were merged. In `src/py2rust.rs` conflicts, the `main` side was taken and `Regex::new` became the cached `rxc`. Documents keep both sides: this digest first, then the full README.

## 状態 / State
- repo: aon-co-jp の pl2pl clone, branch `stars-loop-fix` (tip は `git log -1`)。`git pull` はしない。F:\pl2pl は触らない。`.tmp-*` は add しない。

## 検証済み / Verified (2026-12-25)
- `scripts/mojo-diff.sh` 7/7 一致 (Mojo 1.2.0, WSL `/root/mojo-venv/bin/mojo`; `/usr/bin/mojo` は別物)。
- files() ベンチ (`scripts/bench-files.py`): sort 化で平坦1万件 433.3→132.8 ms。なお Rust の 3.9〜7.8 倍。
- RMojo は main にマージ済み (9fcbd05)。rmojo モード read 11 / write 7 / report 5 一致。
- フル `cargo test --release --locked` 終了コード 0 (WSL; .NET は `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`)。

## 未実施 / Not done
- VPS アップロード: `scripts/vps-upload.ps1` は用意済み。ホスト・ユーザー・鍵のパスが必要 (鍵は読まない)。実行は持ち主の PC で。
- RMojo auto-repair の失敗側の分岐は本物の Actions で未確認 (偽の gh のテストのみ)。
- util.rs の RMojo 実行、RMojo の rmem/iOS/panic=abort、12リポジトリのメジャー更新、aruaru-db の libsqlite3-sys、aruaru-llm。

再開: このファイルを読む。認証情報は書かない。
