# pl2pl CLAUDE.md

**日本語**: このファイルは毎回の読み込みで全文が文脈に入るため、短く保つ(目安 4 万字以下)。以前の全履歴は [`docs/history/CLAUDE-archive-2026-12-13.md`](docs/history/CLAUDE-archive-2026-12-13.md) にある。作業記録・再開メッセージはここに足さず、`PORTING.md` の末尾に日英で書く(ここには今も有効な決まりだけを置き、変わったら書き直す)。`README.md`・`PORTING.md`・`POLICY.md`・上の保存版は大きいので全文を読まず、末尾か検索で必要な所だけ読む。
**English**: This file is loaded in full into every context, so keep it short (aim under 40,000 characters). The full earlier history is in [`docs/history/CLAUDE-archive-2026-12-13.md`](docs/history/CLAUDE-archive-2026-12-13.md). Do not append work logs or resume messages here; write them in Japanese and English at the end of `PORTING.md` (keep only rules still in force here, rewriting them when they change). `README.md`, `PORTING.md`, `POLICY.md` and the archive are large: never read them whole, only their tails or search results.

## 環境 / Environment
- **日本語**: WSL は `Ubuntu-24.04`。Go は PowerShell から `wsl -d Ubuntu-24.04 -- /usr/bin/go run ...`(Git Bash からは不可)。WSL の .NET SDK は `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`。VPS 用ビルドは `Ubuntu-24.04` + `check-glibc.sh`。約2分を超える命令は裏で実行する。`.tmp-*` はコミットしない。`rm -rf` 禁止。音を鳴らす/録る試験はしない。
- **English**: WSL is `Ubuntu-24.04`. Run Go from PowerShell as `wsl -d Ubuntu-24.04 -- /usr/bin/go run ...` (not from Git Bash). .NET in WSL: `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`. VPS builds use `Ubuntu-24.04` + `check-glibc.sh`. Run commands over about 2 minutes in the background. Never commit `.tmp-*`; no `rm -rf`; no tests that play or record sound.


## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.



## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.

## 2026-12-01 更新ルールの確認 / Update rule confirmed
**日本語**: 作業のたびに README・CLAUDE・PORTING・POLICY を日英で更新し、push し、VPS にクローンがあれば `fetch`+`merge --ff-only` で反映する(ユーザー指示「毎回して下さい」)。pl2pl は VPS にクローンが無いため、反映対象なし。
**English**: On every change, update README, CLAUDE, PORTING and POLICY in Japanese and English, push, and fast-forward the VPS clone if one exists (user instruction: "do it every time"). pl2pl has no VPS clone, so nothing to deploy.




## 2026-12-01 仕様: 変換後のコードは高セキュリティ・高速・脆弱性が出にくい / Spec: converted code must be high-security, high-speed and resistant to frequent vulnerabilities

**日本語(ユーザー指示)**: pl2pl が出力するコードは、**ハイセキュリティ・ハイスピードで、頻繁な脆弱性問題が起きにくい**ことを仕様とする。
- **メモリ安全**: 変換先は既定で安全な Rust(`unsafe` を出さない・生ポインターより参照や `Vec`/`Option`)。どうしても `unsafe` が要る所は TODO と理由を出して人が確認する。範囲外アクセスは境界検査、整数は `checked_*`/`wrapping_*` を意図して選ぶ。
- **入口の防御**: 外から入る JSON は RJSON の `parse_secure`(サイズ・深さ・重複キーの上限つき)で読む。SQL はプレースホルダー(文字列連結で作らない)。ファイルパスは `..` を拒否。
- **API**: 新しい REST は作らない(Versionless の Connect のみ)。生成サーバーは待ち受け既定を `127.0.0.1`、タイムアウト・本文サイズ上限・同時接続上限を持つ。秘密は出力に書かず環境変数やファイルから読む。
- **依存を最小に**: 依存クレートは必要最小限で版を固定(`Cargo.lock` を同梱)。出力に `cargo audit`/`cargo deny` の CI 設定を付ける。メジャー更新の頻度が低い成熟したクレートを選ぶ。
- **速度**: 生成物の `Cargo.toml` はリリースで `opt-level=3`・`lto`・`codegen-units=1`・`panic=abort`(適する場合)。不要なコピーや動的確保を避ける。速度は実測(元のコードと出力の一致を保ったまま)で確認する。
- **正直な現状**: これは仕様(守るべき基準)。現時点の `c2rust` は生ポインター・`unsafe` を使う箇所があり、`Cargo.toml` の最適化設定・`cargo audit` の自動付与・境界検査の網羅は**未実装/未確認**。順に実装し、実測してから「対応済み」と書く。

**English (user instruction)**: Code emitted by pl2pl is specified to be **high-security, high-speed and resistant to frequent vulnerability problems**.
- **Memory safety**: target safe Rust by default (emit no `unsafe`; prefer references, `Vec` and `Option` over raw pointers). Where `unsafe` is unavoidable, emit a TODO with the reason for human review. Bounds-check out-of-range access and choose `checked_*`/`wrapping_*` integer ops deliberately.
- **Input defence**: read external JSON with RJSON `parse_secure` (size, depth and duplicate-key limits). Use placeholders for SQL (never string concatenation). Reject `..` in file paths.
- **API**: no new REST (Versionless Connect only). Generated servers bind `127.0.0.1` by default and have timeouts, body-size limits and a concurrency cap. Secrets are never written into output; read them from environment variables or files.
- **Minimal dependencies**: keep crates to the minimum with pinned versions (ship `Cargo.lock`). Add `cargo audit`/`cargo deny` CI to the output. Prefer mature crates that rarely make major releases.
- **Speed**: generated `Cargo.toml` uses `opt-level=3`, `lto`, `codegen-units=1` and `panic=abort` where suitable; avoid needless copies and heap allocation. Verify speed by measurement, keeping output identical to the original.
- **Honest status**: this is a specification (the bar to meet). Today `c2rust` still uses raw pointers and `unsafe` in places, and automatic optimisation settings in `Cargo.toml`, automatic `cargo audit` setup and full bounds-checking are **not implemented or not verified**. They will be built in order and called "done" only after measurement.


## 2026-12-01 仕様追加: 変換後のコードは人間が保守・再開発しやすい / Spec: converted code is easy for humans to maintain and redevelop

**日本語(ユーザー指示)**: 上の「高セキュリティ・高速」に加え、変換後のコードは**人間が読んで保守しやすく、保守・再開発の効率が高い**ことを仕様とする。
- 元の関数名・変数名を保ち、対応表を `PL2PL-REPORT.md` に出す。元ソースの行番号をコメントで残し、再開発で差分を追えるようにする。
- 1 関数 1 役割。長い関数は分ける。わからない所は理由つきの `TODO(<変換器>)` で残し、黙って捨てない。
- `cargo fmt`・`cargo clippy -- -D warnings` を通す。変換結果に「元の出力と一致する」テストを付ける。
- 出力に `hardening/`(`Cargo-release-profile.toml`・`deny.toml`・`audit.yml`・`MAINTAINING.md`)と `unsafe` 件数を添える(c2rust は実装済み、他の変換器は順次)。
- **正直な現状**: `c2rust` は `hardening/` と `unsafe` 件数をレポートへ出すところまで実装・実測済み(linkedlist.c で unsafe 24 件と表示)。元の行番号コメント・clippy 通過・テスト自動付与は**未実装/未確認**。

**English (user instruction)**: In addition to the high-security / high-speed spec above, converted code is specified to be **easy for humans to read and maintain, with efficient maintenance and redevelopment**.
- Keep original function and variable names and list the mapping in `PL2PL-REPORT.md`. Leave original source line numbers in comments so redevelopment can follow diffs.
- One responsibility per function; split long ones. Leave anything unclear as a `TODO(<converter>)` with a reason, never silently drop it.
- Pass `cargo fmt` and `cargo clippy -- -D warnings`. Ship a test that checks the output matches the original program.
- Output gets `hardening/` (`Cargo-release-profile.toml`, `deny.toml`, `audit.yml`, `MAINTAINING.md`) and an `unsafe` count (done for c2rust, other converters to follow).
- **Honest status**: `c2rust` emits `hardening/` and the `unsafe` count in the report, verified (linkedlist.c shows 24 unsafe). Original line-number comments, clippy-clean output and automatic test generation are **not implemented or not verified**.


## 2026-12-01 仕様追加: 随所にコメント / Spec: comments throughout the converted code

**日本語(ユーザー指示)**: 変換後のコードには、人間が保守・再開発しやすいように**随所にコメントを付ける**。各関数に「元のどこか(行番号と元の宣言)」、複雑な所・`unsafe`・`TODO` には**理由**のコメントを付ける。ヘッダーに変換元・変換器・注意点を書く。**現状**: `c2rust` は各関数の前に `/// 元の C(行 N): ...` を付ける(実測済み、下記)。`unsafe` ごとの理由コメント、他の変換器(rust2c/rust2f/c2f など)へのコメント付与は**未実装**。
**English (user instruction)**: Converted code gets **comments throughout** so humans can maintain and redevelop it. Each function states where it came from (line number and original declaration); complex spots, `unsafe` blocks and `TODO`s carry a **reason**. The header names the source, converter and caveats. **Status**: `c2rust` now emits `/// 元の C(行 N): ...` before every function (measured). Per-`unsafe` reason comments and comments in the other converters (rust2c/rust2f/c2f and so on) are **not implemented yet**.


## 2026-12-01 まとめ(再掲): 変換後コードの仕様 / Summary: spec for converted code
**日本語(ユーザー指示)**: 変換後のコードは (1) **ハイセキュリティ**(メモリ安全・入口の防御・依存最小・`cargo audit`/`deny`)、(2) **ハイスピード**(release 最適化、実測)、(3) **頻繁な脆弱性問題が起きにくい**(`unsafe` を出さない/件数を報告、新 REST なし)、(4) **人間が保守しやすい**(元の名前を保つ・`fmt`/`clippy`・テスト)、(5) **随所にコメント**(各関数に元の行番号と宣言、`unsafe`/TODO に理由)、(6) 保守・再開発の効率が高いこと、を仕様とする。
**実装済み(実測)**: c2rust は `hardening/`(Cargo のリリース設定・deny.toml・audit.yml・MAINTAINING.md)と `unsafe` 件数をレポートへ出し、各関数の前に `/// 元の C(行 N): ...` を付ける(linkedlist.c で確認、cargo test 全成功)。**未実装/未確認**: `unsafe` ごとの理由コメント、他の変換器へのコメント付与、`clippy -D warnings` 通過、テスト自動付与。
**English (user instruction)**: Converted code is specified to be (1) **high-security** (memory safety, input defence, minimal dependencies, `cargo audit`/`deny`), (2) **high-speed** (release optimisation, measured), (3) **resistant to frequent vulnerabilities** (emit no `unsafe` or report its count, no new REST), (4) **easy for humans to maintain** (keep original names, `fmt`/`clippy`, tests), (5) **commented throughout** (original line number and declaration on each function, reasons on `unsafe`/TODO), and (6) efficient to maintain and redevelop.
**Done (measured)**: c2rust writes `hardening/` (release profile, deny.toml, audit.yml, MAINTAINING.md) and the `unsafe` count into the report, and puts `/// 元の C(行 N): ...` before each function (checked with linkedlist.c; cargo test fully passes). **Not implemented/verified**: per-`unsafe` reason comments, comments in the other converters, `clippy -D warnings` cleanliness, automatic test generation.



## 用語 / Terms: RHTML・RCSS・RTypeScript
**日本語**: RHTML は Rust 版の HTML5、RCSS は Rust 版の CSS3、RTypeScript(RTypeScript)は Rust 版の TypeScript。自作部品の届け先(JavaScript・TypeScript 系)では、これらを画面側の部品として扱う。名称は利用者の指示による定義で、各リポジトリの実装状況は個別に確認すること(RTypeScript は姉妹リポジトリとして存在、RHTML・RCSS の実装は未確認)。
**English**: RHTML is the Rust edition of HTML5, RCSS the Rust edition of CSS3, and RTypeScript (RTypeScript) the Rust edition of TypeScript. In the delivery targets for self-built components (the JavaScript/TypeScript family) they serve as the page-side parts. These names are definitions given by the owner; check each repository's real state separately (RTypeScript exists as a sister repository; the RHTML and RCSS implementations are unverified).


## 2026-12-02 改名: Rust 版の名前を R 始まりに統一 / Rename: Rust editions use the R prefix
**日本語**: ユーザー指示で、TypeScript の Rust 版は **RTypeScript**(旧 RS-TypeScript)、JavaScript の Rust 版は **RJavaScript**(旧 RS-JavaScript)、BootStrap の Rust 版は **RBootStrap**(旧 RS-BootStrap)に統一した。GitHub のリポジトリ名・手元フォルダー(`F:\RTypeScript` など)・crate 名(`rtypescript`・`rjavascript`・`rbootstrap`)・文書・参照(pl2pl、runo、Reaxt、RPoem、RPoRea、RNode.js、open-easy-web ほか)を一括で置換し push 済み(旧URLは自動で転送)。RTypeScript 65件・RBootStrap 26件・RNode.js 42件(`--features ts`)の試験が成功。VPS の紹介ページ(easy-web.tokyo/RNode.js)も更新。**未確認/未了**: `RCSS`・`RHTML`・`RS-React`・`RS-GraphQL` など他の `RS-` 名(指示は3つのみ)、`runo/repository/RFrontEnd/` 内の古い複製フォルダー名、Cargo.lock を持つ依存先の再生成。f2rust は `move_alloc`(f47)に対応、f1〜f47 の47件が gfortran と一致(f は Fortran の試料番号)。
**English**: At the user's request the Rust editions are unified: **RTypeScript** (was RS-TypeScript), **RJavaScript** (was RS-JavaScript) and **RBootStrap** (was RS-BootStrap). GitHub repository names, local folders (for example `F:\RTypeScript`), crate names (`rtypescript`, `rjavascript`, `rbootstrap`), docs and references (pl2pl, runo, Reaxt, RPoem, RPoRea, RNode.js, open-easy-web and more) were replaced in one pass and pushed (old URLs redirect). Tests pass: RTypeScript 65, RBootStrap 26, RNode.js 42 (`--features ts`). The VPS intro page (easy-web.tokyo/RNode.js) was updated. **Unverified/open**: other `RS-` names such as `RCSS`, `RHTML`, `RS-React`, `RS-GraphQL` (only three were requested), the old copy folders under `runo/repository/RFrontEnd/`, and regenerating lock files in dependents. f2rust now handles `move_alloc` (f47); all 47 samples f1 to f47 match gfortran (the f is the Fortran sample number).
**再開用メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` と `F:\pl2pl\PORTING.md` の末尾「2026-12-02」を読み、未了(他の `RS-` 名を統一するかをユーザーに確認、f2rust の3次元以上 reshape と2次元 `(/ /)`、2RPoRea の式 redirect、RFastAPI 実サーバー、pyai の自作部品、RHTML/RCSS、2RPoRea 紹介ページ)を進める。決まり: 実測してから完了、秘密なし、`.tmp-*` は add しない、新RESTなし、日英4文書→push→VPS ff、日本語で返答。 / Continuing: read the ends of both PORTING.md files; ask whether to unify the other `RS-` names, then the open items above. Rules as before.

## 方針: 変換後のソースの品質 / Policy: quality of converted source (2026-12-03)

**日本語**(ユーザー指示。pl2pl の出力と pl2pl 自体の両方に適用)
- 読みやすさと保守: 人が読んで直せる形にする。小さい関数、意味の分かる名前、必要な所だけの短いコメント、整形済み(`rustfmt` などで通る形)。
- 高速: 不要な依存や処理を足さない。Rust・RPoem・RPoRea・RMojo などの速い組み合わせを優先して選べるようにする。
- 高セキュリティ: 依存は版の系列を固定し、本文の大きさの上限、待ち受けは 127.0.0.1、`nosniff`、秘密を書かない、新しい REST は作らない(Connect のみ)。
- 開発効率: そのままビルドして動き、手直しの場所が分かること。変換できない所は黙って捨てず報告する。
- 現状: 既存の出力すべてがこの方針を満たすことは未確認です。出力を直すたびに実際にビルド・実行して確かめます。

**English** (user instruction; applies to pl2pl's output and to pl2pl itself)
- Readable and maintainable: people must be able to read and change it. Small functions, meaningful names, short comments only where needed, formatter-clean.
- Fast: no unneeded dependencies or work; prefer making fast stacks (Rust, RPoem, RPoRea, RMojo) selectable.
- Secure: pinned release lines, request body limits, bind to 127.0.0.1, `nosniff`, no secrets, no new REST (Connect only).
- Productive: builds and runs as generated, with clear places to edit; anything not converted is reported, never silently dropped.
- Status: not every existing output has been checked against this. Each change to an output is verified by building and running it.


## 2026-12-08 追記: Go・C#・JavaScript から Rust への変換(最初の一歩) / go2rust, cs2rust, js2rust
**日本語**: 新しい変換器 `go2rust`(`src/go2rust.rs`)・`cs2rust`(`src/cs2rust.rs`)・`js2rust`(`src/js2rust.rs`)を追加した。**検証の決まり**: 対応と書くのは、元の言語の本物の処理系と出力を比べて一致してから(Go は WSL の `go run`、C# は `dotnet run`、JavaScript は Node.js ではなく RNode.js〈`F:\RNode.js`、`cargo build --release --features boa`〉)。見本は `F:\_work_fresh\{gotest,cstest,jstest}`。**編集の落とし穴**: Python 経由で Rust のソースを書き換えると `\n` が本物の改行になる・`\b` が制御文字になる。正規表現や `\n` を含む編集は raw 文字列(`r'''..'''`)の Python か、直接の編集で行う。**注意**: 変換できない文は TODO とレポートに出すが、結果が違うままコンパイルが通ることがある。必ずレポートを読むこと。
**English**: Added `go2rust`, `cs2rust` and `js2rust`. **Verification rule**: declare a feature supported only after its output matches the real toolchain (`go run` in WSL, `dotnet run`, and RNode.js rather than Node.js for JavaScript). Samples live in `F:\_work_fresh\{gotest,cstest,jstest}`. **Editing pitfall**: editing Rust source through Python turns `\n` into real newlines and `\b` into a control character; use raw strings or edit directly. **Caution**: unconverted statements are reported as TODO, yet the result can still compile and behave differently; always read the report.

**追記 / Update (2026-12-08, js2rust 6)**: 毎回の巡回の最初に README・CLAUDE・PORTING・POLICY を読み、終わりに4つとも日英で書く(ユーザー指示)。あわせて、毎回 VPS へ ff 反映し、お引越し可能な再開メッセージを PORTING.md 末尾へ書く。js2rust はオブジェクト(数値のみ)を `struct Obj_<変数名>` にする。*At the start of every patrol read README, CLAUDE, PORTING and POLICY, and at the end write to all four in Japanese and English (user instruction); also fast-forward the VPS and write a portable resume message at the end of PORTING.md each time. js2rust turns numeric-only objects into `struct Obj_<name>`.*

## pl2pl — shared review / 共通レビュー

Keep offline conversion, compiler checks and execution results separate.

オフライン変換、コンパイル、実行の結果を分けて記録します。

Use the checks in [AGENTS.md](AGENTS.md) for Claude, ChatGPT and Codex. / Claude、ChatGPT、Codex で同じ確認手順を使います。

## pl2pl — proposal review / 設計案の確認

Treat aruaru-llm recommendations as advisory. Flag unsupported Hook lifecycles and overlapping memory copies for manual review.

aruaru-llm の提案は判断材料とし、未対応の Hook ライフサイクルと領域が重なるコピーは手動確認の対象にします。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 [AGENTS.md](AGENTS.md)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Enforce hard conflicts with rules and let aruaru-llm rank valid choices. Measure false positives on known combinations.

明確な競合は規則で除外し、有効な候補を aruaru-llm で順位付けします。既知の組み合わせで誤検出を測ります。


## VPS · site-check

Inspect the site-check journal before changing services. / サービス変更前に検査ログを確認します。

## Liquid

The Python rendering test pins `python-liquid==2.2.1` in `tests/render/requirements.txt`. Refresh the isolated test environment before checking escaped titles.

Pythonの描画テストでは `tests/render/requirements.txt` で `python-liquid==2.2.1` を指定します。タイトルのエスケープを検証する前に、テスト用仮想環境の依存関係を更新してください。

**毎回読むのは [docs/DIGEST.md](docs/DIGEST.md) だけ。作業のたびに再要約して上書きする。** / Read only docs/DIGEST.md each session; re-summarize and overwrite it after each step.

- 2026-12-21: rust2mojo supports integer structs; 7/7 samples match rustc. / rust2mojo が整数 struct に対応、試料 7/7 が rustc と一致。
## 2026-12-25 (Claude Code) Mojo benchmark / Mojo ベンチ
- EN: Mojo `files()` benchmarked (`scripts/bench-files.py`), insertion sort replaced by `sort`: flat 10k 433.3 -> 132.8 ms. rmojo mode needs RMojo `rmojo-pycompat` (verified `b5a7c61`). Full `cargo test` exit 0. Resume from docs/DIGEST.md.
- JA: Mojo `files()` を計測 (`scripts/bench-files.py`) し、挿入ソートを `sort` に置換: 平坦1万件 433.3 → 132.8 ms。rmojo モードは RMojo `rmojo-pycompat` が必要 (`b5a7c61` で確認)。フル `cargo test` は終了コード 0。再開は docs/DIGEST.md から。

## 2026-12-25 (Claude Code) Re-verification
- `scripts/mojo-diff.sh` with real Mojo 1.2.0: 7/7 samples match (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct).
- RMojo `rmojo-pycompat` is merged into RMojo main (9fcbd05); `PL2PL_MOJO_NATIVE_IO=rmojo` works there (read 11 / write 7 / report 5 matched). This replaces older notes saying the default branch lacks the functions.
- New `scripts/vps-upload.ps1` (`-HostName -User -KeyPath [-Destination] [-DryRun]`). No real VPS upload has been run.

## 2026-12-25 (Claude Code) 再確認
- 本物の Mojo 1.2.0 で `scripts/mojo-diff.sh`: 試料 7/7 が一致 (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct)。
- RMojo `rmojo-pycompat` は RMojo main にマージ済み (9fcbd05)。main で `PL2PL_MOJO_NATIVE_IO=rmojo` が動作 (read 11 / write 7 / report 5 一致)。「既定ブランチに関数がない」という以前の記述はこれで置き換えます。
- `scripts/vps-upload.ps1` を追加 (`-HostName -User -KeyPath [-Destination] [-DryRun]`)。実際の VPS へのアップロードは未実行です。

## 描画互換の記録

Hyper + Tokio + WASM を主構成としても RHTML / HTML5、RCSS / CSS3、RJavaScript / JavaScript、RTypeScript / TypeScript、RBootStrap / Bootstrap を適用できます。対応範囲は実行可能なテストで確認し、未検証のものは未対応または目標として記録します。REST API は追加しません。
### Rendering compatibility records

Hyper + Tokio + WASM may form the main stack while RHTML / HTML5, RCSS / CSS3, RJavaScript / JavaScript, RTypeScript / TypeScript and RBootStrap / Bootstrap are used as appropriate. Verify support with executable tests. Mark unverified technologies as goals or unverified. Do not add REST APIs.

## 2026-12-25 `stars-loop-fix` を `main` へ統合

`main` (studio、インストーラー、Android ラッパー、同梱 RMojo、回帰チェック、変換器の改善) と `stars-loop-fix` を統合しました。`src/py2rust.rs` の競合は `main` 側を採用し、`Regex::new` はキャッシュ版の `rxc` にしました。文書は両方を残し、先頭にこのダイジェスト、続けて README 全文を置いています。

## 2026-12-25 Merge of `stars-loop-fix` into `main`

`main` (studio, installer, Android wrapper, vendored RMojo, regression checks, converter improvements) and `stars-loop-fix` were merged. In `src/py2rust.rs` conflicts, the `main` side was taken and `Regex::new` became the cached `rxc`. Documents keep both sides: this digest first, then the full README.

## VPS の容量を守る決まり (2026-12-29) / Keeping VPS disk usage down
**日本語**: (1) VPS では Rust をビルドしない。手元(PC)でビルドし、できたプログラムだけを送る(VPS でビルドすると数GB以上増える)。(2) ログと自動更新のバックアップには必ず上限(世代数・容量・日数のいずれか)を決め、古いものから消す。上限のないログ・バックアップは追加しない。
**English**: (1) Never build Rust on the VPS; build on the local PC and upload only the built program (a VPS build adds several GB or more). (2) Every log and auto-update backup must have a limit (number of copies, size or age) with the oldest removed first; do not add unlimited logs or backups.

## Web サイト開発と Python→RMojo の方針 (2026-12-29) / Website and Python-to-RMojo policy
**日本語**
- 素人が触るのは HTML・CSS・一部の JavaScript。文章・動画はプログラムと別の HTML に置く(動画は YouTube の URL と題名の1行、表紙は自動表示)。TypeScript・Bootstrap を使う場合も変換は自動にし、素人は HTML だけを触る。今の試作は素の JavaScript(TypeScript・Bootstrap は未使用)。
- 画面側は変換しない。変換・確認の対象は裏側の Python だけ。RMojo は .py を直接実行できるので、中心は「同じ結果になるかの確認」。
- 公開は当面 Python(+FastAPI)版。変換版(RMojo+RFastAPI)は横で同じ試験を続け、完全に一致してから切り替える。
- 確認: `RMOJO=<rmojo の場所> sh experiments/notice/check.sh`。一致しなければ Python 版のまま公開する。
- aruaru-llm は測れる課題で伸ばす: (1) お知らせ欄の追加 (2) 動画一覧ページ (3) 検索・翻訳の欄(問い合わせ欄は除く) (4) 壊れたページの修理。各課題を自動試験で合否判定し、失敗から直す。
**English**
- Non-experts edit only HTML, CSS and a little JavaScript. Text and videos live in HTML, apart from programs (one line per video: YouTube URL and title; the cover frame is shown automatically). If TypeScript or Bootstrap is used, building must be automatic and non-experts still touch only HTML. The current prototype is plain JavaScript (no TypeScript or Bootstrap).
- The front end is not converted; only the Python back end is converted and checked. RMojo runs .py files directly, so the main job is checking for identical results.
- The public site runs the Python (+FastAPI) version for now. The converted version (RMojo+RFastAPI) is tested alongside and switched in only after results match completely.
- Check: `RMOJO=<path to rmojo> sh experiments/notice/check.sh`. If it differs, keep publishing the Python version.
- Grow aruaru-llm with measurable tasks: (1) add a news section (2) build a video list page (3) add search and translation boxes (no contact form) (4) repair a broken page. Judge each with automated tests and fix the failures.

### aruaru-llm の目標 (2026-12-29 追記) / Goal for aruaru-llm
**日本語**: Google と GitHub の検索・調査をしながら、ChatGPT や Codex に似た複数のオープンソース版の良い所を取り入れたハイブリッド型(良い所どり)として、PC・タブレット・スマホ対応の Web サイトとスマホアプリを新しく作れるようにする。上の4つの課題は、その上達を測る最初の試験で、次にスマホ表示の確認とスマホアプリ作成の課題を足す。取り込む前にライセンスを確認し、表示義務を守る。(目標であり、まだ未達。)
**English**: aruaru-llm should research with Google and GitHub search and, as a hybrid that takes the best of several open-source tools similar to ChatGPT and Codex, be able to build new websites (PC, tablet, phone) and smartphone apps. The four tasks above are the first tests of progress; phone-layout checks and app-building tasks come next. Check licences and keep required notices before reusing code. (A goal, not yet achieved.)
**日本語(動作環境)**: aruaru-llm は Linux サーバーでも、Windows・macOS・Linux の PC でも動くことを目標にする。(目標であり、未確認。)
**English (platforms)**: aruaru-llm should run on Linux servers and on Windows, macOS and Linux desktops. (A goal, not yet verified.)

## aruaru-llm の機能目標と鍵の扱い (2026-12-29 追記) / aruaru-llm features and key handling
**日本語(目標・未実装を含む)**
- チャット形式。ファイル添付に対応。
- アプリ版: Windows・macOS・Linux・Android(スマホ・タブレット)・iPhone・iPad。Linux サーバーでも動く。
- 利用者が指定したローカルの鍵・トークンのファイルを読み、VPS・レンタルサーバー・GitHub への push・アップロード・ダウンロード、ファイルの読み書きを自動化する。
**鍵の扱い(守る決まり)**
- 読むのは利用者が指定したファイルだけ。勝手に探し回らない。
- 中身を画面・ログ・コミットに出さず、AI の提供元にも送らない。
- push・アップロード・配備・削除は、送り先と内容を見せて、利用者の了承後に実行する(許可範囲を事前に決めた自動化は、その範囲内だけ)。
**English (goals, not all implemented)**
- Chat interface with file attachments.
- Apps for Windows, macOS, Linux, Android (phones and tablets), iPhone and iPad; also runs on Linux servers.
- Reads key or token files the user points to, and automates push, upload, download and file read/write for a VPS, rental server or GitHub.
**Key handling (rules)**
- Read only the files the user names; never search for keys.
- Never show their contents on screen, in logs or in commits, and never send them to an AI provider.
- Show the destination and content and get approval before push, upload, deploy or delete (pre-approved automation stays within its stated scope).

## 目標・進め方・再開 (2026-12-29 追記) / Goals, workflow and resume
**日本語(目標・未達を含む)**
- aruaru-llm: Google と GitHub で調査し、ChatGPT や Codex に似たオープンソース版の良い所を取り入れて(ライセンス確認)、Web・スマホアプリ・組み込み・ドライバー・OS を自動開発/DEBUG。Linux サーバー、Windows・macOS・Linux・Android・iPhone・iPad。チャットと添付。
- 鍵・トークン: 指定されたファイルだけ読む。表示・ログ・コミット・AI 送信をしない。push・アップロード・配備・削除は了承後。
- Web サイト: 素人は HTML・CSS・一部の JavaScript だけ。公開は Python 版、RMojo+RFastAPI は結果が完全一致してから切替。
- VPS で Rust をビルドしない。ログと控えは上限つき。
- 再開: 「作業フォルダ f:\sandbox 再開して」→ `F:\sandbox\RESUME29.md` を読み、日本語で続ける。
**English (goals, not all achieved)**
- aruaru-llm: research with Google and GitHub, combine strengths of open-source tools similar to ChatGPT and Codex (check licences), and build and debug websites, phone apps, embedded software, drivers and OSes, on Linux servers, Windows, macOS, Linux, Android, iPhone and iPad, with chat and attachments.
- Keys and tokens: read only named files; never show, log, commit or send them to an AI; get approval before push, upload, deploy or delete.
- Websites: amateurs edit only HTML, CSS and some JavaScript; publish the Python version until RMojo+RFastAPI matches exactly.
- Never build Rust on the VPS; limit logs and backups.
- Resume: say "resume in f:\sandbox", read `F:\sandbox\RESUME29.md`, reply in Japanese.

## aruaru-llm の運用 (2026-12-29 追記) / Running aruaru-llm
**日本語**: aruaru-llm は VPS で1つだけ動かし(非同期・マルチスレッド)、open-sec・pl2pl・各サイトで共用する(分身の術でメモリ節約)。公開ページ https://easy-web.tokyo/aruaru-llm で翻訳と検索を試せる。入口 `/aruaru-api/` は easy-web.tokyo だけにあり(aruaru.tokyo・audiocafe.tokyo はただのホームページなので置かない)、回数制限つき(全サイト合計)で翻訳と検索だけ。デスクトップ版は Windows と Linux(v0.2.7)。macOS 版、公開チャット、open-sec・pl2pl との自動接続は未実装。
**English**: One async, multi-threaded aruaru-llm instance on the VPS is shared by open-sec, pl2pl and the sites to save memory. Try translation and search at https://easy-web.tokyo/aruaru-llm. The `/aruaru-api/` entry exists only on easy-web.tokyo (aruaru.tokyo and audiocafe.tokyo are plain homepages and do not use it), rate limited (shared total), translation and search only. Desktop builds: Windows and Linux (v0.2.7). Not yet: macOS, public chat, automatic use from open-sec and pl2pl.

## pl2pl の提供方法 (2026-12-29 追記) / How pl2pl is delivered
**日本語(予定)**: pl2pl はダウンロードして使う。オフラインで動くブラウザーアプリとし、更新や aruaru-search を使うときだけオンラインにする。現状: 配布物(v0.2.4、Windows・macOS・Linux)と `self-update` はある。オフラインのブラウザーアプリ化と aruaru-search 連携は未実装または未確認。
**English (planned)**: pl2pl is downloaded and runs as an offline browser app; it goes online only for updates and aruaru-search. Now: release v0.2.4 (Windows, macOS, Linux) and `self-update` exist; the offline browser app and aruaru-search use are not implemented or not verified.

## pl2pl の配布と利用 (2026-12-29 追記) / pl2pl distribution and use
**日本語(予定)**: pl2pl は open-easy-web の上で動く、基本オフラインのブラウザーアプリ。入手は https://easy-web.tokyo/pl2pl/ 、https://easy-web.tokyo/pl2pl/demo/ 、GitHub の紹介ページから。インストール後は https://easy-web.tokyo/pl2pl にアクセスして使える。各利用者は open-easy-web で、好きなドメイン・IP アドレス・無料ドメインのどれかで自分の運用もできる。現状: ダウンロードページはある(v0.2.4)。open-easy-web 上での pl2pl の動作とドメイン設定は未確認。`/pl2pl/demo`(末尾の / なし)は別の画面へ転送される(ows-static の転送が前置きを落とすため)。
**English (planned)**: pl2pl is a mostly offline browser app running on open-easy-web. Get it from https://easy-web.tokyo/pl2pl/, https://easy-web.tokyo/pl2pl/demo/ or the GitHub page; after installing, use it through https://easy-web.tokyo/pl2pl. Users may also run their own with a domain, IP address or free domain via open-easy-web. Now: the download page exists (v0.2.4); running pl2pl under open-easy-web and its domain setup are not verified; `/pl2pl/demo` without the trailing slash redirects elsewhere (ows-static drops the prefix).

## pl2pl の配布と利用 (2026-12-29 追記) / Distribution and use
**日本語(予定)**: pl2pl は open-easy-web 上で動く、基本オフラインのブラウザーアプリ。入手元は https://easy-web.tokyo/pl2pl/ 、デモは https://easy-web.tokyo/pl2pl/demo 、GitHub の紹介ページ。インストール後は利用者の環境の `/pl2pl` で使う。利用者は open-easy-web で独自ドメイン、IP アドレス、無料ドメインのどれかを選ぶ。Cloudflare もおすすめの選択肢にする(注意: Cloudflare に無料ドメインはない。固定の公開には Cloudflare DNS 上のドメインが必要で、無料の trycloudflare.com は起動のたびに変わる試験用)。外部に公開するときはログインを必須にする。現状: open-easy-web の対応は DuckDNS で、Cloudflare は未実装。/pl2pl/demo は /demo/ (open-easy-web の画面) に移るため要修正。
**English (planned)**: pl2pl runs on open-easy-web as a mostly offline browser app. Get it from https://easy-web.tokyo/pl2pl/ (demo /pl2pl/demo) or the GitHub page; after installing, use it at `/pl2pl` on your own host. Choose your own domain, an IP address or a free domain; offer Cloudflare too (Cloudflare gives no free domains; a stable public name needs a domain on Cloudflare DNS, and free trycloudflare.com names change on each start and are for testing). Require login when exposed. Now: open-easy-web supports DuckDNS only; /pl2pl/demo redirects to /demo/ and needs fixing.

## 段取り表と開発依頼機能の設計 (2026-12-29) / Work plan and remote development design

**日本語**(設計のみ。未実装)

進め方: 同時に進めるのは1件。各件は合格条件を先に書き、自動試験が通ったら commit・push。ビルドと試験は手元の PC(VPS で Rust はビルドしない)。公開・配備・削除は了承後。

| 段階 | 内容 | 合格条件 |
|---|---|---|
| 0 未確認の確認 | 公開ページの翻訳・検索ボタンをブラウザーで確認、翻訳の品質(「こんにちは」→「Hello to」)、/pl2pl/demo の転送先、Cloudflare を実アカウントで確認、open-sec 台帳の GitHub 反映 | 各件に「確認済み/不具合」を記録 |
| 1 設計 | 下の開発依頼機能の権限・画面・失敗時の戻し方 | 利用者が了承 |
| 2 ひな形 | スマホから依頼を登録 → PC の作業役が受け取り、結果を返す(読み取りのみ) | 依頼と結果がスマホに表示される |
| 3 基本 | GitHub の作業ブランチへ自動で書き込み、試験し、差分を表示 | お知らせ欄の修正が試験に合格 |
| 4 応用 | 承認1回で main へ取り込み、VPS は自分で取得して反映。失敗時は前の版へ戻す | 反映と戻しの両方を試験 |
| 5 発展 | pl2pl 変換の自動 DEBUG、添付ファイル、Android/iOS アプリ化 | 課題ごとの自動試験 |

開発依頼機能の設計:
- 画面はまず Web 版1つ(PC・タブレット・スマホ共通、ホーム画面に追加できる形)。端末アプリは段階5。
- 流れ: スマホ/Web → aruaru-llm(VPS、依頼の受付だけ)→ PC の作業役(取りに行く方式、ビルドと試験)→ GitHub の作業ブランチ → 承認 → main → VPS が取得。
- VPS の SSH 鍵は Web に置かない。GitHub は対象リポジトリだけに限った権限のトークン。鍵とトークンは表示・記録・AI 送信をしない。
- ログインと2段階認証が必須。main への取り込み・配備・削除は毎回承認。作業ブランチへの書き込みと試験は自動。
- 未決: コードを書くモデル。今の aruaru-llm は実用的なコードを書けない。(a) PC で動く大きめのローカルモデル、(b) 利用者自身の外部 API キー、のどちらを使うか。

**English** (design only, not implemented)

One item at a time, pass condition first, commit and push once automated tests pass; build and test on the local PC (no Rust builds on the VPS); publish, deploy and delete only after approval. Stages: 0 verify open items (web demo buttons, translation quality, /pl2pl/demo redirect, Cloudflare with a real account, open-sec ledger on GitHub), 1 design, 2 prototype (phone files a request, a PC worker returns a read-only result), 3 basic (worker writes to a GitHub work branch, tests, shows the diff), 4 applied (one approval merges to main, the VPS pulls, rollback on failure), 5 advanced (pl2pl auto debug, attachments, Android/iOS apps).

Remote development: one web app first. Phone/web → aruaru-llm on the VPS (queue only) → PC worker (pulls jobs) → work branch → approval → main → VPS pulls. No VPS SSH key in the web app; repo-limited GitHub token; never show, log or send secrets to AI; login with 2FA; approval for merge, deploy and delete. Open decision: which model writes code (a larger local model on the PC, or the user's own external API key), since aruaru-llm cannot yet write useful code.

**追記 2026-12-29**: open-easy-web に Cloudflare の動的DNS(自分のドメインの A/AAAA 更新、ローカルモード)を実装済み。Tunnel は未実装。 / Cloudflare dynamic DNS for your own domain is implemented in open-easy-web local mode; Tunnel is not.
