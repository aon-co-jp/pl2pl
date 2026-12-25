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
- Mojo `files()` のベンチ、rmojo モード専用テスト。
- 実測済み (2026-12-25, `cf715ac`): WSL Ubuntu-24.04 のフル `cargo test --release --locked` は 317 passed / 0 failed。.NET テストには `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet` が必要。
## 作業メモ
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix。未追跡の `.tmp-*` と `scripts/env-health.py` は追加しません。
- 未コミットの lint 整理 (`src/cobol.rs`, `cs2rust.rs`, `f2c.rs`, `fs2rust.rs`, `go2rust.rs`, `js2rust.rs`, `py2rust.rs`) は保護のためそのまま残します。
- VPS には pl2pl の clone がないため、アップロード対象はありません (未実施)。
- 13:00 以降は cron `41c31fd4` を削除して終了します。