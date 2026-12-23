# DIGEST / 再開メッセージ (2026-12-23 09:10, Claude Code)

## 状態
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix / origin に push 済み
- 未追跡 `.tmp-*` と `scripts/env-health.py` は追加しない。`src/util.rs` はバイト同一のまま。新テストは `src/util_files_tests.rs`。
- 未コミットの変更 (私が触っていない lint 整理): src/cobol.rs, cs2rust.rs, f2c.rs, fs2rust.rs, go2rust.rs, js2rust.rs, py2rust.rs。保護のためそのまま残す。

## 今回の実測 (Windows ホスト)
- `cargo test --offline --bin pl2pl emit_py::tests`: 10 passed, 0 failed
- `cargo test --offline --bin pl2pl util_files_tests`: 4 passed, 0 failed

## RMojo ホスト制御リスト出力の調査 (コード読みのみ・実行検証なし)
- `PL2PL_MOJO_NATIVE_IO=rmojo` では reader/writer のみ native 化 (RMOJO_FILE_READ/WRITE)。
- ファイル一覧は `mode == "1" && native_files(src)` のため rmojo モードでは `files()` は native 出力されず、省略は報告される。

## 実測追加 (09:10)
- 上記 check-files.py: 10 ケース一致 (WSL root。非 root/権限スキップは今回未再確認)

## 実測追加 (09:03)
- `cargo test --offline --bin pl2pl mojo`: 3 passed, 0 failed (Windows)

## 実測追加 (09:04)
- `cargo test --offline --bin pl2pl native`: 2 passed, 0 failed
- `... rmojo`: 該当テスト 0 件 (rmojo モード専用テストが存在しない = テスト不足の可能性、未確認)

## 実測追加 (09:05) RMojo 実行確認
- `PL2PL_MOJO_NATIVE_IO=rmojo` で `rust2mojo src/util.rs` を実行: 1 ファイル処理、レポート 2 項目。レポートに「util.rs:5 未変換の関数 files」を確認 = コード読みの結論どおり省略が報告される。
- util.mojo 内に `def files`/`RMOJO_FILE` 文字列の一致なし (精査済 09:06: rmojo 出力 30 行に line_of / read / write / write_report の 4 関数のみ。files は無い。Mojo 実行での動作は未確認)。

## 未実施 / 未確認
- Mojo 側 `files()` (O(n^2) 挿入ソート) のベンチと置換判断 (未実施)
- (完了) WSL Ubuntu-24.04 + Mojo で `PL2PL_MOJO_NATIVE_IO=1` の rust2mojo 出力に `scripts/check-files.py` を実行: "Mojo files matched Rust on 10 cases"、EXIT=0 (09:10 実測、root)
- `cargo test` 全体実行、Android (adb なし)
- VPS: pl2pl に VPS クローンが無いため upload 対象なし (未実施)
- README/CLAUDE/PORTING/POLICY は更新していない (DIGEST のみ読み書きの指示のため)
- cron `41c31fd4` は 13:00 以降に CronDelete で削除予定 (未削除)

## 次タスク
1. `files()` ベンチと置換判断
2. 影響テストの絞り込み実行 (WSL 含む)
3. 13:00 以降: CronDelete `41c31fd4`、docs/DIGEST と DIGEST.md を同一内容で更新

再開: 「再開して」でこのファイルのみ読む。docs/DIGEST と DIGEST.md は同一に保つ。認証情報は書かない。
## 実測追加 (09:08) rmojo 出力の Mojo ビルド
- WSL の mojo build で rmojo 出力 util.mojo をビルド: 失敗。read_utf8_or_ascii (21行) と write_text_file (24行) が未定義 (unknown declaration)。
- 解釈 (未確認): rmojo モードは RMojo 側ランタイムがこれらを提供する前提とみられ、単体の Mojo では解決しない。RMojo ランタイム付きでの実行は未確認。
- 次タスク候補: RMojo ランタイムの提供元を調査 / rmojo 専用テスト追加の判断 / files() ベンチ。


## 実測追加 (09:14) RMojo 側の対応状況
- read_utf8_or_ascii / write_text_file は RMojo ランタイムの組み込み関数 (RMojo-read/src/lib.rs:480-481,2600-2611, README:930-951)。--read-file / --write-file の指定が必要。
- よって単体 mojo build の失敗は想定どおり。ただし RMojo での実行は 未確認。
- 両名は pl2pl 側では src/emit_py.rs:885,917 のテンプレートにのみ出現。
- VPS: pl2pl の clone が無いため upload なし。

## 実測追加 RMojo 実行結果 (2026-12-23)
- rmojo モードで出力した util.mojo (write_report) を RMojo で実行: exit=0。書き込み先は `--write-file out\PL2PL-REPORT.md` (バックスラッシュ必須。スラッシュだと PermissionError)。
- 出力は UTF-8 で `# pl2pl レポート / report (run)` と正しく復号。以前の文字化けは確認用コピー手順が原因で、エミッターと生成物は正しい。
- ドライバーの main は `def main() raises:` にする (`fn` は不可)。
- RMojo の読み込み側 (`--read-file`) は 未確認。VPS は pl2pl のクローンが無いため反映対象なし。

### 実測追加 RMojo reader (2026-12-23 09:30)
- `rmojo.exe run --read-file in.txt drv5.mojo` で `read_utf8_or_ascii` が exit=0、日本語を含む UTF-8 を正しく読めた(len=12 文字)。reader は実測OK。
- 未確認: Mojo files() 挿入ソート計測、rmojo モード専用テスト(現状0件)、フル cargo test。