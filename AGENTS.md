# pl2pl — Codex / ChatGPT

Rust memory interoperability · [日本語](docs/memory/ja/AGENTS.md) · [English](docs/memory/en/AGENTS.md) · [العربية](docs/memory/ar/AGENTS.md) · [فارسی](docs/memory/fa/AGENTS.md) · [Українська](docs/memory/uk/AGENTS.md) · [Español](docs/memory/es/AGENTS.md) · [Français](docs/memory/fr/AGENTS.md) · [Deutsch](docs/memory/de/AGENTS.md) · [Português](docs/memory/pt/AGENTS.md) · [Italiano](docs/memory/it/AGENTS.md) · [简体中文](docs/memory/zh-CN/AGENTS.md) · [繁體中文](docs/memory/zh-TW/AGENTS.md) · [한국어](docs/memory/ko/AGENTS.md) · [Русский](docs/memory/ru/AGENTS.md) · [हिन्दी](docs/memory/hi/AGENTS.md) · [Bahasa Indonesia](docs/memory/id/AGENTS.md) · [Tiếng Việt](docs/memory/vi/AGENTS.md) · [ไทย](docs/memory/th/AGENTS.md) · [Türkçe](docs/memory/tr/AGENTS.md) · [Polski](docs/memory/pl/AGENTS.md) · [Nederlands](docs/memory/nl/AGENTS.md) · [বাংলা](docs/memory/bn/AGENTS.md) · [Svenska](docs/memory/sv/AGENTS.md)

<!-- pl2pl-platforms:start -->
## Release and migration checklist · 2026-12-21

1. Read the matching policy and porting sections. Keep new instructions, examples, flags and status synchronized across the English and Japanese README, PORTING, AGENTS and POLICY pairs. Preserve existing history and generated guide markers.
2. Before reuse, check the source revision, license, working tree and project instructions. Use the adjacent `.pl2pl.md` and `.pl2pl.json` as navigation aids. Never execute downloaded code automatically.
3. Keep RMojo on Windows and Mojo on other systems as the application-layer targets. Validate RFaRea integration before translating the HP-UX calculator to Python/Flask. Record unsupported syntax explicitly.
4. Test source conversion, compilation, runtime output and installation separately. Distinguish simulator, cross-build, native and provider tests. Recheck the 35 generation cases and 30 languages × 12 category previews when relevant.
5. Review the staged diff. Exclude private paths, signing material, downloaded projects and databases. Verify the public tag, assets and checksums before announcing a release.
<!-- pl2pl-platforms:end -->



## Working in pl2pl

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

The portable calculator accepts a single integer variable. Compare printed values after conversion and test overflow rejection at ±1000000000.

Keep offline conversion, compiler checks and execution results separate.

ポータブル計算例で扱える整数変数は1個です。変換前後の出力を比較し、±1000000000 が拒否されることも確認します。

オフライン変換、コンパイル、実行の結果を分けて記録します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.

For Java/PHP/Python hosts that call Go or Rust, preserve and report the native boundary instead of claiming the dependency was translated with its wrapper. Choose one server framework per service. Use checked integer handles for Rust low-memory APIs. Follow [the interop catalog](docs/INTEROP-STACKS.md) and [Japanese agent guide](AGENTS.japan.md); keep the major operating policy synchronized in English and Japanese.

## pl2pl — proposal review / 設計案の確認

Treat aruaru-llm recommendations as advisory. Flag unsupported Hook lifecycles and overlapping memory copies for manual review.

aruaru-llm の提案は判断材料とし、未対応の Hook ライフサイクルと領域が重なるコピーは手動確認の対象にします。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Enforce hard conflicts with rules and let aruaru-llm rank valid choices. Measure false positives on known combinations.

明確な競合は規則で除外し、有効な候補を aruaru-llm で順位付けします。既知の組み合わせで誤検出を測ります。

## Delivery / 反映手順

For each change, read and update both READMEs, PORTING.md, POLICY.md and AGENTS.md. Test, commit, push and verify the revision on the VPS. Keep VPS uploads separate from public releases.

変更ごとに日英 README、PORTING.md、POLICY.md、AGENTS.md を確認・更新します。テスト、コミット、push 後に VPS の反映先でコミットを照合します。VPS への転送と一般公開は区別します。

Verify the SHA-256 hashes after uploading build artifacts to the revision-specific VPS directory.

VPS のコミット別ディレクトリへ成果物を転送した後、SHA-256 を照合します。

## Linux x64 · HTTPS

Fetch the public Linux download over HTTPS and verify SHA-256 after each release. / 公開後は Linux 版を HTTPS で取得して SHA-256 を確認します。

## Resume checkpoint / 再開時の確認

2026-12-18: The public Linux x64 binary matched the published SHA-256 and passed `bash tests/portable-matrix.sh /path/to/pl2pl-portable` under WSL Ubuntu 24.04. All eight targets and silent Go passed. Repeat this against each newly published binary.

2026-12-18: 公開 Linux x64 バイナリは公開 SHA-256 と一致し、WSL Ubuntu 24.04 で `bash tests/portable-matrix.sh /path/to/pl2pl-portable` に合格しました。8言語の対象と無出力 Go がすべて合格しました。新しいバイナリを公開するたびに同じ確認を行ってください。

## 2026-12-19 · Portable calculator / 軽量計算器

Update [the handoff](docs/RESUME.md) each session and include a portable resume message with the revision, checks, blockers and next action. / 毎回、再開文書を更新し、リビジョン・試験・障害・次の作業を含む移行用メッセージを回答に掲載します。

## 2026-12-19 / Runtime checks / 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

WSL Ubuntu 24.04 で Julia 1.10.10、Nim 1.6.14、Crystal 1.11.2、Gleam 1.9.1（gleam_stdlib 0.44.0、Erlang OTP 25）が整数変数1個の往復試験に合格し、42、-8、0 を出力しました。Gleam の初回実行時にはパッケージの取得が必要です。

`bash tests/portable-extra.sh /path/to/pl2pl-portable`

## Renderer handoff / 描画試験の再開

Use fresh output directories per [render test](docs/RENDER.md). Keep live inference separate from stub tests. / 毎回新規出力先で検証し、実モデルと模擬試験を区別します。


## VPS · site-check

Test missing content and retries before deployment. / 配備前に欠落と再試行をテストします。

## Liquid

The Python rendering test pins `python-liquid==2.2.1` in `tests/render/requirements.txt`. Refresh the isolated test environment before checking escaped titles.

Pythonの描画テストでは `tests/render/requirements.txt` で `python-liquid==2.2.1` を指定します。タイトルのエスケープを検証する前に、テスト用仮想環境の依存関係を更新してください。

## 2026-12-21 · Stars loop / 高星リポジトリ試験

`python3 -I scripts/stars-loop.py PL2PL_BIN WORKDIR --lang python --n 1` picks a random high-star GitHub repo, converts it, runs `cargo check` separately and appends a row for aruaru-db. A step over 60 s is flagged `HANDOFF_LOCAL`: continue development, TEST and DEBUG on the local PC (F:\) instead of the cloud. Local edits to F:\pl2pl may be uncommitted; fetch a branch, never overwrite. / 60秒を超える工程は `HANDOFF_LOCAL` と表示し、クラウドではなくローカルPCで開発・TEST・DEBUGを続けます。F:\pl2pl の未コミット編集は上書きせず、ブランチで受け取ります。

First real-repo findings: py2rust panicked on an unregistered class (fixed, TODO emitted) and recompiled regexes per line (quadratic; 1200 lines 55 s to 1.9 s, cached). A 180-file repo still takes about 94 s: measured, not yet fixed. 295 unit tests pass; compiler check of the converted output is not yet run.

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


## rust2mojo 第一歩 / rust2mojo first step (2026-12-21 16:45)

**日本語**: `pl2pl rust2mojo` を追加(Mojo 1.3 向け: 型付き def、var、`{}` の format、`raises`、`_fmtp`/`_f64` 補助)。rustc と `mojo run` の出力比較(`scripts/mojo-diff.sh`、試料 `tests/mojo/`)で **7 件中 6 件一致**(配列を含む)。未了: 構造体(`d1_struct`)、丸めは偶数丸め(ちょうど中間で Rust と差)、`{:.2f}` は Mojo 側が未対応のため補助関数経由。RMojo 側(`rmojo-pycompat` d0765d0)は同じ5件で rustc と一致。**VPS へのアップロードは未実施**(接続情報がこの環境に無い)。
**English**: Added `pl2pl rust2mojo` (Mojo 1.3: typed def, var, `{}` format, `raises`, `_fmtp`/`_f64` helpers). Differential check rustc vs `mojo run` (`scripts/mojo-diff.sh`, samples in `tests/mojo/`): **6 of 7 match** (arrays included). Not done: structs (`d1_struct`); round-half-even differs from Rust on exact ties; `{:.2f}` unsupported by Mojo so a helper is used. RMojo (`rmojo-pycompat` d0765d0) matches rustc on the same 5. **VPS upload NOT done** (no connection details available here).

**再開メッセージ / Resume message**
> pl2pl の続き。ブランチ `stars-loop-fix`。次: (1) `d1_struct`(`@fieldwise_init struct`)、(2) `bash scripts/mojo-diff.sh target/release/pl2pl tests/mojo` を全件一致に、(3) `src/util.rs` を rust2mojo で変換し RMojo で実行、(4) VPS 接続方法をユーザーに確認。ビルドは短い `cargo build --release`、重い作業はバックグラウンドで。
> Continue pl2pl on branch `stars-loop-fix`. Next: struct support, make mojo-diff all-match, convert `src/util.rs` and run it on RMojo, ask the user how to reach the VPS. Keep builds short; run heavy work in the background.

## 2026-12-21 16:58 再開メッセージ / Resume message

再開時に [docs/DIGEST](docs/DIGEST) を読みます。 / Start each session with [docs/DIGEST](docs/DIGEST).

- 2026-12-21: rust2mojo supports integer structs; 7/7 samples match rustc. / rust2mojo が整数 struct に対応、試料 7/7 が rustc と一致。

## Single-element port

Before ending or pausing each session, overwrite `docs/DIGEST` with a resume message usable from another account without prior chat history. Update README, PORTING, AGENTS and POLICY in both languages. Keep `docs/DIGEST` and `docs/DIGEST.md` identical, with a fresh-clone command, results, limits and next steps. Publish only the bilingual public guide to the home and pl2pl pages via the authorized VPS connection. Verify both URLs. Report missing access instead of claiming deployment.

Review the marked sections in all eight files each time. Inspect the output of `node scripts/public-guides.cjs` and replace only `#pl2pl-public-guides` on both pages. Keep handoff notes and environment details outside these sections.

<!-- public-guide -->
## Working with an AI assistant

Specify the source language, target language or framework, files the assistant may change and expected output. Ask it to list unsupported constructs and report which tests actually ran. Review the diff before accepting changes. Ask for a comparison with and without `--rmojo`, including rejected inputs. Also verify the standalone portable build. After changing single-element conversion, run `bash port/check-cli.sh` to check rejection of unsupported inputs too. Check React round trips with LF and CRLF and reject trailing statements.
<!-- /public-guide -->

## Latest documents on GitHub

Keep the direct branch links in `scripts/public-guides.cjs`. Verify file availability before adding a language link. Use a shared link where no separate translation exists.

[https://easy-web.tokyo/#pl2pl-public-guides](https://easy-web.tokyo/#pl2pl-public-guides) · [https://easy-web.tokyo/pl2pl/#pl2pl-public-guides](https://easy-web.tokyo/pl2pl/#pl2pl-public-guides)

After changing the Windows bundle, rebuild both executables and run `installer/check-installed.ps1` to check five file hashes, conversion and uninstallation.

## rust2mojo / util::read

With one argument, `scripts/check-read.sh` checks Mojo only. Run `scripts/check-line-of.sh` in default mode with both Mojo and RMojo to check compatibility.

## rust2mojo / RMojo 52f9dfe

Run `bash scripts/check-read.sh target/debug/pl2pl rmojo` to verify 11 outputs and rejection of unlisted input.

## rust2mojo / util::write

Run both `scripts/check-write.py` and `scripts/check-read.sh` to check that output permissions and startup snapshots are independent.

## rust2mojo / util::write_report

After changing `write` or `write_report`, check formatting and destinations with `scripts/check-report.py`. Report unrecognized implementations as omitted.

## Session shutdown and resume triggers

When the user says “再開して” or asks to resume, read `docs/DIGEST.md`, verify branch, HEAD and worktree, then continue its next task. When the user says “シャットダウンします” or asks to end or switch sessions, record actual state, tests, uncommitted changes, blockers and next action in both DIGEST files, verify they match, then commit and push only handoff files. Preserve unrelated changes and exclude `.tmp-*`. These triggers run when the user sends the message, not while Codex is closed.

## Staged self-porting roadmap

Port pl2pl in this order. Do not skip ahead or describe a later stage as complete until its generated application builds and its acceptance checks pass.

1. Rust to Python with pl2pl, then integrate FastAPI.
2. Python to Mojo with pl2pl, then integrate RFastAPI.
3. Mojo to RMojo with pl2pl, then integrate RFastAPI.
4. RMojo with RFastAPI to RMojo with RFastAPI and Reaxt, using pl2pl.
5. RMojo with RFastAPI and Reaxt to RMojo with RFaRea, using pl2pl, as the final primary application.

For each stage, preserve the previous stage as the behavioral reference. Record generated files and every reported omission. Implement reported omissions or explicitly defer them with a reason. Run unit and integration tests, compare representative command outputs and exit codes, and verify the stage can build and start without the previous-stage runtime. Advance only when these checks pass. Keep REST out of the architecture. Use GraphQL Federation, ConnectRPC or gRPC for service contracts.

## Self-port acceptance gates

- The conversion report is reviewed and contains no unexplained omissions.
- Core CLI behavior, diagnostics, conversion outputs, errors and exit codes are covered by tests.
- The stage builds and starts from a clean checkout using documented commands.
- Output comparisons against the preceding stage pass on the shared fixture set.
- Stage-specific dependencies and limitations are documented in English and Japanese.

## 2026-12-25 (Claude Code) Re-verification
- `scripts/mojo-diff.sh` with real Mojo 1.2.0: 7/7 samples match (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct).
- RMojo `rmojo-pycompat` is merged into RMojo main (9fcbd05); `PL2PL_MOJO_NATIVE_IO=rmojo` works there (read 11 / write 7 / report 5 matched). This replaces older notes saying the default branch lacks the functions.
- New `scripts/vps-upload.ps1` (`-HostName -User -KeyPath [-Destination] [-DryRun]`). No real VPS upload has been run.

## 2026-12-25 (Claude Code) 再確認
- 本物の Mojo 1.2.0 で `scripts/mojo-diff.sh`: 試料 7/7 が一致 (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct)。
- RMojo `rmojo-pycompat` は RMojo main にマージ済み (9fcbd05)。main で `PL2PL_MOJO_NATIVE_IO=rmojo` が動作 (read 11 / write 7 / report 5 一致)。「既定ブランチに関数がない」という以前の記述はこれで置き換えます。
- `scripts/vps-upload.ps1` を追加 (`-HostName -User -KeyPath [-Destination] [-DryRun]`)。実際の VPS へのアップロードは未実行です。


## 作業ダイジェスト（2026-12-24）

検証結果は README.japan.md と README.md を同時に更新して記録します。VPS の配置先が確定していない場合はアップロードを保留し、リポジトリのコミットと push は個別に検証します。

## 描画互換の記録

Hyper + Tokio + WASM を主構成としても RHTML / HTML5、RCSS / CSS3、RJavaScript / JavaScript、RTypeScript / TypeScript、RBootStrap / Bootstrap を適用できます。対応範囲は実行可能なテストで確認し、未検証のものは未対応または目標として記録します。REST API は追加しません。
### Rendering compatibility records

Hyper + Tokio + WASM may form the main stack while RHTML / HTML5, RCSS / CSS3, RJavaScript / JavaScript, RTypeScript / TypeScript and RBootStrap / Bootstrap are used as appropriate. Verify support with executable tests. Mark unverified technologies as goals or unverified. Do not add REST APIs.

<!-- pl2pl-native-self -->
## Windows self-port and RFaRea

On Windows, pl2pl generates RMojo conversion rules from its own Rust syntax table. RMojo handles integer calculation bodies, test combinations and Web predicate code generation. RFaRea renders the history heading. The CLI, input validation, other converters and aruaru-db remain in Rust. Predicate checks cover only the tested conditions within each file.

Choose an unused output filename. Standalone execution requires an RMojo build with RFaRea support. Run the last command in the history directory to regenerate results.html.

```text
pl2pl self-port rmojo src/portable.rs converter.py
rmojo run converter.py
pl2pl test --out target/rmojo-check
pl2pl github results
```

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
