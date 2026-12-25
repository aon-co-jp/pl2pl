# pl2pl エージェント向け作業規約

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/AGENTS.md) · [English](docs/memory/en/AGENTS.md) · [العربية](docs/memory/ar/AGENTS.md) · [فارسی](docs/memory/fa/AGENTS.md) · [Українська](docs/memory/uk/AGENTS.md) · [Español](docs/memory/es/AGENTS.md) · [Français](docs/memory/fr/AGENTS.md) · [Deutsch](docs/memory/de/AGENTS.md) · [Português](docs/memory/pt/AGENTS.md) · [Italiano](docs/memory/it/AGENTS.md) · [简体中文](docs/memory/zh-CN/AGENTS.md) · [繁體中文](docs/memory/zh-TW/AGENTS.md) · [한국어](docs/memory/ko/AGENTS.md) · [Русский](docs/memory/ru/AGENTS.md) · [हिन्दी](docs/memory/hi/AGENTS.md) · [Bahasa Indonesia](docs/memory/id/AGENTS.md) · [Tiếng Việt](docs/memory/vi/AGENTS.md) · [ไทย](docs/memory/th/AGENTS.md) · [Türkçe](docs/memory/tr/AGENTS.md) · [Polski](docs/memory/pl/AGENTS.md) · [Nederlands](docs/memory/nl/AGENTS.md) · [বাংলা](docs/memory/bn/AGENTS.md) · [Svenska](docs/memory/sv/AGENTS.md)

<!-- pl2pl-platforms:start -->
## リリース・移植時の確認事項 · 2026-12-21

1. 対応する運用方針と移植手順を読みます。README、PORTING、AGENTS、POLICY の日英両版で追加内容、例、オプション、進捗を同期し、既存履歴と自動生成ガイドのマーカーを保持します。
2. 再利用前に取得元のコミット、ライセンス、作業ツリー、プロジェクトの指示を確認します。隣接する `.pl2pl.md` と `.pl2pl.json` は案内に使い、取得したプログラムを自動実行しません。
3. アプリ層は Windows の RMojo と他環境の Mojo を移植先とします。RFaRea との連携を確認してから HP-UX の計算器を Python/Flask に移植します。未対応構文は明示します。
4. 変換、コンパイル、実行結果、インストールを別々に試験します。模擬環境、クロスビルド、実機、外部サービスの試験を区別します。関係する変更では生成35件と30言語×12カテゴリの表示を再確認します。
5. ステージした差分を確認し、個人パス、署名情報、取得したプロジェクト、DB は除外します。公開タグ、配布ファイル、チェックサムを照合してから公開を報告します。
<!-- pl2pl-platforms:end -->



作業前に [AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、対象に関係する [PORTING.md](PORTING.md) を読み、必要ならこの日本語版と [連携構成カタログ](docs/INTEROP-STACKS.ja.md) も確認してください。過去の再開メッセージは経緯として扱います。

## 変換・連携

- REST APIを新設しません。サービス連携はConnectRPC/gRPC、GraphQL Federation、イベント、または狭いC ABIのいずれかを選びます。
- 一つのサービスにDjango/FastAPI/RFastAPIやAxum/Poem/RPoemを重ねず、主サーバーフレームワークを一つ選びます。Reaxt/RFaReaはクライアント層として区別します。
- Java/PHP/Python内から呼ばれるGo/Rustは、依存・ネイティブモジュールとして検出し、ラッパー変換と実体の移植を別々に報告します。未知のABIを推測しません。
- Rust低メモリAPIは検査付き整数ハンドルABIを使い、生ポインターやRust内部レイアウトを外国語に公開しません。

## 試験と文書

- オフライン変換、コンパイル、実行差分を別々に確認します。コンパイル可能でも安全・完全互換とは記載しません。
- 変更時は `README.md` と `README.japan.md` を技術内容・見出し・例が対応するように更新します。AGENTS/POLICY/PORTINGの主要方針も日英でそろえます。
- 確認した範囲・未確認の範囲・コマンド・環境を記録します。未対応の構文は黙って削除せず、TODOまたは診断に残します。
- 利用者の秘密、認証情報、トークンを文書や試験出力に保存しません。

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

作業の終了・中断前に毎回、別アカウントで過去のチャットなしに再開できるメッセージを `docs/DIGEST` に上書きします。README・PORTING・AGENTS・POLICY の日英両版を更新します。`docs/DIGEST` と `docs/DIGEST.md` は同一内容にし、新規 clone コマンド、結果、制約、次の作業を記載します。許可された VPS 接続でトップと pl2pl ページに日英の公開ガイドだけを反映し、両 URL を確認します。接続できない場合は未反映と報告します。

毎回、日英8文書の公開欄を見直し、`node scripts/public-guides.cjs` の出力を確認してから両ページの `#pl2pl-public-guides` だけを差し替えます。引き継ぎや環境情報は公開欄に入れません。

<!-- public-guide -->
## AIに変換を依頼する

変換元の言語、変換先の言語やフレームワーク、変更を許可するファイル、期待する出力を指定します。未対応の構文と実際に実行したテストを報告してもらい、差分を確認してから変更を取り込んでください。 `--rmojo` の有無による比較を依頼し、拒否される入力も確認してください。 軽量版の単独ビルドも確認してください。単一要素変換を変更した場合は `bash port/check-cli.sh` で未対応入力の拒否も確認してください。React の往復変換では LF と CRLF を確認し、末尾に処理を追加した例は拒否してください。
<!-- /public-guide -->

## GitHub 最新文書

`scripts/public-guides.cjs` のブランチ直リンクを維持します。言語別のリンクはファイルの存在を確認してから追加し、別ファイルがない場合は共通リンクを使います。

[https://easy-web.tokyo/#pl2pl-public-guides](https://easy-web.tokyo/#pl2pl-public-guides) · [https://easy-web.tokyo/pl2pl/#pl2pl-public-guides](https://easy-web.tokyo/pl2pl/#pl2pl-public-guides)

Windows の同梱物を変更したら、両方の実行ファイルを再ビルドし、`installer/check-installed.ps1` でファイル5件のハッシュ、変換、アンインストールを確認します。

## rust2mojo / util::read

`scripts/check-read.sh` は引数が1つなら Mojo のみを検証します。既定モードの `scripts/check-line-of.sh` も Mojo と RMojo で実行し、互換性を確認します。

## rust2mojo / RMojo 52f9dfe

`bash scripts/check-read.sh target/debug/pl2pl rmojo` で11件の出力と未指定入力の拒否を確認してください。

## rust2mojo / util::write

`scripts/check-write.py` と `scripts/check-read.sh` の両方を実行し、出力先の指定と起動時の入力が独立していることを確認します。

## rust2mojo / util::write_report

`write` または `write_report` を変更したら `scripts/check-report.py` で書式と出力先を確認します。未対応の実装は未変換として報告します。

## セッション終了・再開時の合図

ユーザーが「再開して」「再開します」と言うか、セッション切替後の継続を依頼したら、まず `docs/DIGEST.md` を読み、ブランチ・HEAD・作業ツリーを確認して次の作業を続けます。以前のチャットや完了報告を最新状態と決めつけません。

ユーザーが「シャットダウンします」「シャットダウン」と言うか、セッション終了・切替を依頼したら、実際の状況・テスト・未コミット変更・阻害要因・次の具体的作業を `docs/DIGEST` と `docs/DIGEST.md` に記録し、一致を確認してから引き継ぎ用ファイルだけをcommit・pushします。失敗したコマンドを成功扱いせず、`.tmp-*` は含めません。これらの合図はユーザーの発話時に動作し、Codexが閉じている間は実行されません。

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
