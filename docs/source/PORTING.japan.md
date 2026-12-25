# pl2pl 移植・相互変換ガイド

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)

<!-- pl2pl-platforms:start -->
## 自己移植と環境別の検証 · 2026-12-21

既存の変換器は `src/portable.rs` です。文法、エラー処理、`src/portable_checks.rs` を WASM 版と Linux ノード版で共通に保ちます。アプリ層の移植先は Windows が RMojo、その他が Mojo で、RFaRea、Hyper/Tokio、WASM を組み合わせます。Rust 製ライブラリが担う処理は別に記録してください。Perl にも `mojo` というコマンドがあるため、コンパイラの実体を確認します。

### 再現手順

リポジトリ直下で Rust、WASM ターゲット、Node.js を用意して実行します。`installer/build-nodes.sh` には Linux のクロスリンカー、Rust ターゲット、QEMU も必要です。POSIX 版はインストール試験前にネイティブ版と出力を比較します。

```sh
mkdir -p dist
cargo test --locked --bin pl2pl
rustc --edition 2021 --target wasm32-unknown-unknown --crate-type cdylib -C opt-level=z -C panic=abort studio/wasm.rs -o dist/pl2pl.wasm
node studio/pack.cjs
bash installer/build-nodes.sh
node installer/create-unix.cjs dist/nodes/x86_64/pl2pl-node
bash tests/unix-install.sh
```

### 合格条件

7言語（COBOL、C、C++、Fortran、Pascal、PHP、Perl）を Spring、Spring Boot、FastAPI、Axum、Poem に変換します。整数例の出力は `42` と `-8` です。±1000000000 の両方を拒否します。`tests/literal-check.cjs` は確認済みのリビジョンを固定して生成コードの出力と期待値をバイト比較します。この35件の一致は無作為抽出の統計に含めません。HP-UX から Python/Flask への移植では、変換した文法を明示し、個別に検証します。ホスト互換性とネイティブ依存には別の根拠が必要です。
<!-- pl2pl-platforms:end -->



この文書は [PORTING.md](PORTING.md) の日本語向け作業ガイドです。既存の変換器の履歴と細かな仕様は英語版PORTINGを参照してください。

## 変換工程

1. 入力プロジェクトの言語、フレームワーク、ビルドマニフェスト、ネイティブ拡張、FFI、プロセス呼び出しを棚卸しします。
2. 実行可能なホストコード、Go/Rustなどの依存部品、ビルド時ツール、実行環境を分類します。見つからないABIや型・長さ・所有権情報は推測せず診断します。
3. 対応する構文を中間表現へ写し、元のホスト言語から別のホスト／サーバー構成へ移す部分と、既存Go/Rustモジュールを呼び続ける境界を別々に出力します。
4. 一つのサービスにつき主サーバーを一つ選びます。サービス間はGraphQL Federation、ConnectRPC/gRPC、イベントを使い、RESTは新設しません。
5. C ABI/JNI/PyO3などのバインディング、各コンパイラー実行、出力比較を個別に検証します。未実行のターゲットは未確認と記録します。

## 主要な移行先

- DjangoからはDjangoの設定・ORM・ミドルウェアを持つPythonアプリとして扱います。FastAPI/RFastAPIへ移す場合は別のサーバー設計として変換します。
- FastAPIとRFastAPIは別ランタイムです。互換検証に合格した機能だけを移植対象とします。
- RustサービスはAxum、Poem、RPoemから一つを選択できます。RPoReaはRPoem+Reaxtの統合先として扱い、同梱する姉妹依存の版と動作を確認します。
- Mojo+RFaRea、RMojo+RFaReaはクライアント側GraphQL合成です。RFaReaはサーバーではありません。
- RMojo+RFastAPIはPython互換コードをRustサーバーへ接続する構成です。CPythonモジュールの動作をRMojoでも確認できるまではConnect/gRPCなど明示的な境界を使います。
- Java/PHP/PythonからGo/Rustを使う既存アプリでは、ネイティブモジュールを残した混在移行を可能にします。全面的な言語置換とは区別します。

## 低メモリ操作の移植

`memcpy`、`memmove`、`memset`、`memcmp`、初期化状態、構造体レイアウトを個別に識別します。安全な範囲情報を得られるときだけスライスや配列へ変換します。範囲が不明な生ポインターは明示的な危険箇所として残します。他言語からRust処理を使う場合は検査付き整数ハンドルABIを優先します。

現在の正規メモリスニペット対応・試験状態は [連携構成カタログ](docs/INTEROP-STACKS.ja.md) に記録します。往復変換の成功と各ターゲットの実行成功は別の証拠です。

## CからRustへの変換

C2Rust形式の出力は移行の第一段階です。C2Rust方針のとおり、生成結果がコンパイル可能でもメモリ安全とは限りません。元のCとRustを同じfixtureで実行し、出力を比較してから段階的に安全なRustへ改善します。

## 2026-12-21 · Self-port to RMojo: first measured step / RMojo 自己移植の最初の実測

**English.** Goal: stage 1 port pl2pl to official Mojo (Linux, Mojo 1.3.0 installs with `pip install mojo`) plus RFastAPI; stage 2 let pl2pl port itself to RMojo + RFaRea (RFastAPI + Reaxt). Measured today: `rust2py` no longer panics on an unregistered class and no longer recompiles regexes per line (1200 lines 55 s to 1.9 s); one-line blocks (`if c { return n; }`, `if c { a; } else { b; }`) are split before parsing; a Rust sample converted with `rust2py` and run by `rmojo run` printed exactly what rustc printed. 297 unit tests pass. Not done: RMojo has no `re`, `json`, file, process or import support, so pl2pl itself cannot run on it yet (needs static native modules in the style of `rfarea`); there is no Rust-to-Mojo converter yet; compiler checks of converted GitHub repositories are not run; VPS upload was not performed (no host or credentials are available to this session).

**日本語.** 目標: 段階1は pl2pl を公式 Mojo（Linux、`pip install mojo` で Mojo 1.3.0）と RFastAPI へ移植、段階2は pl2pl 自身で RMojo + RFaRea（RFastAPI + Reaxt）へ移植。今日の実測: `rust2py` は未登録クラスでパニックせず、正規表現を毎行コンパイルしなくなりました（1200行が55秒から1.9秒）。1行ブロック（`if c { return n; }`、`if c { a; } else { b; }`）は解析前に分割します。`rust2py` で変換した Rust 見本を `rmojo run` で実行した出力は rustc の出力と一致しました。単体テストは297件合格。未了: RMojo には `re`・`json`・ファイル・プロセス・import がなく、pl2pl 本体はまだ動きません（`rfarea` 方式の静的ネイティブモジュールが必要）。Rust から Mojo への変換器は未作成。変換した GitHub リポジトリのコンパイル検査は未実施。VPS への転送は未実施（このセッションにホストと認証情報がありません）。

**Resume message / 再開メッセージ (portable / 引っ越し可能)**
- EN: Continue from branch `stars-loop-fix` of `aon-co-jp/pl2pl` and branch `rmojo-pycompat` of `aon-co-jp/rmojo`. First run `cargo test --release --locked --bin pl2pl` (expect 297 passed) and `python3 tests/run.py ./target/release/rmojo` in rmojo (expect differences=0). Next: (1) design static native modules (`re`, `json`, `os`, `subprocess`) for RMojo in the `rfarea` style; (2) start a Rust-to-Mojo converter beginning with `src/util.rs`; (3) run `scripts/stars-loop.py` for c, go, c#; (4) decide the VPS upload method with the owner. Keep proposals separate from measured results.
- JA: `aon-co-jp/pl2pl` のブランチ `stars-loop-fix` と `aon-co-jp/rmojo` のブランチ `rmojo-pycompat` から再開します。最初に pl2pl で `cargo test --release --locked --bin pl2pl`（297件合格のはず）、rmojo で `python3 tests/run.py ./target/release/rmojo`（differences=0 のはず）を実行。次: (1) RMojo に `rfarea` 方式の静的ネイティブモジュール（`re`・`json`・`os`・`subprocess`）を設計、(2) `src/util.rs` から Rust→Mojo 変換器に着手、(3) `scripts/stars-loop.py` を c・go・c# で実行、(4) VPS 転送方法を所有者と決める。設計案と実測結果は分けて書きます。

## 2026-12-21 (2) · Regex cache in every converter, go2rust prefilter / 全変換器の正規表現キャッシュ

**English.** `crate::util::rxc` (memoized `Regex::new`) now serves go2rust, js2rust, cs2rust, c2rust, mini, f2rust, fs2rust, f2c and cobol; go2rust skips name-specific patterns when the expression does not contain the name. Measured: `go2rust` on `jesseduffield/lazygit` (2478 files) timed out at 170 s before and finishes in 105 s with exit code 0; 297 unit tests pass. Still slow in absolute terms; converted output was not compiled. Official Mojo 1.3.0 rejects `rust2py` output as is (untyped arguments, no `var`, top-level `if`, `%` formatting): the next step is a Mojo flavour of `emit_py.rs` using the IR types.

**日本語.** `crate::util::rxc`（`Regex::new` のキャッシュ版）を go2rust・js2rust・cs2rust・c2rust・mini・f2rust・fs2rust・f2c・cobol に適用し、go2rust は式に名前が含まれないときその名前用の正規表現を飛ばします。実測: `jesseduffield/lazygit`（2478ファイル）の `go2rust` は以前170秒でタイムアウト、今回は終了コード0で105秒。単体テスト297件合格。絶対時間はまだ遅く、変換結果のコンパイルは未実施。公式 Mojo 1.3.0 は `rust2py` の出力をそのままでは受け付けません（型なし引数、`var` なし、トップレベル `if`、`%` 書式）。次は IR の型を使った `emit_py.rs` の Mojo 版です。

**Resume message / 再開メッセージ**
- EN: Branch `stars-loop-fix` of `aon-co-jp/pl2pl`. Run `cargo test --release --locked --bin pl2pl` (297 pass). Next: add a Mojo flavour to `src/emit_py.rs` (typed `def`, `var`, no `%`, no top-level `if`), check with `mojo run`; then `scripts/stars-loop.py` for c, c#, javascript; then compile-check converted output. VPS upload is blocked until the owner provides the method.
- JA: `aon-co-jp/pl2pl` のブランチ `stars-loop-fix`。`cargo test --release --locked --bin pl2pl`（297件合格）を実行。次: `src/emit_py.rs` に Mojo 版（型つき `def`、`var`、`%` なし、トップレベル `if` なし）を足して `mojo run` で確認、続けて c・c#・javascript で `scripts/stars-loop.py`、変換結果のコンパイル検査。VPS への転送は、所有者が方法を示すまで保留です。

## 単一要素の移植検証

`port/build.rs` は既定の組み込み RMojo または `PL2PL_ENGINE=mojo` で `port/page.mojo` を実行します。ネイティブ版は組み込み RMojo で parse.mojo と page.mojo を実行し、Rust が入力を検査します。WASM は生成済みテンプレートを使います。FastAPI で登録済み GraphQL 操作を検証します。ネイティブ CLI は RFaRea の open-cosmo ゲートウェイ、Tauri 互換コマンド登録、Hyper/Tokio 表示を使います。WASM は変換関数だけを公開します。両処理系を PATH に追加し、Python 3.12 仮想環境と WASM ターゲットを用意して実行します。各処理系で Rust と342件を比較します。

```bash
rustup target add wasm32-unknown-unknown
python3 -m pip install -r port/requirements.txt
bash port/check.sh
```

<!-- public-guide -->
## 移植の手順

小さなファイルのコピーと空の出力フォルダーを用意します。例えば sample.rs を用意して `pl2pl rust2mojo sample.rs --out converted` を実行します。生成ファイルとTODOを確認し、変換前後の関数を同じ入力で呼び出して結果を比較してください。 RMojoの試用には `<p>Tokyo</p>` だけを書いたファイルを使えます。Vueへの変換結果は `<template><p>Tokyo</p></template>` です。 Vue入力は page-vue を指定し、template で囲んでください。WSL の `bash port/check-cli.sh` で4入力形式と6出力形式の全24通りを比較しました。
<!-- /public-guide -->

## GitHub 最新文書

移植例を比較する際は、各プロジェクト名の横のブランチを確認してください。pl2pl は `stars-loop-fix`、姉妹プロジェクトは `main` の最新版を参照します。

[https://easy-web.tokyo/#pl2pl-public-guides](https://easy-web.tokyo/#pl2pl-public-guides) · [https://easy-web.tokyo/pl2pl/#pl2pl-public-guides](https://easy-web.tokyo/pl2pl/#pl2pl-public-guides)

Windows x64 のインストール先から日本語の単一要素を変換し、入力3形式と出力6形式の全18通りで Rust と RMojo の出力が一致しました。

Windows x64 で Node.js と Inno Setup 6 を用意し、リポジトリのルートから実行します。ログと結果は表示された一時フォルダーに残ります。

```powershell
$env:CARGO_TARGET_DIR = "$PWD\target"
cargo build --locked --bin pl2pl
cargo build --locked --manifest-path port/Cargo.toml
powershell.exe -NoProfile -File installer/check-installed.ps1
```

## rust2mojo / util::read

WSL で Rust と Mojo 1.2.0 を PATH に追加します。空ファイル、読み込み失敗、不正な UTF-8 など11例で Rust と出力を比較します。

```bash
cargo build --locked --bin pl2pl
PL2PL_MOJO_NATIVE_IO=1 target/debug/pl2pl rust2mojo src/util.rs --out converted
bash scripts/check-read.sh target/debug/pl2pl
```

## rust2mojo / RMojo 52f9dfe

WSL で Rust、Mojo 1.2.0、RMojo（`rmojo-pycompat` の `52f9dfe`）を PATH に追加します。生成した関数を呼ぶ例と、両処理系を Rust と比較する試験です。

```bash
cargo build --locked --bin pl2pl
PL2PL_MOJO_NATIVE_IO=rmojo target/debug/pl2pl rust2mojo src/util.rs --out converted
cp converted/util.mojo converted/example.mojo
printf '\ndef main() raises:\n    print(read("Cargo.toml"))\n' >> converted/example.mojo
rmojo run --read-file Cargo.toml converted/example.mojo
bash scripts/check-read.sh target/debug/pl2pl rmojo
```

## rust2mojo / util::write

WSL で Rust、Mojo 1.2.0、RMojo `b5a7c61` を PATH に追加します。変換結果と Rust の書き込みを一時フォルダーで比較し、出力先が指定されていない場合の拒否も検証します。

```bash
cargo build --locked --bin pl2pl
python3 scripts/check-write.py target/debug/pl2pl "$(command -v rmojo)"
bash scripts/check-read.sh target/debug/pl2pl rmojo
```

## rust2mojo / util::write_report

WSL で Rust、Mojo 1.2.0、RMojo `b5a7c61` を PATH に追加します。空の一覧、日本語と絵文字、複数行、Markdown、12項目の5例で両処理系の出力を Rust とバイト単位で比較します。

```bash
cargo build --locked --bin pl2pl
python3 scripts/check-report.py target/debug/pl2pl "$(command -v rmojo)"
```

## pl2pl 自己移植の段階ロードマップ

pl2plは次の順序で移植します。後続段階の生成アプリがビルドでき、合格条件を満たすまでは段階を飛ばさず、完了とも記載しません。

1. pl2plでRustからPythonへ変換し、FastAPIを統合する。
2. pl2plでPythonからMojoへ変換し、RFastAPIを統合する。
3. pl2plでMojoからRMojoへ変換し、RFastAPIを統合する。
4. pl2plでRMojo＋RFastAPI構成からRMojo＋RFastAPI＋Reaxt構成へ移植する。
5. pl2plでRMojo＋RFastAPI＋Reaxt構成からRMojo＋RFaRea構成へ移植し、最終的な主アプリとする。

各段階では直前の段階を動作基準として保ちます。生成ファイルと変換レポートの未対応項目を記録し、未対応項目を実装するか、理由を明記して保留します。単体・統合テストを実行し、代表コマンドの出力と終了コードを比較します。直前段階のランタイムなしでビルド・起動できることを確認してから次へ進みます。アーキテクチャにRESTは導入しません。サービス契約にはGraphQL Federation、ConnectRPCまたはgRPCを使います。

## 自己移植の合格条件

- 変換レポートを確認し、説明のない未対応項目がない。
- CLIの主要動作、診断、変換結果、エラー、終了コードをテストする。
- クリーンなチェックアウトから文書化した手順でビルド・起動できる。
- 共通フィクスチャを使った直前段階との出力比較に合格する。
- 段階固有の依存関係と制約を英語・日本語で記録する。
## 2026-12-25 (Claude Code) Mojo benchmark / Mojo ベンチ
- JA: Mojo `files()` を計測 (`scripts/bench-files.py`) し、挿入ソートを `sort` に置換: 平坦1万件 433.3 → 132.8 ms。rmojo モードは RMojo `rmojo-pycompat` が必要 (`b5a7c61` で確認)。フル `cargo test` は終了コード 0。再開は docs/DIGEST.md から。

<!-- pl2pl-native-self -->
## Windows 版の自己変換と RFaRea

Windows 版は pl2pl 自身の Rust の構文表から RMojo の変換規則を生成します。整数計算の本体、テストの組み合わせ、Web 条件式のコード生成を RMojo で処理し、RFaRea で履歴の見出しを描画します。CLI、入力検査、その他の変換器、aruaru-db は Rust に残ります。Web 条件式の検証はファイル全体の移植を保証しません。

出力には未使用のファイル名を指定してください。単体実行には RFaRea 対応の RMojo が必要です。最後のコマンドは履歴のあるディレクトリで実行すると results.html を再生成します。

```text
pl2pl self-port rmojo src/portable.rs converter.py
rmojo run converter.py
pl2pl test --out target/rmojo-check
pl2pl github results
```
