# pl2pl 開発・互換性ポリシー

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/POLICY.md) · [English](docs/memory/en/POLICY.md) · [العربية](docs/memory/ar/POLICY.md) · [فارسی](docs/memory/fa/POLICY.md) · [Українська](docs/memory/uk/POLICY.md) · [Español](docs/memory/es/POLICY.md) · [Français](docs/memory/fr/POLICY.md) · [Deutsch](docs/memory/de/POLICY.md) · [Português](docs/memory/pt/POLICY.md) · [Italiano](docs/memory/it/POLICY.md) · [简体中文](docs/memory/zh-CN/POLICY.md) · [繁體中文](docs/memory/zh-TW/POLICY.md) · [한국어](docs/memory/ko/POLICY.md) · [Русский](docs/memory/ru/POLICY.md) · [हिन्दी](docs/memory/hi/POLICY.md) · [Bahasa Indonesia](docs/memory/id/POLICY.md) · [Tiếng Việt](docs/memory/vi/POLICY.md) · [ไทย](docs/memory/th/POLICY.md) · [Türkçe](docs/memory/tr/POLICY.md) · [Polski](docs/memory/pl/POLICY.md) · [Nederlands](docs/memory/nl/POLICY.md) · [বাংলা](docs/memory/bn/POLICY.md) · [Svenska](docs/memory/sv/POLICY.md)

<!-- pl2pl-platforms:start -->
## ソース管理・遠隔操作・配布 · 2026-12-21

### 通信

バージョン番号を付けない GraphQL の登録済み操作、または ConnectRPC/gRPC を使います。ゲートウェイは Cosmo、open-cosmo、RPoem、RPoRea を利用します。静的ページと API 操作は区別し、REST コントローラーを追加しません。各サービスのサーバーフレームワークは1つとします。利用中のフィールドは維持し、非推奨化後に利用ゼロを確認します。サブグラフまたは Protobuf のデプロイ前に `wgc subgraph check` を実行します。

### 保存とアクセス

通常の保存先は `pl2pl/[project]/repository` です。省略可能なプロジェクト名には `E-commerce（通販サイト）` などを使えます。リポジトリ名は翻訳せず、既存のフォルダは上書きしません。ローカルの aruaru-db と AI 用案内のパスは非公開です。公開サンプルのリポジトリ情報はパスワードなしで閲覧可能にできます。空き容量に応じて取得を制限し、出典を残し、部分検査をファイル全体の成功に含めません。

SSH は確認済みのホスト鍵と権限のあるアカウントを使います。認証情報の転送、AI の承認回避、デバッガーポートの公開、ソースの自動送信を行いません。モデルの推奨は参考情報として扱います。確認した成果物にチェックサムを付けて公開し、署名や動作環境の制限を明記します。
<!-- pl2pl-platforms:end -->



この文書は [POLICY.md](POLICY.md) の日本語版です。履歴は英語版の記録を参照してください。

## APIとサービス境界

- 新しい内部REST APIを追加しません。GraphQL Federation、ConnectRPC/gRPC、イベント連携を優先します。
- 必要な外部標準プロトコルは境界に限定し、内部での新規REST通信に広げません。
- サービスごとにサーバーフレームワークを一つ選択します。複数採用は別プロセスと明確な所有境界がある場合だけです。

## 変換・埋め込み依存

- Java/PHP/PythonのプロジェクトでGo/Rustへの参照やネイティブ部品が見つかったら、ソース、ビルド依存、実行時ブリッジを個別に識別します。
- ホスト側ラッパーの変換とGo/Rustコアの移植を区別し、C ABI、JNI、拡張、Connect/gRPCのどの境界を維持するか報告します。
- Python+Django、Python+FastAPI、Python+RFastAPI、Rust+Axum、Rust+Poem、Rust+RPoem、Rust+RPoReaは代替サーバー構成として扱います。Mojo/RMojo+RFaReaはクライアント合成、RMojo+RFastAPIは別途検証が必要な言語・サーバー連携です。
- RFaReaをサーバーとして扱いません。Node.jsは実行環境、NestJSはフレームワークとして区別します。

## Rust低メモリ操作

`RMojo-Memory` の整数ハンドルC ABIを共通経路とし、ハンドル・範囲・長さをRust内で検査します。任意のRustポインター、`Vec`内部表現、構造体レイアウトを他言語契約にしません。`memcpy` と重複許容の `memmove` を区別します。対応するソース変換と実行確認は [連携構成カタログ](docs/INTEROP-STACKS.ja.md) に記録します。

## 完了条件

「対応」は、変換、コンパイル、実行、挙動差分、セキュリティ審査のどこまで確認したかを明示します。成功したテストの入力・ツール版・OSを記録し、未確認機能を対応済みと記載しません。READMEは日英双方を同期します。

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

`page.convert` はバージョン番号を付けず登録済み操作だけを許可します。入れ子・属性・式・未知の変換先は拒否し、入力を Mojo ソースとして実行しません。ローカル AI・個人データ・引き継ぎはサイトに掲載しません。クロスチェックと実機テストを区別します。

<!-- public-guide -->
## データの取り扱い

サンプルに認証情報や個人情報を含めず、非公開のプロジェクトはローカルのコピーで作業してください。生成コードは実行前に確認します。不具合を報告するときは、識別情報を除いた最小限の再現例を共有してください。 RMojoの試用版は16,384バイト以内の単一のテキスト要素に対応します。属性・式・入れ子のある入力は拒否します。 Vue の script や style を含む入力は未対応です。単一要素変換では、属性、式、入れ子を含む入力を避けてください。React 入力は生成時の書式を維持してください。JSX 式や追加の処理は変換できません。
<!-- /public-guide -->

## GitHub 最新文書

サイトには公開用要約と文書リンクだけを掲載します。内部メモや環境情報は生成HTMLに含めません。ブランチへのリンク先は push ごとに更新されます。

[https://easy-web.tokyo/#pl2pl-public-guides](https://easy-web.tokyo/#pl2pl-public-guides) · [https://easy-web.tokyo/pl2pl/#pl2pl-public-guides](https://easy-web.tokyo/pl2pl/#pl2pl-public-guides)

Windows x64 デバッグ版のインストール試験では、未対応の属性・式・入れ子を含む3例を拒否しました。ARM64 は今回の検証対象外です。

`InstallTestId` は試験専用です。通常の配布では指定しません。試験ではユーザーの PATH を変更せず、一意の識別子と専用フォルダーを使います。

## rust2mojo / util::read

読み込み失敗時は空文字列を返します。UTF-8 が不正ならファイル全体の非 ASCII バイトを1バイトずつ `?` に置き換えます。未変換関数の報告は行頭の単純な関数宣言を対象とするため、網羅性は保証しません。

## rust2mojo / RMojo 52f9dfe

RMojo では `--read-file PATH` で指定した小さな通常ファイルだけを起動時に読み込みます。パス文字列が異なると拒否します。指定済みで読み込めない場合は空文字列を返します。

## rust2mojo / util::write

RMojo では出力ごとに `--write-file PATH` が必要です。通常の Mojo は直接書き込みます。両方とも既存のファイルを上書きするため、信頼できる出力先を指定します。

## rust2mojo / util::write_report

RMojo で `out` に出力する場合は `--write-file out/PL2PL-REPORT.md` を指定してください。既存のレポートは上書きされます。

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
