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
