# pl2pl

Rust 製の言語変換ツール (`rust2mojo`, `c2rust`, `rust2c`, `rust2f`, `c2f` など)。
旧 README の全文は git 履歴に残してあり、このファイルはダイジェストのみです。

## 方針
- REST API とバージョン付き API は使いません。gRPC / Connect のみ (versionless)。
- 完成まで作り切る方針: 「完了」と書くのは実測したものだけ。それ以外は「未確認」と書きます。
- 変換後コードは高セキュリティ・高速・保守しやすく、コメント付きにします。理由コメントのない `unsafe` は禁止。127.0.0.1 にバインド。秘密情報は書きません。

## 状況 (2026-12-23 実測)
- Windows `cargo test --offline --bin pl2pl`: `emit_py::tests` 10 件、`util_files_tests` 4 件、`mojo` 3 件、`native` 2 件が成功。
- Mojo ネイティブ IO (`PL2PL_MOJO_NATIVE_IO`): モード `1` は reader/writer/`files()`、モード `rmojo` は reader/writer のみ (ホスト関数 `read_utf8_or_ascii`, `write_text_file`)。
- WSL `scripts/check-files.py` (モード 1): Mojo が Rust と 10 ケース一致。
- RMojo: 書き込み (`--write-file 'out\PL2PL-REPORT.md'`) と読み込み (`--read-file`) がともに exit=0。

## 未確認
- RMojo の `rmojo-pycompat` ブランチを既定ブランチへマージすること (持ち主の判断)。未マージの既定ブランチ (`e704acb`) では pl2pl の `rmojo` IO モードは `read_utf8_or_ascii` 未定義で失敗します。
- 実測済み (2026-12-25, Mojo 1.2.0, 7回の中央値, `scripts/bench-files.py`): `files()` を挿入ソートから `sort` に変更。平坦 10,000 ファイル: Mojo 433.3 ms → 132.8 ms (2回の計測の Rust は 28.6 / 34.0 ms)、平坦 1,000: 31.0 → 29.8 ms、入れ子 10,000: 106.7 → 104.6 ms。Mojo はまだ Rust の 3.9〜7.8 倍遅いです。
- 実測済み (2026-12-25, RMojo `rmojo-pycompat` `b5a7c61`): read 11件・write 7件・report 5件が一致、権限拒否も確認。
- 実測済み (2026-12-25, ソート変更込み): フル `cargo test --release --locked` は終了コード 0、失敗 0。
- 実測済み (2026-12-25, `cf715ac`): WSL Ubuntu-24.04 のフル `cargo test --release --locked` は 317 passed / 0 failed。.NET テストには `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet` が必要。
## 作業メモ
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix。未追跡の `.tmp-*` と `scripts/env-health.py` は追加しません。
- 未コミットの lint 整理 (`src/cobol.rs`, `cs2rust.rs`, `f2c.rs`, `fs2rust.rs`, `go2rust.rs`, `js2rust.rs`, `py2rust.rs`) は保護のためそのまま残します。
- VPS には pl2pl の clone がないため、アップロード対象はありません (未実施)。
- 13:00 以降は cron `41c31fd4` を削除して終了します。
## 2026-12-25 (Claude Code) 再確認
- 本物の Mojo 1.2.0 で `scripts/mojo-diff.sh`: 試料 7/7 が一致 (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct)。
- RMojo `rmojo-pycompat` は RMojo main にマージ済み (9fcbd05)。main で `PL2PL_MOJO_NATIVE_IO=rmojo` が動作 (read 11 / write 7 / report 5 一致)。「既定ブランチに関数がない」という以前の記述はこれで置き換えます。
- `scripts/vps-upload.ps1` を追加 (`-HostName -User -KeyPath [-Destination] [-DryRun]`)。実際の VPS へのアップロードは未実行です。
