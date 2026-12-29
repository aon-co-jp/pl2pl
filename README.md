<!-- memory-guides:start -->
**[Interoperability guides in 23 languages](0-LATEST-GUIDES.md)** · [README](docs/memory/en/README.md) · [PORTING](docs/memory/en/PORTING.md) · [AGENTS](docs/memory/en/AGENTS.md) · [POLICY](docs/memory/en/POLICY.md)

Recently updated guides · [All 92 guides by latest change](0-LATEST-GUIDES.md)

- 2026-12-20 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-20 · [English / README](docs/memory/en/README.md)
- 2026-12-20 · [العربية / README](docs/memory/ar/README.md)
- 2026-12-20 · [فارسی / README](docs/memory/fa/README.md)
- 2026-12-20 · [Українська / README](docs/memory/uk/README.md)
<!-- memory-guides:end -->

# pl2pl

## 2026-12-25 Merge of `stars-loop-fix` into `main`

`main` (studio, installer, Android wrapper, vendored RMojo, regression checks, converter improvements) and `stars-loop-fix` were merged. In `src/py2rust.rs` conflicts, the `main` side was taken and `Regex::new` became the cached `rxc`. Documents keep both sides: this digest first, then the full README.


Language-conversion tool written in Rust (e.g. `rust2mojo`, `c2rust`, `rust2c`, `rust2f`, `c2f`).
Full history of the previous README is kept in git; this file is a digest only.

## Policy
- No REST API and no versioned API. Use gRPC / Connect only (versionless).
- Finish-everything policy: report "done" only for what was measured; mark the rest "unverified".
- Converted code must be secure, fast, maintainable and commented. No `unsafe` without a reason comment; bind to 127.0.0.1; no secrets.

## Status (2026-12-23, measured)
- Windows `cargo test --offline --bin pl2pl`: `emit_py::tests` 10 passed, `util_files_tests` 4 passed, `mojo` 3 passed, `native` 2 passed.
- Mojo native IO (`PL2PL_MOJO_NATIVE_IO`): mode `1` = reader/writer/`files()`; mode `rmojo` = reader/writer only (host functions `read_utf8_or_ascii`, `write_text_file`).
- WSL `scripts/check-files.py` (mode 1): Mojo matched Rust on 10 cases.
- RMojo: write (`--write-file 'out\PL2PL-REPORT.md'`) and read (`--read-file`) both ran with exit=0.

## Unverified
- Measured (2026-12-25, Mojo 1.2.0, median of 7, `scripts/bench-files.py`): `files()` now uses `sort` instead of insertion sort. Flat 10,000 files: Mojo 433.3 ms -> 132.8 ms (Rust 28.6 / 34.0 ms in the two runs); flat 1,000: 31.0 -> 29.8 ms; nested 10,000: 106.7 -> 104.6 ms. Mojo is still 3.9-7.8x slower than Rust.
- Measured (2026-12-25) with RMojo `rmojo-pycompat` `b5a7c61`: read 11, write 7, report 5 cases matched; permission denials confirmed.
- Measured (2026-12-25, with the sort change): full `cargo test --release --locked` exit 0, 0 failed.
- Measured (2026-12-25, `cf715ac`): full `cargo test --release --locked` on WSL Ubuntu-24.04: 317 passed, 0 failed. The .NET test needs `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`.
## Working notes
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix. Do not add untracked `.tmp-*` or `scripts/env-health.py`.
- No build or test has been run on the VPS.
## 2026-12-25 (Claude Code) Re-verification
- `scripts/mojo-diff.sh` with real Mojo 1.2.0: 7/7 samples match (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct).
- RMojo `rmojo-pycompat` is merged into RMojo main (9fcbd05); `PL2PL_MOJO_NATIVE_IO=rmojo` works there (read 11 / write 7 / report 5 matched). This replaces older notes saying the default branch lacks the functions.
- New `scripts/vps-upload.ps1` (`-HostName -User -KeyPath [-Destination] [-DryRun]`). One real upload (commit `651ca44`) has been run.



<!-- pl2pl-platforms:start -->
## Platforms and verification · 2026-12-21

[v0.2.4](https://github.com/aon-co-jp/pl2pl/releases/tag/v0.2.4) passed installation tests on GitHub runners for Windows x64 and ARM64, Linux amd64 and ARM64, and macOS Intel and Apple Silicon. The desktop CLI and the Windows download dialog are in this release. The following additions have separate build and verification records.

### Choose a runtime

| Environment | Entry point | Evidence and limits |
|---|---|---|
| Browser | `pl2pl-studio.html` | Rust compiled to WebAssembly. Import, convert, save, export a test report. Chromium passed 35 checks at widths 390, 1024 and 1366. |
| Android | `pl2pl-studio.apk` | Signed APK with a local WebView. The emulator passed 35 checks at 1080×2250 and 1920×1200. |
| iPhone / iPad | Safari web app | No native IPA. Physical iOS and iPadOS devices have not been tested. |
| Linux / HPC / IBM Z | `pl2pl-node` | Linux x86-64 ran directly. Arm64, ARMv7, POWER little-endian, RISC-V 64 and s390x ran under QEMU. No z/OS binary. |
| HP-UX / Solaris | `pl2pl-hpux.sh`, `pl2pl-solaris.sh` | Portable shell and AWK calculator. Each matched 48 Rust outputs on Linux. Native installation remains unverified. |

### Local and remote use

Extract the Linux bundle into an empty directory and run the installer there. Use a separate output directory for batch jobs. The SSH example assumes a verified host alias, a remote installation under `~/.local/bin` and a project under `~/pl2pl`.

```sh
sh install-linux.sh
export PATH="$HOME/.local/bin:$PATH"
pl2pl-node test
pl2pl-node batch cobol fastapi ./inputs ./outputs
pl2pl-node ssh compute tools
pl2pl-node ssh compute convert cobol spring-boot < calc.cob > Calculation.java
pl2pl-node ssh compute open codex 'E-commerce（通販サイト）/OpenCalc'
```

Supported launcher names include `codex`, `claude`, `cursor`, `grok`, `gemini`, `copilot`, `aider`, `opencode`, `goose`, `qwen`, `cline`, `kiro`, `gdb` and `lldb`. Install and authenticate the desired tool separately. A launcher entry does not certify a provider session. See [porting](PORTING.md) and [policy](POLICY.md).
<!-- pl2pl-platforms:end -->


## Installers and TEST mode

[Windows x64](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/installer.exe) · [Windows ARM64](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/windows-arm64.zip) · [Linux amd64](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/pl2pl_0.2.4_amd64.deb) · [Linux ARM64](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/pl2pl_0.2.4_arm64.deb) · [Mac Apple Silicon](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/pl2pl-0.2.4-macos-arm64.pkg) · [Mac Intel](https://github.com/aon-co-jp/pl2pl/releases/download/v0.2.4/pl2pl-0.2.4-macos-x64.pkg)

Extract installer.exe from the ZIP on Windows ARM64. Linux and macOS use the CLI. The macOS packages are unsigned.

### Choosing open-sandbox (next build)

New Windows installations include open-sandbox by default. Clear its checkbox or pass `/MERGETASKS=!opensandbox` for an unattended opt-out. On Linux and macOS choose an artifact with `-without-sandbox` in its name to omit the component. This does not remove previous installations. Python 3.10+ is required. Linux also needs bubblewrap and util-linux. Local isolation on macOS is unsupported.

Startup probes Python candidates. Set `OPEN_SANDBOX_PYTHON` to select an executable. `setup` checks WSL, ADB, Rust, Node.js and selected frameworks. `--latest` fetches the highest three-part numeric upstream Git tag on each invocation. `--google` also opens a browser search restricted to the official site for each detected technology. Tags are update candidates. No dependencies or privileges are changed.

`auto` previews the runtime. Pass `--run` to execute. Self-contained Windows EXEs use AppContainer. Linux ELF files and static sites use bubblewrap on Linux or WSL2. Use a dedicated directory for each app or site. The static preview serves the entire directory temporarily on loopback. URLs are fetched with curl only. `--vps` uses open-sandbox and files already installed on the SSH host without uploading files.

Android prefers authorized physical devices and can use running emulators. Select among multiple candidates with `--serial`. ADB operates directly on the device. APK installation requires `--run --install`.

```sh
pl2pl sandbox setup --project . --latest
pl2pl sandbox setup --project . --google
pl2pl sandbox auto app/sample.exe
pl2pl sandbox auto app/program --run --output result
pl2pl sandbox auto site/index.html --run --port 8080
pl2pl sandbox auto site/index.html --distro Ubuntu-F
pl2pl sandbox auto prototype:elf --vps my-host
pl2pl sandbox auto prototype:web --vps my-host
pl2pl sandbox auto android:org.example.app
pl2pl sandbox auto sample.apk --serial emulator-5554
```

On a Windows PC, Linux apps and static sites default to local WSL2. Ubuntu-F is preferred when present. If prerequisites are missing, other WSL2 distributions are checked before launch. Use `--distro Ubuntu-F` to pin the selection. WSL2 failures never trigger an automatic transfer to a VPS.

VPS execution requires explicit selection. Use `prototype:elf` or `prototype:web` for minimal smoke tests. Each creates only a fixed fixture in temporary storage and limits the test to five seconds. No project is uploaded.

### Download from GitHub

Open **pl2pl GitHub Downloads** from the Start menu and enter a GitHub URL or `owner/repo`. Git is required. Searching by stars also requires an authenticated GitHub CLI. Choose the parent directory and project folder option.

| Option | Example location |
|---|---|
| No project folder | `F:\pl2pl\OpenCalc\` |
| Use category | `F:\pl2pl\E-commerce（通販サイト）\OpenCalc\` |
| Custom name | `F:\pl2pl\MyProject\OpenCalc\` |

The 12 built-in categories have offline translations in 30 languages. The Windows display language selects the default, which you can change manually. The folder uses the original English name followed by the selected translation in full-width parentheses. Custom names and repository names stay unchanged. The downloader creates the repository directory automatically and refuses to overwrite an existing directory. It saves a Git working tree and records downloads in `pl2pl\.pl2pl-db`. Switching language leaves existing folders in place.

~~~powershell
pl2pl github download clementwzk/OpenCalc F:\
pl2pl github download clementwzk/OpenCalc F:\ "E-commerce（通販サイト）"
pl2pl github folders F:\
~~~

Use the Windows download history to copy a project path into Claude or Codex. The downloader places `OpenCalc.pl2pl.md` and `OpenCalc.pl2pl.json` beside the repository. The Markdown guide identifies the absolute path, origin, commit and entry points. The JSON also lists all tracked paths. The source and both files work independently of the database. Use the following command to create guides for an existing working tree without modifying its files.

~~~powershell
pl2pl github guide F:\pl2pl\OpenCalc
~~~


Open **pl2pl TEST** in the Start menu for offline checks of code generation, statement order and rejection of invalid input across seven languages and five targets. Generated code is neither compiled nor run. Each run saves a new JSON file under `%LOCALAPPDATA%\pl2pl\TEST`. To select another directory, run the following command.

~~~powershell
pl2pl test --out .\reports
~~~


## Legacy migration and GitHub samples

For initialization, addition, subtraction and printing of one integer x, use the following sources and targets. Match the templates in src/portable.rs.

- Sources — `cobol`, `c`, `cpp`, `fortran`, `pascal`, `php`, `perl`
- Targets — `spring`, `spring-boot`, `fastapi`, `axum`, `poem`

Use authenticated GitHub CLI and Git. GraphQL search saves up to 30 results by stars to JSON and local aruaru-db. Downloads use shallow clones without checkout. Only static text is extracted for React, Vue or Flutter. Reuse report.json for offline conversion. Choose fresh output paths and review licenses before reuse.

~~~powershell
cargo build --locked --bin pl2pl
$env:PL2PL_AUTO_UPDATE='0'
target/debug/pl2pl portable cobol spring-boot F:/pl2pl-matrix/seed.cob
target/debug/pl2pl github list F:/pl2pl-samples
target/debug/pl2pl github search web F:/pl2pl-samples/portfolio-new.json portfolio
target/debug/pl2pl github get F:/pl2pl-samples/portfolio-new.json 1 F:/pl2pl-samples/new react
target/debug/pl2pl github again F:/pl2pl-samples/clementwzk__OpenCalc/preview/report.json vue F:/pl2pl-samples/vue-new
~~~

[Resume instructions](docs/RESUME.md)

### GitHub source test history

The working directory’s `.pl2pl-db` stores sampled source, commits, conversion results and failure reasons. The sampler chooses files under 64,000 bytes from the top 30 repositories by stars per language. A minimal example based on an integer initializer is counted separately from whole-file generation. Compilation and execution are marked unverified. Regenerate history when the worker is not using the database.

~~~powershell
Set-Location F:/pl2pl-real
./real-pl2pl.exe github results
~~~

Open `results.html` to filter by time and keyword.





**[Illustrated mouse guide](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help)**

**User manuals in 23 languages**

[日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)

[User guide, development and security](https://easy-web.tokyo/pl2pl/docs/pl2pl-catalog.html)


Rust memory interoperability · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)

**表付きの読みやすい版 / Easy-to-read version with tables**: [日本語](docs/i18n/ja/README.md) | [English](docs/i18n/en/README.md)


## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RJSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RJSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

## 完成まで作り切る方針 / Finish everything policy (2026-11-27)
**日本語**: 全リポジトリで、**未確認は自動で確認し、未実施は実施し、未了は完成させる**(確認を求めず進める)。使用頻度が低いと判断される機能や、**1から作り直す大規模開発になる内容でも、やめずに最後まで開発・TEST・DEBUGする**(別の方式で済ませない、後回しにしない)。進め方: 調査(英語・日本語の検索とGitHub) → 設計 → 実装 → 実機/実データで確認 → 失敗は原因を直して再試験 → README・CLAUDE・PORTING・POLICY を日英で更新 → push。「できた」と書くのは実測した範囲だけ、確認できなかった所は「未確認」と正直に書く。例外(確認を取る): 元に戻せない削除、秘密の公開、所有者の認証・決済・実機操作が要るもの、利用者のシステム設定の変更。
**English**: In every repository, **verify what is unverified, do what is not yet done, and finish what is unfinished** automatically, without asking. Even features that look rarely used, or work that means **a large rewrite from scratch, are developed, tested and debugged to the end** (no substituting another approach, no postponing). Method: research (English and Japanese search plus GitHub) -> design -> implement -> verify on real devices or data -> fix causes and retest on failure -> update README, CLAUDE, PORTING and POLICY in Japanese and English -> push. Write "done" only for what was measured, and say "unverified" honestly for the rest. Exceptions that still need confirmation: irreversible deletions, publishing secrets, anything needing the owner's authentication, payment or real-device actions, and changes to the user's system settings.
## 2026-11-28 追記: gfortran で実測・Rust の小数表記・rev/step_by / Update: measured with gfortran, Rust float display, rev/step_by
**日本語**: sudo なしで gfortran を用意しました(Ubuntu 公式の `gfortran-15` など4パッケージを `apt-get download` → `dpkg -x` でホーム下に展開、システムには入れない)。これで `tests/xlang-check.sh` が6つの変換すべてを実際にビルド・実行して比べ、**すべて完全一致**しました: c2cpp(gcc↔g++)、cpp2c(g++↔gcc)、rust2c(rustc↔gcc)、**c2f(gcc↔gfortran)**、**rust2f(rustc↔gfortran)**、**f2c(gfortran↔gcc、整数の `print *`)**。これまで「未確認」としていた c2f・rust2f・f2c の gfortran 比較は確認済みになりました。直したこと: (1) Rust の小数 `{}` を C の %g / Fortran の g0 で近似していたのをやめ、Rust と同じ最短表記を出す小さな関数 `rs_f64` を出力に付ける(`0.30000000000000004`・`3`・`100000000000000000000`・`-0.5` が一致)。(2) Fortran で int に収まらない整数リテラルに `_8` を付ける。(3) Rust の `(a..b).rev()`・`(a..=b).rev()`・`.step_by(k)` に対応(`step_by` の後の `rev` は未対応で TODO)。単体テスト72件成功。**限界**: f2c の real の `print *` は gfortran の書式と違う場合がある(実測は整数のみ)。c2f の `%g` は g0 で近似(桁が違う場合あり、レポートに出す)。Rust の小数 `{:N}`(幅だけ)は Fortran では幅を無視。**未了**: 関数・配列・構造体・ポインタ(c2f・rust2c・rust2f)。
**English**: gfortran is now available without sudo (four official Ubuntu packages such as `gfortran-15`, fetched with `apt-get download` and unpacked with `dpkg -x` under the home directory; nothing is installed system-wide). `tests/xlang-check.sh` now builds, runs and compares all six converters, and **all match exactly**: c2cpp (gcc vs g++), cpp2c (g++ vs gcc), rust2c (rustc vs gcc), **c2f (gcc vs gfortran)**, **rust2f (rustc vs gfortran)** and **f2c (gfortran vs gcc, integer `print *`)**. The gfortran comparisons for c2f, rust2f and f2c, previously "unverified", are now verified. Fixes: (1) Rust's float `{}` is no longer approximated with C %g / Fortran g0; the output gets a small `rs_f64` function that prints Rust's shortest form (`0.30000000000000004`, `3`, `100000000000000000000` and `-0.5` match). (2) Integer literals too big for a Fortran default integer get `_8`. (3) Rust `(a..b).rev()`, `(a..=b).rev()` and `.step_by(k)` are handled (`rev` after `step_by` is not, and stays TODO). 72 unit tests pass. **Limits**: f2c's `print *` of reals may differ from gfortran's layout (only integers were measured). c2f's `%g` is approximated with g0 (digits may differ; reported). A width-only `{:N}` on a Rust float is ignored in Fortran. **Open**: functions, arrays, structs and pointers in c2f, rust2c and rust2f.


- 2026-11-29 c2rust: ctype 関数(isalpha/isdigit/isalnum/isspace/isupper/islower/ispunct/toupper/tolower)、`a[i++] = e;`(添字の後置増減)、構造体配列の大域 `static` を追加。単語数え(wordcount)の実用的な C が gcc と出力一致、全サンプル一致・テスト72件成功。/ c2rust: ctype functions, `a[i++] = e;` and file-level struct-array statics added; the word-count sample (a realistic C program) matches gcc, all samples match and 72 tests pass.


- 2026-11-29 c2rust: `continue` を含む一般形の for(更新を `continue` の前に複製、入れ子のループが無いときのみ)、前置の添字増減 `a[--i]`、atof・atol に対応。逆ポーランド電卓(rpn、スタック・switch・三項演算子・文字列の分割)が gcc と出力一致、全サンプル一致・テスト72件成功。/ c2rust: general `for` loops containing `continue` (the step is duplicated before each `continue`; only when there is no nested loop), prefix index `a[--i]`, atof and atol; the RPN calculator sample (stack, switch, ternary, tokenising) matches gcc, all samples match and 72 tests pass.


- 2026-11-29 c2rust: strncpy・strncmp・strchr・strrchr・memset を追加(サンプル strfn が gcc と一致、全サンプル一致・テスト72件成功)。/ c2rust: strncpy, strncmp, strchr, strrchr and memset added (sample strfn matches gcc; all samples match, 72 tests pass).


- 2026-11-29 c2rust: 数値の `typedef`(`typedef unsigned int uint;`)、整数定数の `u` 接尾辞、printf の `%u`、unsigned を64ビット整数で保持(32ビットを超えない範囲で C と同じ値。折り返しは再現しない)。サンプル misc2(再帰・malloc・do-while・`%5.1f`)が gcc と一致、全サンプル一致・テスト72件成功。/ c2rust: scalar `typedef`, the `u` literal suffix, printf `%u`, and unsigned held as a 64-bit integer (same values as C while within 32 bits; wrap-around is not modelled). Sample misc2 matches gcc, all samples match, 72 tests pass.


- 2026-11-29 c2rust: stdint の型(int8_t〜int64_t・uint8_t〜uint64_t・size_t)を既存の整数型へ置き換え(uint32_t 以上は64ビット整数で保持、折り返しは再現しない)。サンプル stdint・matrix(構造体の2次元配列と行列積)が gcc と一致、全サンプル一致・テスト72件成功。/ c2rust: stdint types (int8_t to int64_t, uint8_t to uint64_t, size_t) map to the existing integer types (uint32_t and wider are held as 64-bit; wrap-around is not modelled). Samples stdint and matrix (a struct with a 2-D array, matrix product) match gcc, all samples match, 72 tests pass.


- 2026-11-30 c2rust: 1行に書いた `if (c) 文; else 文;` に対応(以前は TODO になり、二分探索がビルドは通るが無限ループになっていた)。サンプル bsearch(qsort+二分探索)が gcc と一致、全サンプル一致・テスト72件成功。/ c2rust: a one-line `if (c) stmt; else stmt;` is now converted (before, it became a TODO and a binary search built but looped forever). Sample bsearch (qsort plus binary search) matches gcc, all samples match, 72 tests pass.


- 2026-11-30 c2rust: ポインターの配列(`struct Node *buckets[NB];`・`char *names[4] = {"a", "b"};`)と strdup に対応。連鎖法のハッシュ表(hashtab: malloc・連結リスト・`int *` 出力引数・文字列配列)が gcc と一致、全サンプル一致・テスト72件成功。/ c2rust: arrays of pointers (`struct Node *buckets[NB];`, `char *names[4] = {...}`) and strdup are supported. A chained hash table (hashtab: malloc, linked lists, an `int *` out parameter, a string array) matches gcc, all samples match and 72 tests pass.

## 2026-12-01 c2rust の通し試験を Rust 化 / c2rust end-to-end test moved to Rust
**日本語**: シェルの `tests/c2rust-check.sh`(gcc と rustc の出力比較)を、Rust の統合テスト `tests/c2rust_e2e.rs` に置き換えた(`cargo test --test c2rust_e2e` で実行)。`tests/samples/c2rust/*.c` の全サンプルを gcc と、`pl2pl c2rust` 出力の rustc で動かして標準出力を比べる(同名の `.in` があれば標準入力に渡す)。WSL で全サンプル成功(47秒)。gcc か rustc が無い環境では「未確認」と表示して飛ばす。保守するのは Rust だけになり、Windows でも動く(gcc があれば)。過去の記述にある `c2rust-check.sh` は、この日までの記録として残す。
**English**: The shell script `tests/c2rust-check.sh` (comparing gcc and rustc output) is replaced by the Rust integration test `tests/c2rust_e2e.rs` (run with `cargo test --test c2rust_e2e`). It runs every `tests/samples/c2rust/*.c` with gcc and the rustc build of the `pl2pl c2rust` output and compares stdout (a same-named `.in` goes to stdin). All samples pass in WSL (47 s). Without gcc or rustc it prints "unverified" and skips. Only Rust needs maintaining now, and it works on Windows too (if gcc exists). Earlier mentions of `c2rust-check.sh` stay as history up to this day.


## 2026-12-01 更新ルールの確認 / Update rule confirmed
**日本語**: 作業のたびに README・CLAUDE・PORTING・POLICY を日英で更新し、push し、VPS にクローンがあれば `fetch`+`merge --ff-only` で反映する(ユーザー指示「毎回して下さい」)。pl2pl は VPS にクローンが無いため、反映対象なし。
**English**: On every change, update README, CLAUDE, PORTING and POLICY in Japanese and English, push, and fast-forward the VPS clone if one exists (user instruction: "do it every time"). pl2pl has no VPS clone, so nothing to deploy.


## 2026-12-01 rust2c: 関数対応 / rust2c function support
**日本語**: `pl2pl rust2c` が `fn name(a: i32, b: f64) -> i32 { ... }` の型つき署名・複数関数・末尾式/`return` に対応(関数ごとに変換し、プロトタイプ+本体を出力)。手元PC(WSL)で gcc と rustc の出力一致(`s=7 h=2.50`)、cargo test 全成功(78+4件)。未了: rust2f/c2f の関数対応(Fortran は `contains` 内への配置が必要)、構造体・参照引数。VPSはダウンロード用のクローンのみでテストは手元で行う。
**English**: `pl2pl rust2c` now handles typed signatures (`fn name(a: i32, b: f64) -> i32 { ... }`), several functions and tail expressions / `return` (converted per function, emitting prototypes plus bodies). On the local PC (WSL) gcc and rustc outputs match (`s=7 h=2.50`) and cargo test passes (78+4). Open: function support for rust2f/c2f (Fortran needs placement under `contains`), structs and reference parameters. The VPS holds only a download clone; all tests run on the local PC.


## 2026-12-01 /demo ページ追加 / /demo page added
**日本語**: `webpage/demo/index.html` を追加(説明・最新版への Windows .exe リンク・SHA-256 は Releases 参照・署名なしの注記)。公開先 https://easy-web.tokyo/pl2pl/demo/ 。
**English**: Added `webpage/demo/index.html` (description, Windows .exe links to the latest release, SHA-256 on Releases, unsigned note), served at https://easy-web.tokyo/pl2pl/demo/.


## 2026-12-01 rust2f: 関数対応 / rust2f function support
**日本語**: `pl2pl rust2f` も型つき関数に対応(関数は `contains` 内の `function name(...) result(rs_ret)`、`return` は `rs_ret = ...; return`)。手元PCで gfortran の出力が rustc/gcc と一致(`s=7 h=2.50`)、単体テスト追加。未了: `c2f`(C入力)の関数対応、構造体・参照引数。
**English**: `pl2pl rust2f` now handles typed functions (as `function name(...) result(rs_ret)` under `contains`; `return` becomes `rs_ret = ...; return`). On the local PC the gfortran output matches rustc/gcc (`s=7 h=2.50`) and a unit test was added. Open: function support for `c2f` (C input), structs and reference parameters.


## 2026-12-01 c2f: 関数対応 / c2f function support
**日本語**: `pl2pl c2f` が C の関数(`int add(int a, int b) { return a + b; }`)に対応し、`contains` 内の function へ変換。初期値に関数呼び出しを含む宣言(`int s = add(3, 4);`)も通る。手元PCで gfortran の出力が gcc と一致(`s=7 h=2.50`)、単体テスト追加。これで rust2c/rust2f/c2f の関数対応が揃った。未了: 構造体・ポインター・参照引数・void 関数。
**English**: `pl2pl c2f` now handles C functions (`int add(int a, int b) { return a + b; }`), emitting functions under `contains`; declarations whose initializer calls a function (`int s = add(3, 4);`) also pass. On the local PC the gfortran output matches gcc (`s=7 h=2.50`) and a unit test was added. Function support is now complete for rust2c, rust2f and c2f. Open: structs, pointers, reference parameters and void functions.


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


## 2026-12-01 c2rust: unsafe ごとの理由コメント / Reason comment on every unsafe
**日本語**: c2rust が出す `unsafe` のすべてに `/* 理由: 元の C のポインター操作。範囲・NULL は呼び出し側が保証 */` を付けるようにした(linkedlist.c で確認、cargo test 全成功、既存の単体テストは新しい書式に更新)。これで「`unsafe` に理由コメント」の仕様は c2rust で実装済み。**未了**: 他の変換器(rust2c/rust2f/c2f/f2rust 等)へのコメント付与、`clippy -D warnings` 通過、テスト自動付与、`unsafe` 自体を減らす(参照・`Vec` への置き換え)。
**English**: Every `unsafe` that c2rust emits now carries `/* 理由: 元の C のポインター操作。範囲・NULL は呼び出し側が保証 */` (reason: pointer operation from the original C; range and NULL are the caller's responsibility). Checked with linkedlist.c, cargo test passes, and the existing unit tests were updated to the new form. The "reason comment on `unsafe`" spec is therefore implemented for c2rust. **Open**: comments in the other converters (rust2c/rust2f/c2f/f2rust and so on), `clippy -D warnings` cleanliness, automatic test generation, and reducing `unsafe` itself (replace with references and `Vec`).


## 2026-12-01 rust2c / rust2f / c2f: 関数ごとの出典コメント / Per-function provenance comments
**日本語**: rust2c・rust2f・c2f も、変換した各関数の前に「元の Rust(または C)の関数 `名前` を pl2pl の何で変換したか」のコメントを付けるようにした(手元PCで3つとも出力を確認、cargo test 全成功)。c2rust(元の行番号と宣言+unsafe の理由)と合わせ、関数対応のある変換器すべてにコメントが入った。**未了**: 関数内の複雑な箇所への理由コメント、f2rust/f2c/cpp2c など残りの変換器、`clippy -D warnings` 通過、テスト自動付与。
**English**: rust2c, rust2f and c2f now put a comment before each converted function saying which original Rust (or C) function it came from and which pl2pl command converted it (verified on the local PC for all three; cargo test passes). Together with c2rust (original line number and declaration plus the reason on `unsafe`), every converter with function support now emits comments. **Open**: reason comments for tricky spots inside functions, the remaining converters (f2rust, f2c, cpp2c and others), `clippy -D warnings` cleanliness, automatic test generation.

## 2026-12-01 追記: c2rust の出力が clippy を通る / c2rust output passes clippy
**日本語**: `pl2pl c2rust` の出力(linkedlist・funcptr・structsort2・linkedlist1)で `cargo clippy -- -D warnings` のエラーが0件になった(生成ファイル先頭に、生成パターン由来の lint だけを `#![allow]` で明示)。`cargo test` は80件+統合4件すべて成功。**未了**: 関数内の難所コメント、他の変換器(f2rust・f2c・cpp2c)への同コメント、`unsafe` 自体の削減。
**English**: Output of `pl2pl c2rust` (linkedlist, funcptr, structsort2, linkedlist1) now has 0 errors under `cargo clippy -- -D warnings`; only lints caused by generated patterns are allowed explicitly in a header `#![allow]`. `cargo test`: 80 unit + 4 integration all pass. **Open**: comments for tricky spots inside functions, the same comments in other converters (f2rust, f2c, cpp2c), and reducing `unsafe` itself.

## 2026-12-01 追記: c2rust の1行関数形式を確認 / One-line function form verified
**日本語**: `Node *push(...) { ... }` のように本体が1行の関数も c2rust で正しく変換でき、gcc と rustc の出力が一致(7)。回帰用に `tests/samples/c2rust/oneline_fn.c` を追加。**未了**: 未対応構文の洗い出し、rust2c/c2f/rust2f の構造体・ポインター・void 関数。
**English**: Functions whose body is on one line, such as `Node *push(...) { ... }`, convert correctly with c2rust; gcc and rustc outputs match (7). Added `tests/samples/c2rust/oneline_fn.c` as a regression sample. **Open**: a survey of unsupported syntax; structs, pointers and void functions in rust2c/c2f/rust2f.

## 2026-12-01 追記: c2rust の未対応構文を2件修正 / Two unsupported syntaxes fixed in c2rust
**日本語**: 洗い出しで見つけた2件を直した。(1) `return 0; }` のように文のあとに単独の `}` が同じ行にあると閉じ括弧が落ちて Rust が壊れた → 文と `}` に分けて出す。(2) printf の `%zu`・`%zd`・`%jd`・`%td`・`%hhd`(長さ修飾子 z・j・t・hh)が TODO になった → 対応。gcc と出力が一致(`abcdef 14 6`・`ok`)、回帰サンプル `switch_oneline_close.c`・`calloc_zu.c` を追加、`cargo test` 80件+統合4件成功。**未了**: 洗い出しの続き(ほかの構文)。
**English**: Fixed two unsupported syntaxes found in the survey. (1) A line such as `return 0; }` (statement followed by a lone `}`) lost the closing brace and broke the Rust output; it is now split into the statement and `}`. (2) printf `%zu`, `%zd`, `%jd`, `%td` and `%hhd` (length modifiers z, j, t, hh) became TODO; now supported. Output matches gcc (`abcdef 14 6`, `ok`); regression samples `switch_oneline_close.c` and `calloc_zu.c` added; `cargo test` 80 unit + 4 integration pass. **Open**: continuing the survey for other syntax.

## 2026-12-01 追記: c2rust の未対応構文を3件修正 / Three more unsupported syntaxes fixed in c2rust
**日本語**: 洗い出しの続き。(1) 構造体の欄 `int x, y;`(1行に複数宣言)、(2) `int *v = malloc(3 * sizeof *v);`(宣言中の変数への `sizeof *v`/`sizeof(*v)`。宣言の型名を当てはめる)、(3) `P p = {1, 2}; P *q = &p; ...`(初期化子の `{}` を含む1行の複数文)が TODO になっていたのを、いずれも変換できるようにした。文字列配列のバブルソート・構造体ポインター・malloc 配列の例で gcc と出力が一致(`amy kim zed`・`2 6`・`25`)、回帰サンプル `struct_multi_fields.c` を追加、`cargo test` 80件+統合4件成功。ほかに確認済み(変更なし): do-while・符号なし char の桁あふれ・`long`・再帰・static/グローバル・`toupper`・`sizeof(配列)/sizeof(要素)`。**未了**: `goto`(TODO のまま。直後のラベルへの goto は無害)、定数配列の `static mut` 参照の警告。
**English**: Continuing the survey: three more constructs that became TODO now convert. (1) Struct fields declared together (`int x, y;`). (2) `int *v = malloc(3 * sizeof *v);`, `sizeof *v` / `sizeof(*v)` on the variable being declared (the declared type name is substituted). (3) Several statements on one line that include an initializer `{}` (`P p = {1, 2}; P *q = &p; ...`). Output matches gcc on a string-array bubble sort, struct pointers and a malloc array (`amy kim zed`, `2 6`, `25`); regression sample `struct_multi_fields.c` added; `cargo test` 80 unit + 4 integration pass. Also checked with no change needed: do-while, unsigned char overflow, `long`, recursion, static/globals, `toupper`, `sizeof(array)/sizeof(element)`. **Open**: `goto` (still TODO; a goto to the next label is harmless) and a `static mut` reference warning on constant arrays.

## 2026-12-01 追記: 値を使わない関数呼び出し文(void)の対応 / Void call statements in rust2c, rust2f, c2f
**日本語**: `show(a);` のような、戻り値を使わない関数呼び出し文が rust2c・rust2f・c2f で TODO になっていたのを変換できるようにした(中間表現に `St::Call` を追加。C は `show(a);`、Fortran は `call show(a)`)。あわせて、戻り値なしの関数を Fortran では `function` でなく **`subroutine`** で出し(rust2f・c2f)、c2f は C の `void` 関数も拾うようにした。gcc / gfortran で実行して出力が一致(`n=10`)、回帰サンプル `rust2c_call.rs`・`c2f_void.c` を追加、`cargo test` 80件+統合4件成功(未対応の例として使っていたテストは `foo(&a);` に変更)。**未了**: 引数に `&`・文字列・メソッド呼び出しを含む呼び出し文、void 関数内の `return;`、構造体・ポインター引数。
**English**: Call statements whose value is unused, such as `show(a);`, used to become TODO in rust2c, rust2f and c2f; they now convert (a new IR node `St::Call`: `show(a);` in C, `call show(a)` in Fortran). Functions without a return value are now emitted as a Fortran **`subroutine`** instead of a `function` (rust2f and c2f), and c2f also picks up C `void` functions. Run with gcc / gfortran, the outputs match (`n=10`); regression samples `rust2c_call.rs` and `c2f_void.c` added; `cargo test` 80 unit + 4 integration pass (the test that used `foo(1);` as an unsupported example now uses `foo(&a);`). **Open**: call statements with `&`, strings or method calls in the arguments, `return;` inside void functions, and struct/pointer arguments.

## 2026-12-01 追記: void 関数の `return;`(Fortran) / `return;` in void functions (Fortran)
**日本語**: rust2f・c2f で、値なしの `return;` が `rs_ret = ` という壊れた行になりコンパイルできなかったのを、`return` だけを出すよう直した(rust2c は元から正常)。gcc / gfortran で実行して出力が一致(`n=3`、`n=9` は何も出さない)、回帰サンプル `rust2f_void_return.rs`・`c2f_void_return.c` を追加、`cargo test` 80件+統合4件成功。**未了**: 構造体・ポインター引数、引数に `&`・文字列を含む呼び出し文。
**English**: In rust2f and c2f a value-less `return;` produced a broken line `rs_ret = ` that did not compile; it now emits just `return` (rust2c was already fine). Run with gcc / gfortran the outputs match (`n=3`; `n=9` prints nothing); regression samples `rust2f_void_return.rs` and `c2f_void_return.c` added; `cargo test` 80 unit + 4 integration pass. **Open**: struct/pointer arguments and call statements with `&` or strings in the arguments.

## 2026-12-01 変換後コメントの言語選択 / Comment language selection (`--lang`)
**日本語**: 変換後のコードのコメントは既定で日本語+英語。`--lang en`(英語だけ)、`--lang en,fr`(英語+他1言語)、`--lang ja,ko`(日本語+他1言語)、`--lang ja,en,de,ar`(最大4言語、順序は指定どおり)。選べる言語: ja en zh zh-TW ko de fr es pt ru it nl pl tr vi th id hi sv uk cs el ar(アラビア語) fa(ペルシャ語)。ja・en が正本で、ほかは AI 翻訳(ネイティブ確認前)。通した箇所: c2rust の `unsafe` 理由・関数コメント、rust2c/rust2f/c2f の関数コメント。**未了**: f2rust・f2c・cpp2c・c2cpp、関数内の難所コメント。
**English**: Comments in converted code default to Japanese + English. `--lang en` (English only), `--lang en,fr` (English + one other), `--lang ja,ko` (Japanese + one other), `--lang ja,en,de,ar` (up to 4, in the given order). Languages: ja en zh zh-TW ko de fr es pt ru it nl pl tr vi th id hi sv uk cs el ar (Arabic) fa (Persian). ja and en are the source; the rest are AI translations not yet native-checked. Wired in: c2rust `unsafe` reasons and function comments, rust2c/rust2f/c2f function comments. **Open**: f2rust, f2c, cpp2c, c2cpp, tricky-spot comments inside functions.

## 2026-12-01 追記: --lang を f2rust・f2c・cpp2c・c2cpp の先頭コメントにも適用 / --lang now covers headers of f2rust, f2c, cpp2c, c2cpp
**日本語**: 4つの変換器の先頭コメント(「最初の一歩・TODO は手で直す」)も `--lang`(1〜4言語)に対応。テスト全件成功。未了: 関数内の難所コメント、c2rust/rust2c などの先頭コメントの残り。
**English**: The header comment ("first step; fix TODO lines by hand") of these four converters now follows `--lang` (1 to 4 languages). All tests pass. Open: tricky-spot comments inside functions and the remaining headers of c2rust/rust2c and others.

## 2026-12-01 追記: --lang を先頭コメントの残りにも適用(Fortran は言語ごとに行を分ける) / --lang now covers the remaining headers
**日本語**: c2rust・rust2c・rust2f・c2f・c2cpp系の先頭コメントも `--lang` 対応。Fortran は1行132桁の制限があるため、言語ごとに別の `!` 行へ分ける(`i18n::cm_f`)。テスト全件成功。未了: 関数内の難所コメント、COBOL・PHP など他の変換器の先頭コメント。
**English**: The remaining headers of c2rust, rust2c, rust2f and c2f now follow `--lang`. Fortran has a 132-column limit, so each language goes on its own `!` line (`i18n::cm_f`). All tests pass. Open: tricky-spot comments inside functions and headers of other converters (COBOL, PHP, ...).

## 2026-12-01 追記: 関数内の難所コメント(--lang 対応) / Tricky-spot comments inside functions
**日本語**: c2rust の出力で、ヒープ確保(malloc/calloc)・ポインター演算(wrapping_offset)・グローバル変数(static mut)の行の末尾に、`--lang` で選んだ言語の注意書きを付けた(`annotate_hotspots`)。テスト全件成功。未了: goto・その他の難所、他の変換器への展開。
**English**: In c2rust output, lines with heap allocation (malloc/calloc), pointer arithmetic (wrapping_offset) and globals (static mut) now end with a note in the `--lang` languages (`annotate_hotspots`). All tests pass. Open: goto and other hotspots, other converters.

## 2026-12-01 追記 / Update
日本語: 対応OS拡大(s390x等)と相互変換の調査計画は PORTING.md 末尾。c2rust の main 終了コード修正済み。
English: Platform expansion (s390x etc.) and the conversion survey plan are at the end of PORTING.md. c2rust now keeps main exit codes.

日本語: メインフレーム(z/OS・IBM・日立・富士通)対応の計画は PORTING.md 末尾(未実装)。
English: The mainframe (z/OS, IBM, Hitachi, Fujitsu) support plan is at the end of PORTING.md (not implemented yet).

日本語: DEC(VAX/OpenVMS等)対応の計画は PORTING.md 末尾(未実装)。
English: The DEC (VAX/OpenVMS etc.) support plan is at the end of PORTING.md (not implemented yet).

日本語: 対応するメインフレーム系統の一覧(パンチカード・真空管世代を除く)は PORTING.md 末尾(IBM 以外は未実装)。
English: The list of mainframe families in scope (excluding punched-card and vacuum-tube generations) is at the end of PORTING.md (only IBM is implemented).

日本語: ワークステーション対応の計画は PORTING.md 末尾(未実装)。
English: The workstation support plan is at the end of PORTING.md (not implemented yet).

## 2026-12-02 00:05 進捗と再開メッセージ / Progress and resume message
**日本語**: c2rust の1行関数は不具合なし(試験ファイルの誤り、サンプル addline.c 追加、375677f)。s390x はリンク用の gcc-s390x-linux-gnu と qemu-user を WSL へ導入中で、リンク・実行は未確認。
**English**: c2rust one-line functions are fine (the test file was malformed; sample addline.c added, 375677f). For s390x, gcc-s390x-linux-gnu and qemu-user are being installed in WSL; linking and running are unverified.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで (1) s390x を `--no-default-features` でリンクし QEMU で実行して通常ビルドと比較、(2) 日本のPC調査と `basic2rust` 最小実装、(3) `--dialect` 富士通/日立/NEC を進める。毎回 README・CLAUDE・PORTING・POLICY を日英で更新し push、VPS クローンは fetch+merge --ff-only。実測してから完了、秘密なし、新RESTなし、返答は日本語。 / Continue from the end of `F:\pl2pl\PORTING.md` without asking: s390x link + QEMU run, Japanese PCs and `basic2rust`, `--dialect`. Update the 4 docs in JA/EN each time, push, fast-forward VPS clones.

## 2026-12-02 00:40 basic2rust 最初の一歩 / basic2rust first step
**日本語**: `pl2pl basic2rust`(`src/basic2rust.rs`)を追加。行番号つき BASIC(N88-BASIC・MSX-BASIC・富士通 F-BASIC〈FM-7/FM-77/FM-77AV/FMR〉に共通する基本部分)を Rust に変換する。対応: `:` の複数文、REM と `'`、LET、PRINT(`;` `,` `?`)、IF THEN 行番号|文 ELSE、GOTO、GOSUB/RETURN、FOR/TO/STEP/NEXT(同じ行の中も可)、END/STOP、数値と `$` 変数、INT/FIX/ABS/SQR/SGN/LEN/STR$/VAL/CHR$/ASC、MOD、`\`、`^`。文ごとに pc を振る状態機械として出力し、偽の IF は次の行へ進む。数値の PRINT は N88 系の書式(正の数の前に空白、後ろにも空白)。サンプル `tests/samples/basic2rust/demo.bas` を rustc でコンパイル・実行し、手計算の結果と一致(S=22 など)。**未確認**: 本物の BASIC インタープリター(bwbasic・エミュレーター)との突き合わせ(apt が止まっていて未導入)、機種ごとの差分(F-BASIC の画面・入出力命令、FMR の F-BASIC386)。DEF FN・DIM 配列・INPUT・DATA/READ は未対応で TODO として残る。
**English**: Added `pl2pl basic2rust` (`src/basic2rust.rs`). It converts line-numbered BASIC (the common core of N88-BASIC, MSX-BASIC and Fujitsu F-BASIC on FM-7/FM-77/FM-77AV/FMR) to Rust. Supported: `:` multi-statements, REM and `'`, LET, PRINT (`;` `,` `?`), IF THEN line|statement ELSE, GOTO, GOSUB/RETURN, FOR/TO/STEP/NEXT (also within one line), END/STOP, numeric and `$` variables, INT/FIX/ABS/SQR/SGN/LEN/STR$/VAL/CHR$/ASC, MOD, `\`, `^`. Output is a per-statement pc state machine; a false IF moves to the next line. Numeric PRINT follows the N88 format. The sample `tests/samples/basic2rust/demo.bas` compiles with rustc and matches hand-computed output (S=22 etc.). **Unverified**: comparison with a real BASIC interpreter (bwbasic or an emulator; apt is stalled) and per-model differences (F-BASIC screen/IO statements, FMR F-BASIC386). DEF FN, DIM arrays, INPUT and DATA/READ are unsupported and stay as TODO.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで (1) basic2rust に DIM 配列・DATA/READ・INPUT・DEF FN を追加、(2) bwbasic かエミュレーターで実出力と突き合わせ、(3) 富士通 F-BASIC(FM-7/77/77AV・FMR)・N88・MSX の機種別差分を `--dialect` で扱う、(4) s390x の QEMU 確認。毎回 4文書を日英で更新・push、VPS は fetch+merge --ff-only。実測してから完了、秘密なし、新RESTなし、返答は日本語。 / Continue without asking: add DIM/DATA/READ/INPUT/DEF FN, compare against bwbasic or an emulator, per-model `--dialect` (Fujitsu F-BASIC FM-7/77/77AV/FMR, N88, MSX), s390x QEMU. Update the 4 docs in JA/EN, push, fast-forward the VPS clones.

## 2026-12-02 00:55 富士通 FM-7/FM-77/FM-77AV/FMR の調査と SWAP・BEEP / Fujitsu FM-7 family and FMR survey, SWAP and BEEP
**日本語**: 検索(日英)で分かったこと: FM-7 系の F-BASIC は Microsoft の Color BASIC を拡張したもので、共通の命令はほぼ同じ動き。F-BASIC 独自の命令は BEEP・CONNECT・MON・SYMBOL・INTERVAL・MERGE・RANDOMIZE・SWAP・TERM など。FM-77 は FM-7 と後方互換、FM-77AV は 4096 色表示の別機種(エミュレーターでは fm77av として別扱い)。FMR・FM TOWNS 系は x86 で、BASIC は別物(F-BASIC386)。富士通は F-BASIC V6.3 と N88-BASIC(MS-DOS版)の互換表を公開している(内容の詳細は未読)。エミュレーターは XM7・Mutsu(FM-7/77AV/77AV40、Windows/Linux/macOS)・MAME。対応: `basic2rust` に SWAP(F-BASIC・N88 共通)を追加、BEEP は音を出さずレポートに記録。サンプル `swap.bas` を rustc で実行し ` 2  1` を確認。**未確認**: 実機・エミュレーター(要 ROM)での突き合わせ、F-BASIC の画面・入出力命令、F-BASIC386 の差分、富士通互換表の全文。
**English**: Search findings (JA/EN): FM-7 F-BASIC extends Microsoft Color BASIC, and shared statements mostly behave the same. F-BASIC adds BEEP, CONNECT, MON, SYMBOL, INTERVAL, MERGE, RANDOMIZE, SWAP, TERM and others. FM-77 is backward compatible with FM-7; FM-77AV is a separate 4096-color model (emulators treat it as fm77av). The FMR and FM TOWNS line is x86 with a different BASIC (F-BASIC386). Fujitsu publishes a compatibility table between F-BASIC V6.3 and N88-BASIC (MS-DOS), not yet read in full. Emulators: XM7, Mutsu (FM-7/77AV/77AV40 on Windows/Linux/macOS) and MAME. Done: SWAP (shared by F-BASIC and N88) added to `basic2rust`; BEEP makes no sound and is only reported. Sample `swap.bas` runs under rustc and prints ` 2  1`. **Unverified**: comparison against real machines or emulators (they need ROMs), F-BASIC screen/IO statements, F-BASIC386 differences, the full Fujitsu compatibility table.
Sources: [FM-7 (Wikipedia)](https://en.wikipedia.org/wiki/FM-7), [Fujitsu F-BASIC V6.3 compatibility](https://www.fmworld.net/product/soft/fbasic/compat.html), [Mutsu 77AVEMU](https://github.com/captainys/77AVEMU), [FM-7 emulators](https://emulation.gametechwiki.com/index.php/Fujitsu_FM-7_emulators), [Batocera FM-7](https://wiki.batocera.org/systems:fm7), [F-BASIC386 guide (archive.org)](https://archive.org/download/FUJITSUFMTOWNSFBASIC386V2.11992/FUJITSU%20FM%20TOWNS%20F-BASIC386%20V2.1%20%E3%82%AC%E3%82%A4%E3%83%89%201992_text.pdf).
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで (1) 富士通の互換表全文と F-BASIC386 ガイドを読み差分表を作る、(2) basic2rust に DIM・DATA/READ・INPUT・DEF FN、(3) `--dialect fbasic|n88|msx`、(4) s390x の QEMU 確認。毎回4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、音を鳴らさない、返答は日本語。 / Continue without asking: read the Fujitsu table and the F-BASIC386 guide, add DIM/DATA/READ/INPUT/DEF FN, `--dialect fbasic|n88|msx`, s390x QEMU; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:15 basic2rust: DIM・DATA/READ・RESTORE / DIM, DATA/READ, RESTORE
**日本語**: `basic2rust` に 1 次元配列(DIM、DIM なしでも添字 10 まで)、配列要素への代入と参照、DATA/READ(数値・文字列)、RESTORE を追加。サンプル `data.bas` を rustc で実行し、合計 14・RESTORE 後の 3 を確認(手計算と一致)。**訂正**: 直前の2つの節の時刻「00:40」「00:55」は誤りで、実際は 2026-12-02 00:00〜00:07 ごろ。**未確認**: 2 次元配列、INPUT、DEF FN、本物の BASIC との突き合わせ(bwbasic は apt が止まっていて未導入)、s390x(apt が止まっている)。
**English**: `basic2rust` now supports one-dimensional arrays (DIM; up to index 10 without DIM), array element assignment and reads, DATA/READ (numbers and strings) and RESTORE. The sample `data.bas` runs under rustc and prints a total of 14 and 3 after RESTORE (matches hand calculation). **Correction**: the times "00:40" and "00:55" in the two previous sections are wrong; the real time was about 00:00 to 00:07 on 2026-12-02. **Unverified**: 2D arrays, INPUT, DEF FN, comparison with a real BASIC (bwbasic not installed because apt is stalled), s390x (apt stalled).
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで basic2rust の 2 次元配列・INPUT・DEF FN、`--dialect fbasic|n88|msx`、bwbasic での突き合わせ、s390x の QEMU 確認を進める。毎回4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、音を鳴らさない、返答は日本語。 / Continue without asking: 2D arrays, INPUT, DEF FN, `--dialect`, bwbasic comparison, s390x QEMU; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:20 basic2rust: DEF FN / DEF FN
**日本語**: `DEF FNx(引数, ...)=式` を追加(使う所で引数を差し込んで展開、入れ子の FN も可)。サンプル `deffn.bas` を rustc で実行し `16  5` を確認(手計算と一致)。**未確認**: 2 次元配列・INPUT・本物の BASIC との突き合わせ・s390x(apt が止まっている)。
**English**: Added `DEF FNx(args, ...)=expr` (expanded at each use with the arguments substituted; nested FN calls work). The sample `deffn.bas` runs under rustc and prints `16  5` (matches hand calculation). **Unverified**: 2D arrays, INPUT, comparison with a real BASIC, s390x (apt stalled).
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで basic2rust の 2 次元配列・INPUT、`--dialect fbasic|n88|msx`、bwbasic での突き合わせ、s390x の QEMU 確認を進める。毎回4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、音を鳴らさない、返答は日本語。 / Continue without asking; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:30 basic2rust: 2 次元配列 / 2D arrays
**日本語**: `DIM M(2,3)` と `M(I,J)` の読み書きを追加(1 本の Vec に行優先で並べる。DIM なしは 11×11)。サンプル `dim2.bas` を rustc で実行し ` 12  23  0`・` 7` を確認(手計算と一致)。既存の4サンプルの出力も変わらない。**未確認**: 3 次元以上、INPUT、本物の BASIC との突き合わせ、s390x(apt が止まっている)。
**English**: Added `DIM M(2,3)` and reading/writing `M(I,J)` (one row-major Vec; 11x11 without DIM). The sample `dim2.bas` runs under rustc and prints ` 12  23  0` and ` 7` (matches hand calculation); the four earlier samples are unchanged. **Unverified**: 3+ dimensions, INPUT, comparison with a real BASIC, s390x (apt stalled).
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで basic2rust の INPUT、`--dialect fbasic|n88|msx`、bwbasic での突き合わせ、s390x の QEMU 確認を進める。毎回4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、音を鳴らさない、返答は日本語。 / Continue without asking; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:40 basic2rust: INPUT / INPUT
**日本語**: `INPUT ["文言";|,] 変数, ...` を追加(`;` なら文言の後に `? `、`,` なら付けない、N88 系の動き。1 行を `,` で分けて順に代入)。サンプル `input.bas` に標準入力 `TARO` と `3,4` を流し、`NAME? A,BHI TARO 7` を確認(パイプ入力のため入力文字は画面に出ない)。**未確認**: 入力の数が足りない/多いときの `?Redo from start` 相当、本物の BASIC との突き合わせ、s390x(apt が止まっている)。
**English**: Added `INPUT ["prompt";|,] vars, ...` (`;` appends `? `, `,` does not, like N88; one line is split at `,` and assigned in order). Piping `TARO` and `3,4` into the sample `input.bas` prints `NAME? A,BHI TARO 7` (input is not echoed because it is piped). **Unverified**: the `?Redo from start` behavior for too few/many values, comparison with a real BASIC, s390x (apt stalled).
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで `--dialect fbasic|n88|msx`、bwbasic での突き合わせ、s390x の QEMU 確認を進める。毎回4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、音を鳴らさない、返答は日本語。 / Continue without asking; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 basic2rust --dialect n88|fbasic|msx
**日本語**: `pl2pl basic2rust --dialect n88|fbasic|msx`(既定 n88)を追加。機種固有の命令(F-BASIC の SYMBOL・CONNECT・TERM・MON・INTERVAL、MSX の VPOKE・SPRITE・STICK など、共通の SCREEN・LINE・PSET・PLAY 等)は変換せず「機種固有」とレポートし、TODO 行に機種名を付ける。CLS と LOCATE は ANSI エスケープで実装。サンプル `model.bas` で fbasic は SYMBOL、msx は VPOKE が機種固有と出ること、rustc 実行で ANSI 出力と `OK` を確認。**未確認**: 命令一覧は目安で各マニュアルとの突き合わせは未了、日立(S1 等)の方言、実機・エミュレーターでの比較、s390x(apt 停止中)。
**English**: Added `pl2pl basic2rust --dialect n88|fbasic|msx` (default n88). Model-specific statements (F-BASIC SYMBOL/CONNECT/TERM/MON/INTERVAL, MSX VPOKE/SPRITE/STICK, shared SCREEN/LINE/PSET/PLAY etc.) are not converted; they are reported as model-specific and the TODO line carries the dialect. CLS and LOCATE use ANSI escapes. Verified with `model.bas`: fbasic flags SYMBOL, msx flags VPOKE, and the rustc build prints the ANSI codes and `OK`. **Unverified**: the statement lists are a guide (not checked against manuals), Hitachi dialects, emulator comparison, s390x (apt stalled).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで機種別命令表のマニュアル照合、日立方言、bwbasic/エミュレーター比較、s390x QEMU を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: verify dialect tables against manuals, Hitachi dialect, emulator comparison, s390x QEMU; docs JA/EN, push, VPS ff.

## 2026-12-02 ワープロ文書の変換の第一歩: バックアップ(`pl2pl wp-backup`) / Word-processor conversion, step 1: backup
**日本語**: ワープロ(専用機=書院・Rupo・文豪・OASYS・ダーウィンなど、ソフト=一太郎・Word など)の文書を、機種違い・相互の読み書きへ変換するための第一歩として `pl2pl wp-backup <dir|file> --out <dir>` を追加(`src/wp.rs`)。元のデータには書き込まず、全ファイル(FD イメージ .img/.d88/.hdm も)をそのまま複製し、SHA-256・大きさ・推定形式を `WP-MANIFEST.tsv` に記録、複製後に読み直して一致を検査する。既にある出力は上書きしない。形式の推定は先頭バイトと拡張子・大きさによる目安(OLE複合=一太郎/Word .doc、ZIP=docx/odt、RTF、PDF、D88、2HD/2DD の生イメージ、テキスト、不明=専用機の独自形式の可能性)。試験: 4ファイルで複製・検査一致、2回目は上書きせず、cmp で同一、cargo test 83件成功。調べたこと(Wikipedia「ワードプロセッサ」): 各社の FD 文書形式は統一されておらず、共通の受け渡し先は一太郎形式・Word 形式・MS-DOS 形式のテキスト。NEC は FD を PC-9800(MS-DOS)と共通化。罫線・ルビ・外字は変換しにくい。**未了**: 専用機ごとの内部形式の解析と読み書き(資料探しから)、FD イメージからのファイル取り出し(FAT12)、一太郎・Word・テキストとの相互変換。
**English**: As the first step toward converting word-processor documents (dedicated machines such as Shoin, Rupo, Bungo, OASYS and Darwin, and software such as Ichitaro and Word) between models with read/write in both directions, added `pl2pl wp-backup <dir|file> --out <dir>` (`src/wp.rs`). It never writes to the source, copies every file byte for byte (floppy images .img/.d88/.hdm included), records SHA-256, size and a guessed format in `WP-MANIFEST.tsv`, and re-reads each copy to verify it. Existing outputs are never overwritten. Format guessing is a hint from leading bytes, extension and size. Tests: 4 files copied and verified, a second run overwrote nothing, cmp identical, 83 cargo tests pass. From Wikipedia: makers' floppy formats were not unified; common exchange targets were Ichitaro, Word and MS-DOS text; NEC shared the PC-9800 (MS-DOS) floppy format; ruled lines, ruby and custom characters convert poorly. **Open**: per-machine internal formats (needs documentation), extracting files from floppy images (FAT12), conversion to and from Ichitaro, Word and text.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで (1) FD イメージ(FAT12・D88)からのファイル取り出し、(2) 専用機の内部形式の資料調査、(3) テキスト・RTF・docx への変換を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: FAT12/D88 extraction, research machine formats, convert to text/RTF/docx; docs JA/EN, push, VPS ff.

## 2026-12-02 00:20 basic2rust --dialect hitachi
**日本語**: `--dialect hitachi`(日立 ベーシックマスター レベル3・MB-S1 など)を追加。日立独自の命令は資料を確認できていないため、共通の機種固有命令(SCREEN・LINE・PSET・PLAY など)だけで判定する。`model.bas` で、富士通の SYMBOL・MSX の VPOKE が「未対応」として報告されることを確認。**未確認**: 日立 BASIC の独自命令の一覧、s390x(apt のダウンロードが 00:16 時点でも止まったまま)。
**English**: Added `--dialect hitachi` (Hitachi Basic Master Level 3, MB-S1 and others). Hitachi-specific statements are not documented yet, so only the shared model-specific list applies. Verified with `model.bas`: Fujitsu SYMBOL and MSX VPOKE are reported as unsupported. **Unverified**: the Hitachi statement list; s390x (apt download still stalled at 00:16).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで日立 BASIC の資料調査、FD イメージ(FAT12・D88)からの取り出し、s390x QEMU を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: Hitachi BASIC research, FAT12/D88 extraction, s390x QEMU; docs JA/EN, push, VPS ff.

## 2026-12-02 00:25 s390x(メインフレーム系)での確認 / s390x check
**日本語**: WSL(Ubuntu-24.04)に `gcc-s390x-linux-gnu` と `qemu-user` を導入し、`tests/samples/c2rust` の C サンプル 45 本を s390x(ビッグエンディアン、静的リンク)向けにビルドして QEMU で実行、x86_64 の出力と比べた。44 本が一致。`scan.c` だけ不一致だったが、原因は入力不足で未初期化の変数を表示したため(未定義動作)で、入力を全部与えると両方とも `sum=7 prod=12` `d2=5.00 n=9` で一致。ビッグエンディアンであることも試験で確認(先頭バイト 0)。**未確認**: 実機の IBM Z、z/OS(QEMU は Linux on Z のユーザーモードのみ)、Rust 出力の s390x 実行(rustup の s390x ターゲット未導入)。
**English**: Installed `gcc-s390x-linux-gnu` and `qemu-user` in WSL Ubuntu-24.04, built the 45 C samples in `tests/samples/c2rust` for s390x (big-endian, static) and ran them under QEMU against x86_64 output. 44 match. `scan.c` differed only because missing input left variables uninitialized (undefined behaviour); with full input both print `sum=7 prod=12` `d2=5.00 n=9`. Big-endian confirmed by test (first byte 0). **Unverified**: real IBM Z hardware, z/OS (QEMU covers only Linux on Z user mode), running Rust output on s390x (rustup s390x target not installed).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで Rust 出力の s390x 実行(rustup target add s390x-unknown-linux-gnu)、日立 BASIC の資料、FD イメージ(FAT12・D88)からの取り出しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: Rust output on s390x, Hitachi BASIC research, FAT12/D88 extraction; docs JA/EN, push, VPS ff.

## 2026-12-02 s390x で Rust 出力を実行 / Rust output on s390x
**日本語**: `basic2rust` の出力 5 本(demo・swap・data・deffn・dim2)を `rustc --target s390x-unknown-linux-gnu`(リンカー `s390x-linux-gnu-gcc`、静的リンク)でビルドし、QEMU で実行。5 本とも x86_64 の出力と一致。**訂正**: 直前の2節の時刻「00:20」「00:25」は実際より遅く書いており、正しくは 00:16〜00:18 ごろ。**未確認**: 実機 IBM Z・z/OS、c2rust の Rust 出力の s390x 実行。
**English**: Built 5 `basic2rust` outputs (demo, swap, data, deffn, dim2) with `rustc --target s390x-unknown-linux-gnu` (linker `s390x-linux-gnu-gcc`, static) and ran them under QEMU; all 5 match x86_64. **Correction**: the times "00:20" and "00:25" in the two previous sections are too late; the real time was about 00:16 to 00:18. **Unverified**: real IBM Z, z/OS, c2rust Rust output on s390x.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで c2rust 出力の s390x 実行、日立 BASIC の資料、FD イメージ(FAT12・D88)からの取り出しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: c2rust output on s390x, Hitachi BASIC research, FAT12/D88 extraction; docs JA/EN, push, VPS ff.

## 2026-12-02 00:19 s390x で c2rust の出力を実行 / c2rust output on s390x
**日本語**: `c2rust` の出力 44 本(入力が要る `scan.c` を除く全サンプル)を s390x 向けに静的リンクでビルドし、QEMU で実行。44 本すべてが x86_64 の出力と一致(失敗 0)。**未確認**: 実機 IBM Z・z/OS。
**English**: Built all 44 `c2rust` outputs (every sample except `scan.c`, which needs input) for s390x with static linking and ran them under QEMU; all 44 match x86_64 (0 failures). **Unverified**: real IBM Z, z/OS.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで日立 BASIC の資料調査、FD イメージ(FAT12・D88)からの取り出しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: Hitachi BASIC research, FAT12/D88 extraction; docs JA/EN, push, VPS ff.

## 2026-12-02 00:21 日立 ベーシックマスター レベル3 の資料調査 / Hitachi Basic Master Level 3 research
**日本語**: 日英で検索。分かったこと: レベル3(MB-6890)は CPU が HD6809、標準 RAM 32KB、BASIC は ROM 内のインタープリター(日立評論 1982年4月)。英語の利用者・BASIC 解説書(1980年ごろ)とアセンブラー解説書(1983年)が archive.org にある。命令の一覧・構文は今回の検索結果の抜粋には無く、Microsoft 系かどうかも確認できなかった。そのため `--dialect hitachi` は共通の機種固有命令だけで判定するまま。**次**: archive.org の解説書を読み、日立独自の命令を表に加える。
**English**: Searched in Japanese and English. Found: Level 3 (MB-6890) uses an HD6809 CPU, 32 KB standard RAM and a ROM BASIC interpreter (Hitachi Hyoron, April 1982). An English user and BASIC programming manual (about 1980) and an assembler manual (1983) are on archive.org. The command list and syntax were not in the search excerpts, and whether it is Microsoft-derived is unconfirmed, so `--dialect hitachi` still uses only the shared list. **Next**: read the archive.org manual and add Hitachi-specific statements.
Sources: [日立評論 1982-04](https://www.hitachihyoron.com/jp/pdf/1982/04/1982_04_09.pdf), [MB-6890 user and BASIC manual (archive.org)](https://dn710202.ca.archive.org/0/items/hitachi-mb-6890-basic-master-level-3-user-and-basic-programming-manual/Hitachi%20MB-6890%20BASIC%20Master%20Level%203%20user%20and%20BASIC%20programming%20manual.pdf), [MB-6890 assembler manual (archive.org)](https://archive.org/stream/Hitachi_Basic_Master_Level_3_MB-6890_Assembler_Manual_1983/Hitachi_Basic_Master_Level_3_MB-6890_Assembler_Manual_1983_djvu.txt).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで MB-6890 解説書から日立独自命令を抽出して `--dialect hitachi` に反映、FD イメージ(FAT12・D88)からの取り出しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: extract Hitachi statements from the MB-6890 manual, FAT12/D88 extraction; docs JA/EN, push, VPS ff.

## 2026-12-02 00:25 --dialect hitachi に日立独自の命令を反映 / Hitachi statements added
**日本語**: archive.org の MB-6890(ベーシックマスター レベル3)解説書の OCR を一部読み(約8万字/29.5万字、命令の総数は「150 以上」と記載)、見つけた機種寄りの命令を `--dialect hitachi` に加えた: TERM・MON・EXEC・PEN(ライトペン)・DSKINI・FILES・FIELD・LSET・RSET・NAME・DRAW・INPUT WAIT(時間制限つき入力)。INPUT WAIT は通常の INPUT と取り違えないよう区別。サンプル `hitachi.bas` で TERM・INPUT WAIT・PEN ON が「機種固有(hitachi)」と報告され、rustc 実行で `OK` を確認。cargo test 83 件成功。**未確認**: 解説書の第2〜6章・第10章(音)は未読で、MON・EXEC・DRAW は要約からの情報。
**English**: Read part of the OCR of the MB-6890 (Basic Master Level 3) manual on archive.org (about 80k of 295k characters; it says there are "over 150" commands) and added the model-leaning statements to `--dialect hitachi`: TERM, MON, EXEC, PEN (light pen), DSKINI, FILES, FIELD, LSET, RSET, NAME, DRAW and INPUT WAIT (timed input). INPUT WAIT is kept apart from plain INPUT. Sample `hitachi.bas` reports TERM, INPUT WAIT and PEN ON as model-specific (hitachi); the rustc build prints `OK`; 83 cargo tests pass. **Unverified**: chapters 2-6 and 10 (sound) not read; MON, EXEC and DRAW come from summaries only.
Source: [MB-6890 manual OCR (archive.org)](https://archive.org/stream/hitachi-mb-6890-basic-master-level-3-user-and-basic-programming-manual/).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで MB-6890 解説書の残りの章、FD イメージ(FAT12・D88)からの取り出しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: rest of the MB-6890 manual, FAT12/D88 extraction; docs JA/EN, push, VPS ff.

## 2026-12-02 00:31 フロッピーイメージからの取り出し(`pl2pl wp-extract`) / Extracting files from floppy images
**日本語**: `pl2pl wp-extract <image> --out <dir>` を追加。FAT12(MS-DOS 形式。Wikipedia によれば NEC の文豪は FD を PC-98 の MS-DOS 形式と共通化)のイメージから、サブフォルダーも含めて全ファイルを取り出す。イメージには書き込まず、既にある出力は上書きしない。ブートセクターの BPB を読み、無い場合は 1.2MB(PC-98、1024 バイト/セクター)の標準値を仮定。ファイル名の ASCII 以外(Shift_JIS など)は `%XX` で残す。試験: `mkfs.fat`+`mtools` で作った 720KB と 1.44MB のイメージから取り出し、テキストと 5000 バイトの乱数ファイルが元と `cmp` で一致、取り出し後もイメージの SHA-256 は不変。途中で見つけた不具合(名前の後ろの空白を `%20` にしていた)を修正。**未確認**: 実物の文豪・PC-98 のイメージ、BPB の無いイメージ、D88 形式、長いファイル名、Shift_JIS の名前の復元、専用機の独自形式(書院・OASYS・Rupo)。
**English**: Added `pl2pl wp-extract <image> --out <dir>`. It extracts every file, subfolders included, from FAT12 images (MS-DOS format; per Wikipedia, NEC Bungo shared the PC-98 MS-DOS floppy format). It never writes to the image and never overwrites outputs. It reads the BPB and falls back to 1.2 MB PC-98 defaults (1024-byte sectors) when there is none. Non-ASCII name bytes (such as Shift_JIS) are kept as `%XX`. Tests: 720 KB and 1.44 MB images made with `mkfs.fat` and `mtools`; a text file and a 5000-byte random file match the originals with `cmp`, and the image SHA-256 is unchanged afterwards. Fixed a bug found on the way (trailing name spaces became `%20`). **Unverified**: real Bungo/PC-98 images, images without a BPB, D88, long file names, restoring Shift_JIS names, proprietary formats (Shoin, OASYS, Rupo).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで D88 形式の読み込み、Shift_JIS 名の復元、文書のテキスト変換を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: D88 support, Shift_JIS names, text conversion; docs JA/EN, push, VPS ff.

## 2026-12-02 00:35 D88 形式のイメージに対応 / D88 image support
**日本語**: `wp-extract` が D88(.d88/.d77/.d98、日本のエミュレーターで広く使われる形式)を読めるようにした。ヘッダーの大きさ欄とトラック位置を検査し、各トラックのセクターを番号順に並べ替えてベタイメージにしてから FAT12 として取り出す。試験: 720KB のイメージを、セクターをわざと逆順に並べた D88 に変換する試験用スクリプト(`tests/mkd88.py`)で作り、取り出したファイルがベタ版からの取り出しと `cmp` で一致。途中で切れた D88 は「大きさ欄が合わない」と止まる。**注意**: 試験用 D88 は自作の変換で作ったもので、実物のエミュレーター用イメージではまだ試していない。**未確認**: 実物の D88、片面・単密度、セクター長の混在、FAT12 でないディスク(富士通 F-BASIC の独自形式など)。
**English**: `wp-extract` now reads D88 (.d88/.d77/.d98, widely used by Japanese emulators). It checks the header size field and track offsets, sorts each track's sectors by number into a flat image, then extracts it as FAT12. Test: a 720 KB image was turned into a D88 with deliberately reversed sector order by a test script (`tests/mkd88.py`); the extracted files match the flat-image extraction with `cmp`. A truncated D88 stops with a size-mismatch error. **Note**: the test D88 was made by our own converter, not a real emulator image. **Unverified**: real D88 files, single-sided or single-density disks, mixed sector sizes, non-FAT12 disks (such as Fujitsu F-BASIC's own format).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで Shift_JIS 名の復元、F-BASIC ディスク形式の調査、文書のテキスト変換を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: Shift_JIS names, F-BASIC disk format research, text conversion; docs JA/EN, push, VPS ff.

## 2026-12-02 00:39 日本語(Shift_JIS)のファイル名の復元 / Restoring Shift_JIS file names
**日本語**: `wp-extract` で、ファイル名が Shift_JIS として正しく読めれば日本語に戻すようにした(`encoding_rs`)。読めない、または `/ \ : * ? " < > |` や制御文字を含むときだけ、これまでどおり `%XX` で残す。試験: 720KB のイメージのディレクトリ項目に「文書」(95B6 8F91)を書き込み、`文書.TXT` として取り出され中身 `hello` が一致。cargo test 83 件成功。**未確認**: 実機で作られた日本語名のディスク、1 バイト目が 0xE5 の文字(MS-DOS では 0x05 で記録される)の扱い。
**English**: `wp-extract` now restores file names that decode cleanly as Shift_JIS (`encoding_rs`); only undecodable names or names containing `/ \ : * ? " < > |` or control characters fall back to `%XX`. Test: wrote 「文書」 (95B6 8F91) into a directory entry of a 720 KB image; it came out as `文書.TXT` with matching content `hello`. 83 cargo tests pass. **Unverified**: disks with Japanese names written on real machines, names starting with byte 0xE5 (stored as 0x05 in MS-DOS).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで 0x05 先頭名の扱い、Shift_JIS 文書のテキスト変換(UTF-8 化)、F-BASIC ディスク形式の調査を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: 0x05 lead byte, Shift_JIS text to UTF-8, F-BASIC disk format; docs JA/EN, push, VPS ff.

## 2026-12-02 00:45 Shift_JIS 文書の UTF-8 化(`pl2pl wp-text`)と 0x05 先頭名 / Shift_JIS text to UTF-8, 0x05 lead byte
**日本語**: `pl2pl wp-text <dir|file> --out <dir>` を追加。ワープロが書き出した MS-DOS 形式のテキスト(Shift_JIS、CR LF、末尾の 0x1A)を UTF-8(LF)に変換する。元のファイルは変えず、既にある出力は上書きせず、読めないバイトの数を報告する。また `wp-extract` で、先頭バイトが 0x05 の名前(MS-DOS は 0xE5 で始まる漢字をこう記録する)を 0xE5 に戻すようにした。試験: 「日本語」「テスト」の Shift_JIS 文書が UTF-8 の「日本語\nテスト\n」になり、0x1A 以降は除かれた。名前 05 40 のファイルは E5 40 の漢字「蕁」として取り出された。**未確認**: 実機のワープロが書き出したテキスト、機種依存文字(NEC の丸付き数字など。encoding_rs の Shift_JIS は WHATWG 準拠で CP932 寄り)、一太郎・Word 形式への変換。
**English**: Added `pl2pl wp-text <dir|file> --out <dir>`: converts MS-DOS text exported by word processors (Shift_JIS, CR LF, trailing 0x1A) to UTF-8 (LF). Sources are untouched, outputs never overwritten, and undecodable bytes are counted. `wp-extract` now maps a leading 0x05 name byte back to 0xE5 (MS-DOS stores kanji starting with 0xE5 this way). Tests: a Shift_JIS 「日本語」「テスト」 file became UTF-8 with everything after 0x1A dropped; a name 05 40 came out as the kanji E5 40 「蕁」. **Unverified**: text exported by real word processors, vendor-specific characters (NEC circled numbers etc.; encoding_rs Shift_JIS follows WHATWG, close to CP932), conversion to Ichitaro or Word formats.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで UTF-8 から RTF/docx への書き出し、F-BASIC ディスク形式の調査、専用機形式の資料探しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: UTF-8 to RTF/docx, F-BASIC disk format, machine format research; docs JA/EN, push, VPS ff.

## 2026-12-02 00:48 機種依存文字(NEC 特殊文字・IBM 拡張)の確認 / Vendor-specific characters checked
**日本語**: `wp-text` で NEC 特殊文字(0x8740「①」・0x8754「Ⅰ」・0x878D「㍾」)、NEC 選定 IBM 拡張(0xED40)、IBM 拡張(0xFA5C)を変換し、結果「①Ⅰ㍾纊纊」が Python の cp932 の変換と一致した(読めないバイト 0)。つまり Windows・PC-98 系の機種依存文字は CP932 どおりに読める。**未確認**: 富士通・シャープ・東芝など各社ワープロ独自の外字(CP932 の外にあり、資料が要る)。RTF・docx への書き出しは、結果を開いて確かめる LibreOffice・pandoc がこの環境に無いため未着手。
**English**: `wp-text` converted NEC special characters (0x8740 ①, 0x8754 Ⅰ, 0x878D ㍾), NEC-selected IBM extensions (0xED40) and IBM extensions (0xFA5C); the result 「①Ⅰ㍾纊纊」 matches Python's cp932 decoding (0 undecodable bytes). So Windows/PC-98 vendor characters decode as CP932. **Unverified**: each maker's own word-processor external characters (Fujitsu, Sharp, Toshiba; outside CP932, need documentation). RTF/docx export not started because LibreOffice and pandoc are not available here to check the result.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで RTF/docx 書き出し(確認手段の用意から)、各社ワープロの外字・独自形式の資料探し、F-BASIC ディスク形式の調査を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: RTF/docx export (set up a way to check), maker external characters and formats, F-BASIC disk format; docs JA/EN, push, VPS ff.

## 2026-12-02 00:55 RTF への書き出し(`wp-text --rtf`) / RTF export
**日本語**: `pl2pl wp-text ... --rtf` で、Shift_JIS の文書を RTF(`.rtf`)に書き出せるようにした。ASCII 以外は `\uN?`(16ビット符号付き、補助面はサロゲート対)、`\ { }` はエスケープ、改行ごとに `\par`。確認のため WSL に pandoc 3.1.3 を導入し、出力を `pandoc -f rtf -t plain` で読み戻すと「日本語{a}」「①テスト」が正しく出た。**未確認**: Word・一太郎・LibreOffice で開いた見た目、罫線・ルビ・字下げなどの書式(まだ扱わない)、docx 書き出し。
**English**: `pl2pl wp-text ... --rtf` writes Shift_JIS documents as RTF (`.rtf`): non-ASCII as `\uN?` (signed 16-bit, surrogate pairs for supplementary planes), `\ { }` escaped, `\par` per line. Installed pandoc 3.1.3 in WSL to check; reading the output back with `pandoc -f rtf -t plain` gives 「日本語{a}」 and 「①テスト」 correctly. **Unverified**: how it looks in Word, Ichitaro or LibreOffice; formatting such as ruled lines, ruby and indents (not handled yet); docx export.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで docx 書き出し(pandoc で読み戻して確認)、各社ワープロの独自形式・外字の資料探し、F-BASIC ディスク形式の調査を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: docx export (verify with pandoc), maker formats and external characters, F-BASIC disk format; docs JA/EN, push, VPS ff.

## 2026-12-02 00:40 docx への書き出し(`wp-text --docx`) / docx export
**日本語**: `pl2pl wp-text ... --docx` で、Shift_JIS の文書を最小構成の docx(1行=1段落、無圧縮 zip、外部の部品なし)に書き出せるようにした。Python の zipfile でエラー0、pandoc 3.1.3 で読み戻すと「日本語 <a>&b」「①テスト」が正しく出た(`< > &` もエスケープ済み)。試験は83件成功。**訂正**: 直前の RTF の節の時刻「00:55」は誤りで、実際は 00:30 ごろ。**未確認**: Word・一太郎・LibreOffice で開いた見た目、書式(フォント・罫線・ルビ)。
**English**: `pl2pl wp-text ... --docx` writes Shift_JIS documents as a minimal docx (one paragraph per line, stored zip, no external crates). Python zipfile reports no errors, and pandoc 3.1.3 reads back 「日本語 <a>&b」 and 「①テスト」 correctly (`< > &` escaped). 83 tests pass. **Correction**: the previous RTF section's time "00:55" is wrong; it was about 00:30. **Unverified**: how it looks in Word, Ichitaro or LibreOffice; formatting (fonts, ruled lines, ruby).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで各社ワープロの独自形式・外字の資料探し、F-BASIC ディスク形式、docx/RTF からの逆変換(読み込み)を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: maker formats and external characters, F-BASIC disk format, reading docx/RTF back; docs JA/EN, push, VPS ff.

## 2026-12-02 00:45 RTF の読み込み(逆変換) / Reading RTF back
**日本語**: `pl2pl wp-text` に `.rtf` を渡すと、本文だけを取り出して UTF-8 の `.txt` にするようにした(`\uN?`・サロゲート対・`\'hh`(CP932)・`\par`・`\tab`・エスケープに対応、フォント表などは読み飛ばす)。試験: 書き出し→読み込みで元の文(絵文字を含む)に戻る、`\'93\'fa` が「日」になる。実ファイルでも「日本語 <a>&b」「①テスト」に戻った。**未確認**: Word・一太郎が書き出した本物の RTF(表・図・脚注など)、docx の読み込み。
**English**: Passing `.rtf` to `pl2pl wp-text` now extracts the body text into a UTF-8 `.txt` (`\uN?`, surrogate pairs, `\'hh` as CP932, `\par`, `\tab`, escapes; font tables and similar groups are skipped). Tests: export then import returns the original text (emoji included), and `\'93\'fa` becomes 「日」. A real file round-trips to 「日本語 <a>&b」 and 「①テスト」. **Unverified**: real RTF written by Word or Ichitaro (tables, images, footnotes), reading docx.
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで docx の読み込み、各社ワープロの独自形式・外字の資料探し、F-BASIC ディスク形式を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: read docx, maker formats and external characters, F-BASIC disk format; docs JA/EN, push, VPS ff.

## 2026-12-02 00:50 docx の読み込み / Reading docx
**日本語**: `pl2pl wp-text` に `.docx` を渡すと、本文を UTF-8 の `.txt` にするようにした(zip の中央ディレクトリから `word/document.xml` を探し、無圧縮と deflate に対応。依存 `flate2` を追加。段落=1行、`w:tab`=タブ、`w:br`=改行)。確認: 自前の docx は元の文に戻る(試験85件成功)。pandoc 3.1.3 が作った deflate 圧縮の docx も読め、pandoc が解釈した通りの本文(Markdown の `<a>` は HTML として消え、2行は1段落)になった。**未確認**: Word・一太郎・LibreOffice が保存した docx(表・脚注・図・ルビ)。
**English**: Passing `.docx` to `pl2pl wp-text` now writes the body as UTF-8 `.txt` (finds `word/document.xml` through the zip central directory; stored and deflate supported; added the `flate2` dependency; one line per paragraph, `w:tab` as a tab, `w:br` as a newline). Verified: our own docx round-trips (85 tests pass); a deflate-compressed docx made by pandoc 3.1.3 is read and gives the text as pandoc interpreted it (the Markdown `<a>` was dropped as HTML, two lines became one paragraph). **Unverified**: docx saved by Word, Ichitaro or LibreOffice (tables, footnotes, images, ruby).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで各社ワープロの独自形式・外字の資料探し、F-BASIC ディスク形式、LibreOffice での docx/RTF 確認を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: maker formats and external characters, F-BASIC disk format, checking docx/RTF in LibreOffice; docs JA/EN, push, VPS ff.

## 2026-12-02 00:55 富士通 F-BASIC のディスクからの取り出し(`wp-extract --fbasic`) / Extracting files from Fujitsu F-BASIC disks
**日本語**: FM-7 系の F-BASIC(Disk BASIC)のディスク像(2D、256バイト×16セクタ、ベタまたは D77)からファイルを取り出す `pl2pl wp-extract <像> --out <dir> --fbasic` を追加した。配置は yas-sim/floppy_image_library_d88_d77(Apache-2.0)のソースで確認した: FAT は LBA 32(C1 H0 R1)の6バイト目から1クラスタ1バイト、ディレクトリは LBA 35 から28セクタ・1件32バイト(名前8・3バイト空き・種類・ASCII・ランダム・先頭クラスタ)、クラスタ0はトラック4、1クラスタ8セクタ、0xC0〜0xC7 は最終(使用セクタ数-1)、0xFD は最終で0セクタ。拡張子は ASCII なら `.txt`、BASIC の中間コードなら `.bas.bin`、データは `.dat`、機械語は `.bin`。合成の像で2クラスタのつながり・最終セクタ数・削除済みの読み飛ばしを試験(試験86件成功)。**未確認**: 本物の FM-7 ディスク像(手元に無い)、BASIC の中間コードを文字に戻す処理(yas-sim の `fbasic_ir_table.py` が参考になる)、FM-77AV の 2DD。
**English**: Added `pl2pl wp-extract <image> --out <dir> --fbasic` to pull files out of FM-7 F-BASIC (Disk BASIC) images (2D, 256 bytes × 16 sectors, flat or D77). The layout was checked in the source of yas-sim/floppy_image_library_d88_d77 (Apache-2.0): FAT at LBA 32 (C1 H0 R1) from byte 6, one byte per cluster; directory from LBA 35 for 28 sectors, 32-byte entries (name 8, 3 spare, type, ASCII, random, first cluster); cluster 0 at track 4; 8 sectors per cluster; 0xC0-0xC7 mark the last cluster (sectors used - 1); 0xFD marks a last cluster with 0 sectors. Extensions: `.txt` for ASCII, `.bas.bin` for tokenized BASIC, `.dat` for data, `.bin` for machine code. A synthetic image tests a two-cluster chain, the last-sector count and skipping deleted entries (86 tests pass). **Unverified**: a real FM-7 disk image (none at hand), detokenizing BASIC (yas-sim's `fbasic_ir_table.py` is a reference), FM-77AV 2DD.
Sources: [yas-sim/floppy_image_library_d88_d77](https://github.com/yas-sim/floppy_image_library_d88_d77).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで F-BASIC 中間コードの文字化(detokenize)、各社ワープロの独自形式・外字の資料探しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: F-BASIC detokenizer, maker formats and external characters; docs JA/EN, push, VPS ff.

## 2026-12-02 01:00 F-BASIC 中間コードを文字の BASIC へ戻す / F-BASIC detokenizer
**日本語**: `wp-extract --fbasic` が BASIC の中間コード(種類0・ASCII でない)を見つけたら、`.bas.bin` に加えて文字の `.bas` も書き出すようにした(`fbasic_detokenize`)。キーワード表 `src/fbasic_ir.rs`(168語、0xFF 前置きの拡張を含む)は yas-sim/floppy_image_library_d88_d77 の `fbasic_ir_table.py`(Apache-2.0)から機械的に作った。数値(1/2バイト整数・行番号・単精度・倍精度)、文字列、REM と `'`、行頭の `:` に対応。同じバイト列を本家 Python の `F_BASIC_IR_decode` と私の Rust 版に通し、`10 PRINT"A";12` `20 ' x` で完全一致(試験87件成功)。2バイト整数は本家が符号なしで読むところを符号つきにした(負の定数のため、未検証)。**未確認**: 本物の FM-7 ディスク像、保護つきプログラム、負の浮動小数点の符号、半角カナ(ASCII-J)の扱い。
**English**: When `wp-extract --fbasic` finds tokenized BASIC (type 0, not ASCII), it now writes a text `.bas` next to `.bas.bin` (`fbasic_detokenize`). The keyword table `src/fbasic_ir.rs` (168 words, including 0xFF-prefixed ones) was generated mechanically from yas-sim/floppy_image_library_d88_d77 `fbasic_ir_table.py` (Apache-2.0). Handles numbers (1/2-byte integers, line numbers, single and double floats), strings, REM and `'`, and a leading `:`. The same bytes fed to the upstream Python `F_BASIC_IR_decode` and to this Rust version give identical output (`10 PRINT"A";12`, `20 ' x`); 87 tests pass. 2-byte integers are read as signed here, where upstream reads them unsigned (for negative constants; unverified). **Unverified**: real FM-7 disk images, protected programs, the sign of negative floats, half-width kana (ASCII-J).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで、取り出した `.bas` を `basic2rust --dialect fbasic` に通す通し試験、各社ワープロの独自形式・外字の資料探しを進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: end-to-end `.bas` → `basic2rust --dialect fbasic`, maker formats and external characters; docs JA/EN, push, VPS ff.

## 2026-12-02 01:10 空白なしの BASIC(`FORI=1TO3`)に対応 / BASIC written without spaces
**日本語**: F-BASIC の中間コードから戻した文や当時の雑誌掲載プログラムは `FORI=1TO3:PRINTI;:NEXT` のように空白なしで書かれることが多い。`basic2rust` が行を読む前に、本物の BASIC と同じく予約語を左から最長一致で切り出して空白を入れる処理(`spacify`)を足した。文字列の中、REM と `'` の後ろ、`FN` の直後の関数名(`FNSQ`)は変えない。機種固有の語(VPOKE・SYMBOL など)も1語として扱う。確認: 新しいサンプル `nospace.bas` を rustc で実行し `A 12` / ` 1  2  3 OK` / `SUB` を得た(手計算と一致)。既存のサンプル8本は4方言(n88・fbasic・msx・hitachi)すべてで、変更前の版と出力が1バイトも変わらないことを確認。試験87件成功。**注意**: 本物の BASIC と同じく、`TOTAL` のような変数名は `TO TAL` に分かれる(当時の仕様どおり)。**未確認**: 中間コードの像から取り出した `.bas` を通した実例(本物の FM-7 ディスクが無い)。
**English**: Programs detokenized from F-BASIC and period magazine listings are often written without spaces, like `FORI=1TO3:PRINTI;:NEXT`. `basic2rust` now first splits out reserved words by leftmost longest match, as the real BASIC tokenizer does (`spacify`). Strings, anything after REM or `'`, and the function name right after `FN` (`FNSQ`) are left alone; model-specific words (VPOKE, SYMBOL, ...) count as single words. Verified: the new sample `nospace.bas` runs under rustc and prints `A 12` / ` 1  2  3 OK` / `SUB` (matches hand calculation); the 8 existing samples produce byte-identical output to the previous version in all 4 dialects (n88, fbasic, msx, hitachi); 87 tests pass. **Note**: as on the real BASIC, a variable named `TOTAL` splits into `TO TAL` (period behavior). **Unverified**: a `.bas` extracted from a real tokenized disk image (no real FM-7 disk at hand).
**再開用メッセージ / Resume**: `F:\pl2pl\PORTING.md` 末尾を読み、確認なしで各社ワープロの独自形式・外字の資料探し、MSX・N88 の中間コード形式の調査を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue: maker WP formats and external characters, MSX and N88 tokenized formats; docs JA/EN, push, VPS ff.

## 2026-12-02 00:53 MSX BASIC 中間言語の復元 `basic-detok --format msx` / MSX tokenized BASIC detokenizer
**日本語**: `pl2pl basic-detok <dir> --out <dir> --format msx` を追加(`src/msx_tok.rs`)。命令表・関数表、数値(8進・16進・行番号・1バイト・整数・単精度/倍精度BCD)、`'`・ELSE の特別な格納、REM・DATA・文字列の中身をそのまま出す処理に対応。表は MSX Red Book の記載に基づく。検証は r8format の見本3本(ライセンスが無いため比較だけに使い、取り込んでいない)と比べ、プログラム部分は全行一致。違いは REM・DATA・文字列内の 0x80 以上のバイトだけで、0xA1〜0xDF は JIS 半角カナ、それ以外(MSX 独自のグラフィック文字)は U+FFFD で「失われた」ことを示す。**未確認**: 実機・エミュレーターでの往復、グラフィック文字の対応表、N88 の中間言語。
**English**: Added `pl2pl basic-detok <dir> --out <dir> --format msx` (`src/msx_tok.rs`): statement and function tables, numbers (octal, hex, line, byte, int, single/double BCD), the special storage of `'` and ELSE, and literal REM/DATA/string contents. Tables follow the MSX Red Book. Compared with three r8format samples (used only for comparison, not included, as it has no license): every program line matches. Only bytes 0x80 and above in REM/DATA/strings differ: 0xA1-0xDF become JIS half-width kana, others (MSX graphic characters) become U+FFFD to mark the loss. **Unverified**: round trips on a real machine or emulator, a graphic-character table, N88 tokens.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで N88 中間言語の復元、MSX グラフィック文字表、s390x の QEMU 確認を進める。4文書を日英で更新・push、VPS は ff。実測してから完了、秘密なし、新RESTなし、返答は日本語。 / Continue without asking: N88 detokenizer, MSX graphic table, s390x QEMU; update the 4 docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:56 s390x(IBM Z)のリンクと QEMU 実行 / s390x link and QEMU run
**日本語**: WSL(Ubuntu-24.04)に `s390x-linux-gnu-gcc`・`qemu-s390x`・Rust の `s390x-unknown-linux-gnu` がそろった。`basic2rust` の出力3本(data・swap・nospace)を s390x(ビッグエンディアン、IBM S/390 の ELF)向けにリンクし、`qemu-s390x` で実行した結果が x86_64 版の出力とバイト単位で一致。**未確認**: 本物の IBM Z 機、z/OS(Linux ではない環境)、COBOL 出力の s390x 実行。
**English**: WSL (Ubuntu-24.04) now has `s390x-linux-gnu-gcc`, `qemu-s390x` and Rust's `s390x-unknown-linux-gnu`. Three `basic2rust` outputs (data, swap, nospace) were linked for s390x (big-endian IBM S/390 ELF) and run under `qemu-s390x`; output is byte-identical to the x86_64 build. **Unverified**: real IBM Z hardware, z/OS (not Linux), running COBOL output on s390x.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで `--dialect` 富士通/日立/NEC の差分、N88 中間言語、COBOL 出力の s390x 実行を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: `--dialect` differences, N88 tokens, COBOL output on s390x; update docs JA/EN, push, fast-forward the VPS.

## 2026-12-02 00:58 `--dialect` の機種別判定を実測 / Per-dialect classification measured
**日本語**: サンプル `dialect.bas`(VPOKE・SYMBOL・PEN を含む)を4方言で変換した。`msx` では VPOKE だけ、`fbasic`(富士通)では SYMBOL だけ、`hitachi`(日立)では PEN だけが「機種固有」と報告され、ほかは「未対応」になった。`n88`(NEC)では3つとも未対応。どの方言でも rustc で実行でき、出力は ` 1`。**未確認**: 命令一覧の各社マニュアルとの突き合わせ、機種固有命令の代替実装、N88 中間言語の復元。
**English**: The sample `dialect.bas` (with VPOKE, SYMBOL and PEN) was converted in four dialects. `msx` reports only VPOKE as model-specific, `fbasic` (Fujitsu) only SYMBOL, and `hitachi` only PEN; the rest are reported as unsupported. With `n88` (NEC) all three are unsupported. Every dialect's output runs under rustc and prints ` 1`. **Unverified**: checking the statement lists against each maker's manual, replacements for model-specific statements, the N88 detokenizer.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで N88 中間言語の復元、方言別の命令一覧のマニュアル突き合わせ、COBOL 出力の s390x 実行を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: N88 detokenizer, manual cross-check of dialect lists, COBOL output on s390x.

## 2026-12-02 01:10 c2rust 出力の s390x 実行 / c2rust output on s390x
**日本語**: `c2rust` のサンプル出力 45 本をすべて s390x(ビッグエンディアン)向けにリンクし、`qemu-s390x` で実行した。同じ入力を与えた x86_64 版と出力が 45 本とも一致(不一致 0、リンク失敗 0)。**未確認**: 本物の IBM Z 機、z/OS、COBOL 出力の s390x 実行。
**English**: All 45 `c2rust` sample outputs were linked for s390x (big-endian) and run under `qemu-s390x`; with the same input, all 45 match the x86_64 build (0 mismatches, 0 link failures). **Unverified**: real IBM Z, z/OS, COBOL output on s390x.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで COBOL 出力の s390x 実行、N88 中間言語の復元を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: COBOL output on s390x, N88 detokenizer.

## 2026-12-02 01:20 f2rust: DO の増分(負の増分)と終了後の変数値 / f2rust: DO step and loop-variable value after the loop
**日本語**: `f2rust` が `do i = 10, 1, -3` を変換できず、TODO のあと `end do` の `}` だけが出て Rust が壊れていた不具合を直した。DO を while に書き直し、増分(省略時は1、負も可)に対応。Fortran と同じく、ループ終了後の変数の値も残る(例: 10,7,4,1 の後は -2)。サンプル `xlang/f1.f90` は ` sum 22` / ` 22 -2` を出し(手計算と一致)、s390x 版(QEMU)とも一致。テスト 88 件成功。**未確認**: gfortran との突き合わせ(この WSL に gfortran が無い)、ループ中に増分や終値の変数を書き換える場合。
**English**: Fixed a bug where `f2rust` could not convert `do i = 10, 1, -3`: it emitted a TODO and then only the `}` of `end do`, breaking the Rust. DO now becomes a while loop with a step (default 1, negative allowed), and like Fortran the variable keeps its value after the loop (10,7,4,1 then -2). Sample `xlang/f1.f90` prints ` sum 22` / ` 22 -2` (matches hand calculation) and the s390x build under QEMU matches. 88 tests pass. **Unverified**: comparison with gfortran (not in this WSL), loops that modify the step or end variables inside the body.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで gfortran での突き合わせ、COBOL 出力の s390x 実行、N88 中間言語の復元を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: gfortran comparison, COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:13 f2rust を gfortran と突き合わせ / f2rust checked against gfortran
**日本語**: WSL(Ubuntu-24.04)に gfortran を入れ、`xlang/f1.f90`(負の増分の DO を含む)を gfortran でコンパイル・実行した出力と、`f2rust` の Rust 版の出力がバイト単位で一致(` sum 22` / ` 22 -2`、ループ後の変数 -2 も同じ)。s390x 版(QEMU)とも一致。**未確認**: ほかの Fortran サンプルの網羅的な突き合わせ、ループ中に終値・増分を書き換える場合。
**English**: Installed gfortran in WSL (Ubuntu-24.04). The output of `xlang/f1.f90` (with a negative-step DO) compiled by gfortran is byte-identical to the `f2rust` Rust output (` sum 22` / ` 22 -2`, including the -2 after the loop), and to the s390x build under QEMU. **Unverified**: a full comparison over other Fortran samples, loops that modify the end or step inside the body.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで COBOL 出力の s390x 実行、N88 中間言語の復元を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:15 f2rust: 入れ子・0回ループも gfortran と一致 / f2rust: nested and zero-trip loops match gfortran
**日本語**: サンプル `xlang/f2.f90` を追加(入れ子の DO、内側は負の増分、1回も回らない `do i = 5, 1`)。gfortran と `f2rust` の Rust 版の出力が一致(` 25 5 0`、0回ループ後の i=5、内側ループ後の j=0 も同じ)。f1・f2 の2本とも一致。**未確認**: 実数・配列・サブルーチンを含む Fortran。
**English**: Added sample `xlang/f2.f90` (nested DO with a negative inner step and a zero-trip `do i = 5, 1`). gfortran and the `f2rust` Rust output match (` 25 5 0`, including i=5 after the zero-trip loop and j=0 after the inner loop). Both f1 and f2 match. **Unverified**: Fortran with reals, arrays and subroutines.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の実数・配列、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: f2rust reals/arrays, COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:18 f2rust: real / double precision の出力を gfortran と一致 / f2rust: real and double output match gfortran
**日本語**: `real` を f32、`double precision` を f64 として変換し、`1.0d20` のような d 指数を Rust の e 指数に直した。`print *` の小数は gfortran の list-directed(G 形式)を再現する補助関数 `__fr` を出力に入れる(real は有効 9 桁・幅 16、double は 17 桁・幅 25、0.1 未満や大きい値は指数形式、指数は real 2 桁・double 3 桁)。サンプル `xlang/f3.f90`(3.0、123.456、1e10、1e-5、2.25d0、-0.1d0、1d20、12345.678d0)が gfortran とバイト単位で一致。f1〜f3 の3本とも一致、テスト 88 件成功。**未確認**: 繰り上がりで桁が増える境目の値(0.0999999999 など)、負の 0、無限大・NaN、real と double の混在した式。
**English**: `real` becomes f32 and `double precision` f64; d exponents like `1.0d20` become Rust e exponents. For `print *` of reals the output includes a helper `__fr` reproducing gfortran list-directed (G) output: real 9 significant digits in width 16, double 17 digits in width 25, exponent form below 0.1 or for large values, 2-digit (real) or 3-digit (double) exponents. Sample `xlang/f3.f90` (3.0, 123.456, 1e10, 1e-5, 2.25d0, -0.1d0, 1d20, 12345.678d0) is byte-identical to gfortran. f1 to f3 all match; 88 tests pass. **Unverified**: boundary values where rounding adds a digit (e.g. 0.0999999999), negative zero, infinity and NaN, mixed real/double expressions.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の配列・`**`・境目の値、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: f2rust arrays, `**`, boundary values; COBOL on s390x; N88 detokenizer.

## 2026-12-02 01:25 f2rust: 累乗 `**` / f2rust: power operator `**`
**日本語**: `**` を変換するようにした。整数どうしは `pow`(Fortran と同じく整数のまま)、実数を整数乗は `powi`、実数乗は `powf`。整数・小数のリテラル(例 `2 ** 10`)には型を付けて Rust が型を決められるようにした。サンプル `xlang/f4.f90`(`i ** 2` の和 30、`2 ** 10`=1024、real `1.5 ** 2`、double `2.0d0 ** 0.5d0`)が gfortran とバイト単位で一致。f1〜f4 の4本とも一致、テスト 88 件成功。**未確認**: `a ** b ** c`(右結合)、負の整数乗(Fortran は整数除算になる)、括弧の入れ子が深い式。
**English**: `**` is now converted: integer to integer power uses `pow` (stays integer as in Fortran), real to integer power `powi`, real power `powf`. Integer and decimal literals (e.g. `2 ** 10`) get a type suffix so Rust can infer the type. Sample `xlang/f4.f90` (sum of `i ** 2` = 30, `2 ** 10` = 1024, real `1.5 ** 2`, double `2.0d0 ** 0.5d0`) is byte-identical to gfortran. f1 to f4 all match; 88 tests pass. **Unverified**: `a ** b ** c` (right-associative), negative integer powers (integer division in Fortran), deeply nested parentheses.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の配列・右結合の `**`、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: f2rust arrays and right-associative `**`, COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:30 f2rust: 1 次元配列 / f2rust: one-dimensional arrays
**日本語**: `integer :: a(5)`・`real :: r(3)` のような 1 次元配列(大きさは整数)を Rust の固定長配列に変換。Fortran の 1 始まりの添字をそのまま使うため要素を 1 個多く確保し、`a(i)` を `a[(i) as usize]` にする。配列要素への代入・参照・`print *`(整数は幅 11、real は 9 桁の G 形式)に対応。サンプル `xlang/f5.f90`(二乗の和 55、`a(3)`=9、`r(2)`=1.5)が gfortran とバイト単位で一致。f1〜f5 の5本とも一致、テスト 88 件成功。**未確認**: 2 次元以上、大きさが式・定数(parameter)の配列、`a(lo:hi)` の範囲指定、添字の範囲外(Fortran は検査しないが Rust は停止する)、配列全体の代入・print。
**English**: One-dimensional arrays with an integer size, like `integer :: a(5)` or `real :: r(3)`, become fixed Rust arrays. To keep Fortran's 1-based indices, one extra element is allocated and `a(i)` becomes `a[(i) as usize]`. Element assignment, reads and `print *` (integers width 11, reals 9-digit G format) work. Sample `xlang/f5.f90` (sum of squares 55, `a(3)` = 9, `r(2)` = 1.5) is byte-identical to gfortran. f1 to f5 all match; 88 tests pass. **Unverified**: 2D or more, sizes given by expressions or parameters, `a(lo:hi)` bounds, out-of-range indices (Fortran does not check, Rust panics), whole-array assignment and print.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の 2 次元配列・parameter・subroutine、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: f2rust 2D arrays, parameter, subroutines; COBOL on s390x; N88 detokenizer.

## 2026-12-02 01:36 f2rust: parameter 定数 / f2rust: parameter constants
**日本語**: `integer, parameter :: n = 4`・`real, parameter :: h = 0.25` を Rust の不変の変数(`let`)に変換。整数の parameter は配列の大きさ(`integer :: a(n)`)にも使える。サンプル `xlang/f6.f90`(逆順ループで 109、n=4、`h * 4.0`=1.0)が gfortran とバイト単位で一致。f1〜f6 の6本とも一致、テスト 88 件成功。**見つかった未対応**: real と integer を混ぜた式(例 `h * n`)は Fortran では自動で実数に変換されるが、今の出力は Rust の型エラーになる(型の自動変換が未実装)。**未確認**: 式の parameter(`n = 2 * m`)、2 次元配列。
**English**: `integer, parameter :: n = 4` and `real, parameter :: h = 0.25` become immutable Rust `let` bindings. Integer parameters can size arrays (`integer :: a(n)`). Sample `xlang/f6.f90` (reverse loop giving 109, n = 4, `h * 4.0` = 1.0) is byte-identical to gfortran. f1 to f6 all match; 88 tests pass. **Found gap**: mixed real/integer expressions (e.g. `h * n`) are promoted to real automatically in Fortran but currently give a Rust type error (no automatic conversion yet). **Unverified**: parameters defined by expressions (`n = 2 * m`), 2D arrays.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の混合型の自動変換、2 次元配列、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: mixed-type promotion and 2D arrays in f2rust, COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:45 f2rust: 実数と整数の混ざった式 / f2rust: mixed real/integer expressions
**日本語**: Fortran は実数と整数が混ざった式で整数を自動で実数にするので、その式の中の整数の変数に `as f32`(double が含まれれば `as f64`)を付け、整数リテラルは `2` → `2.0` にするようにした(`**` の指数と配列の添字の中はそのまま)。`x = i` のような代入も同じ。`print *` は real と整数の混ざった式を real の 9 桁で出す。サンプル `xlang/f7.f90`(`x / 2 + k`=8.5、`k * 0.5d0 + i`=6.5、`if (x > i)`)と、前回コンパイルできなかった `f6.f90` の `h * n`=1.0 が gfortran とバイト単位で一致。f1〜f7 の7本とも一致、テスト 88 件成功。**未確認**: 実数の式の中にある整数どうしの割り算(Fortran は先に整数で割る、例 `x * (i / 2)`。今は実数で割ってしまうので結果が変わる)、real と double の混在。
**English**: Fortran promotes integers to real in mixed expressions, so integer variables in such expressions now get `as f32` (or `as f64` when a double is involved) and integer literals become `2.0` (except `**` exponents and array indices). Assignments like `x = i` too. `print *` of a mixed real/integer expression uses real 9-digit output. Sample `xlang/f7.f90` (`x / 2 + k` = 8.5, `k * 0.5d0 + i` = 6.5, `if (x > i)`) and `h * n` = 1.0 in `f6.f90` (which previously did not compile) are byte-identical to gfortran. f1 to f7 all match; 88 tests pass. **Unverified**: integer division inside a real expression (Fortran divides integers first, e.g. `x * (i / 2)`; it is now done in real arithmetic, which changes the result), mixed real and double.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の実数式中の整数割り算、2 次元配列、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: integer division inside real expressions and 2D arrays in f2rust, COBOL on s390x, N88 detokenizer.

## 2026-12-02 01:50 f2rust: 実数式の中の整数割り算 / f2rust: integer division inside real expressions
**日本語**: 実数の式の中にある整数だけの括弧(例 `x * (i / 2)`)は、Fortran と同じく先に整数で割ってから実数にするようにした(`((i / 2) as f32)`)。サンプル `xlang/f8.f90`(i=7 で `x * (i / 2)`=3.0、`x * (i / j) + i / 2.0`=6.5)が gfortran とバイト単位で一致。f1〜f8 の8本とも一致、テスト 88 件成功。**未確認**: 括弧のない整数割り算が実数式の先頭にある場合(例 `i / 2 * x`、Fortran は左から計算するので整数割り算になる)、配列の添字の中の割り算、real と double の混在。
**English**: Integer-only parenthesized groups inside a real expression (e.g. `x * (i / 2)`) are now divided as integers first and then converted, as in Fortran (`((i / 2) as f32)`). Sample `xlang/f8.f90` (with i = 7: `x * (i / 2)` = 3.0, `x * (i / j) + i / 2.0` = 6.5) is byte-identical to gfortran. f1 to f8 all match; 88 tests pass. **Unverified**: unparenthesized integer division at the start of a real expression (e.g. `i / 2 * x`, which Fortran evaluates left to right as integer division), division inside array indices, mixed real and double.
**再開用メッセージ / Resume**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、確認なしで f2rust の括弧なし整数割り算・2 次元配列、COBOL 出力の s390x 実行、N88 中間言語を進める。4文書を日英で更新・push、VPS は ff。返答は日本語。 / Continue without asking: unparenthesized integer division and 2D arrays in f2rust, COBOL on s390x, N88 detokenizer.

- **2026-12-02 f2rust: 括弧なしの整数割り算 / unparenthesized integer division**: `z = i / 2 * x` のような括弧なしの整数どうしの割り算を、Fortranと同じく整数で割ってから実数にする(`2.0`のような実数の定数は対象外)。f1〜f9がgfortranと一致、試験88件成功。未了: 2次元配列、real/double混在、COBOLのs390x実行、N88の復号。*Unparenthesized integer division such as `z = i / 2 * x` now divides as integers first, like Fortran (real literals like `2.0` excluded). f1-f9 match gfortran; 88 tests pass. Open: 2D arrays, mixed real/double, COBOL on s390x, N88 detokenizer.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: 2次元配列 / 2D arrays**: `integer :: a(3, 3)` と `a(i, j)` を Rust の `[[i32; 4]; 4]` と `a[i][j]` に変換(1始まりの添字のまま)。f1〜f10がgfortranと一致、試験88件成功。未了: real/double混在、COBOLのs390x実行、N88の復号。*2D arrays now convert to nested Rust arrays; f1-f10 match gfortran; 88 tests pass. Open: mixed real/double, COBOL on s390x, N88 detokenizer.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: real/double混在 / mixed real and double**: double を含む式では real の変数を f64 にそろえ、real へ代入するときは f32 に戻す(Fortranの自動変換と同じ)。f1〜f11がgfortranと一致、試験88件成功。未了: COBOLのs390x実行(cobcなし)、N88の復号。*Mixed real/double expressions now widen reals to f64 and narrow back on assignment to a real; f1-f11 match gfortran; 88 tests pass. Open: COBOL on s390x (no cobc), N88 detokenizer.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 COBOL を s390x で実行 / COBOL on s390x**: `pl2pl cobol` の build.sh に `CROSS=s390x-linux-gnu bash build.sh` を追加(cobc -C で C にしてクロス gcc+s390x の libcob)。x86 の cobc が作る C は BINARY(COMP)を x86 向けに組むため、`-fbinary-byteorder=native` を付けないと s390x で COMP の値が化けることを QEMU で実測し、付けて直した。COBOL_to のサンプル9本が x86 と QEMU(s390x)で出力一致。準備: WSL で `dpkg --add-architecture s390x`+ports.ubuntu.com、`libcob4:s390x`・`libgmp-dev:s390x`。未了: N88の復号、SQL等のサンプル(x86のcobcでも通らないもの)。*`CROSS=s390x-linux-gnu bash build.sh` now cross-builds COBOL for s390x via `cobc -C`; without `-fbinary-byteorder=native` COMP values were garbled on s390x (measured with QEMU). 9 COBOL_to samples match between x86 and QEMU. Open: N88 detokenizer.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: 組み込み関数 / intrinsics**: `mod`・`abs`・`max`・`min`・`sqrt` を、整数と実数の両方で使える総称関数として出力に付けて変換。f1〜f12がgfortranと一致、試験88件成功。未了: N88の復号(資料と実機の保存ファイル待ち)、ほかの組み込み関数(sin・cos・int・real等)。*Intrinsics mod/abs/max/min/sqrt convert via generic helpers; f1-f12 match gfortran; 88 tests pass. Open: N88 detokenizer (needs a token reference and real saved files), more intrinsics.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: 組み込み関数の追加 / more intrinsics**: `sin`・`cos`・`exp`・`log`(real/double両方)、`int`(0方向への切り捨て)、`real` に対応。f1〜f13がgfortranと一致、試験88件成功。未了: N88の復号(資料と実機の保存ファイル待ち)。*Added sin/cos/exp/log (real and double), int (truncation) and real; f1-f13 match gfortran; 88 tests pass. Open: N88 detokenizer.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust の s390x 確認 / f2rust on s390x**: f1〜f13 の変換結果を s390x 向けにクロスビルド(`rustc --target s390x-unknown-linux-gnu`)し、QEMU の出力が x86 の gfortran と13本とも一致。*f2rust output for f1-f13 cross-built for s390x matches x86 gfortran under QEMU (13/13).* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: DO WHILE**: `do while (条件)` を Rust の `while` に変換(else if も確認)。f1〜f14がgfortranと一致、試験88件成功。*`do while` converts to a Rust `while`; f1-f14 match gfortran; 88 tests pass.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: EXIT・CYCLE**: `exit` を break、`cycle` を(DO 変数つきなら増分を足してから)continue に変換。1行の `if (条件) exit` も対応。f1〜f15がgfortranと一致、試験88件成功。*`exit` becomes break and `cycle` becomes continue (after the step for counted DO), including one-line `if (cond) exit`; f1-f15 match gfortran; 88 tests pass.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust: 論理型 / logical**: `logical` の宣言を `bool` に、`.true.`/`.false.` を true/false に、`print *` の論理値を gfortran と同じ T / F に変換。f1〜f16がgfortranと一致、試験88件成功。*`logical` maps to bool, `.true.`/`.false.` to true/false, and `print *` shows T/F like gfortran; f1-f16 match gfortran; 88 tests pass.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 f2rust の s390x 再確認 / s390x recheck**: f1〜f16 を s390x 向けにクロスビルドし、QEMU の出力が x86 の gfortran と16本とも一致。*f1-f16 cross-built for s390x match x86 gfortran under QEMU (16/16).*

- **2026-12-02 f2rust: 整数の組み込み関数の表示 / integer intrinsics in print**: `print *, mod(-7, 3)` などが実数として表示されていた不具合を修正(mod・abs・max・min・int を整数として判定)。負数の mod も gfortran と一致。f1〜f17一致、試験88件成功。*Fixed integer intrinsics being printed as reals; negative mod matches gfortran; f1-f17 match; 88 tests pass.* 再開: 「F:\pl2pl\PORTING.md 末尾から未了を確認なしで続けて」。

- **2026-12-02 02:00 区切りの再開メッセージ / Resume message**: 到達点=f2rust は f1〜f17(整数割り算・2次元配列・real/double混在・組み込み関数・DO WHILE・EXIT/CYCLE・論理型)が gfortran と一致し s390x(QEMU)でも17/17一致、COBOL は `CROSS=s390x-linux-gnu bash build.sh` で9本が x86 と一致、c2rust 45本・basic2rust 3本も s390x 一致、試験88件成功。未了=N88-BASIC の中間コードの復号(トークン資料と実機の保存ファイルが要る)、f2rust の character(文字列)・サブルーチン/関数・書式つき出力。再開: 「F:\pl2pl\PORTING.md 末尾を読み、未了を確認なしで続けて」。*Reached: f2rust f1-f17 match gfortran and s390x (17/17); COBOL cross-build for s390x matches on 9 samples; 88 tests pass. Open: N88 detokenizer (needs a token reference and real saved files), Fortran character, subroutines/functions, formatted output.*

- 2026-12-02 f2rust: character・subroutine/function・書式つき出力・1行if対応(f1〜f20がgfortranと一致)。*f2rust now handles character, subroutines/functions, formatted output and one-line if (f1-f20 match gfortran).*

- 2026-12-02 pl2pl: N88-BASIC 中間コードの復号(`basic-detok --format n88`、実ファイルでの照合は未了)。*N88-BASIC detokenizer added (`basic-detok --format n88`; real-file check pending).*

- 2026-12-02 f2rust: select case 対応(f21一致)。*f2rust: select case supported (f21 matches).*

- 2026-12-02 f2rust: s390x で f1〜f21 が21/21一致。*f2rust: f1-f21 match on s390x (21/21).*

- 2026-12-02 f2rust: 文字列の配列対応(f22一致)。N88の実ファイル照合は未了。*f2rust: character arrays (f22 matches); real N88 file check still open.*

- 2026-12-02 N88の語の表を nBasicDecoder の表と照合して一致。実ファイル照合は未了。*N88 token table matches nBasicDecoder's; real-file check still open.*

- 2026-12-02 N88復号を nBasicDecoder と差分試験(7行中6行一致、差は稀な0x0D/0x1Bのみ)。*N88 detokenizer differential-tested against nBasicDecoder (6/7 lines identical; only rare 0x0D/0x1B differ).*

- **2026-12-02 f2rust 精度の混在・組み込み関数 / mixed precision and intrinsics**: real/double の混在式(`z = x*y+1.0d0` の暗黙変換)と mod・abs・max・min・sqrt などの組み込み関数に対応。サンプル f11・f12 を含む f1〜f22 の全22本が gfortran と出力一致、cargo test 91件成功。**未了**: module、文字列の select case、2次元の文字配列。*f2rust handles mixed real/double expressions and intrinsics (mod, abs, max, min, sqrt, ...). All 22 samples f1-f22 match gfortran; 91 tests pass. Open: module, string select case, 2-D character arrays.*

- **2026-12-02 f2rust 文字列の select case / string select case**: `select case (s)` の `case ('red')`・`case ('green','blue')`・`default` が、既存の展開でそのまま動くことを f23 で実測(gfortran と一致、全23本一致、cargo test 91件成功)。**未了**: module、2次元の文字配列。*String select case works through the existing expansion (f23 matches gfortran; all 23 samples match; 91 tests pass). Open: module, 2-D character arrays.*

- **2026-12-02 s390x 再確認 / s390x recheck**: f1〜f23 を rustc で s390x へクロスビルドし qemu-s390x で実行、23/23 が gfortran と一致(NG 0)。*f1-f23 cross-built for s390x and run under qemu: 23/23 match (0 NG).*

- **2026-12-02 f2rust module / module**: 手続きだけを持つ `module … contains … end module` と `use` は、中の関数・サブルーチンを平らに展開して動く(f24 が gfortran と一致、全24本一致)。出力には `TODO(f2rust): module/use` の注記が残る。**未了**: モジュール変数(共有データ)、2次元の文字配列。*Modules that only hold procedures work by flattening (f24 matches gfortran; all 24 match). Module-level variables and 2-D character arrays are still open.*

- **2026-12-02 f2rust モジュール変数の限界 / module-variable limit**: モジュール変数(`integer :: total = 10` を module に置き、contained の手続きと main が共有)は、いまの変換器では `let` がトップレベルに出てコンパイルできず gfortran と不一致(実測で失敗)。再現ファイルを `tests/samples/xlang-todo/f25_module_vars.f90` に置いた(通常の試験からは外してある)。直すには `static mut` と unsafe(または共有構造体)への書き換えが要る。**未了**: モジュール変数、2次元の文字配列。*Module-level variables shared between contained procedures and the main program do not convert yet: a top-level `let` is emitted and rustc rejects it (measured failure vs gfortran). The repro is in `tests/samples/xlang-todo/f25_module_vars.f90`, excluded from the normal suite. A fix needs `static mut`/unsafe or a shared struct. Open: module variables, 2-D character arrays.*

- **2026-12-02 c2rust ポインター・文字列・マクロの拡張 / c2rust pointers, strings, macros**: `realloc`・`memcpy`・`memmove`・`memcmp`・`strstr`、`char **`(ポインターのポインター)の宣言とキャスト、`char *` 欄を持つ構造体、文ブロックのマクロ(`SWAP(t, a, b)`、型を引数に取れる)を追加。新サンプル8本(ptrvar・strmalloc・ptrstruct・strfn2・reallocarr・strsearch・strarr・macroblk)で gcc と rustc の出力が一致、`cargo test` 全件成功(WSL Ubuntu-24.04)。**未了**: 複雑なマクロ・`scanf` の一部。*Added realloc/memcpy/memmove/memcmp/strstr, `char **` declarations and casts, structs with `char *` fields, and statement-block macros such as `SWAP(t, a, b)` (types as arguments). Eight new samples match gcc vs rustc output and all `cargo test` pass (WSL Ubuntu-24.04). Open: complex macros and parts of `scanf`.*

- **2026-12-02 f2rust 2次元の文字配列・連続する文字の出力 / 2-D character arrays and adjacent character output**: `character(len=3) :: g(2,2)` を1次元へ平らにして対応(`g(i,j)` → `i + j*(行数+1)`、f26)。あわせて、文字どうしが続く `print`(`print *, g(1,1), g(2,1)`)で gfortran が区切りの空白を入れない点を再現。f1〜f26 の全26本が gfortran と一致、s390x も再確認、cargo test 91件成功。**未了**: モジュール変数(`tests/samples/xlang-todo/f25_module_vars.f90`)。*2-D character arrays are flattened (`g(i,j)` -> `i + j*(rows+1)`, f26), and adjacent character items in `print` no longer get a separator space, as in gfortran. All 26 samples match, s390x rechecked, 91 tests pass. Open: module variables.*

- **2026-12-02 f2rust モジュール変数 / module variables**: module の変数(contains より前の宣言)を `static mut __M_名前` に置き、使う手続きと main の先頭で `&mut` の別名(unsafe は1行)として共有。f25 が gfortran と一致(`22`・`1.0`)、f1〜f26 全26本が x86 と s390x(QEMU)で一致、cargo test 91件成功。サンプルは `tests/samples/xlang/` へ移した。限界: スカラーの数値・論理のみ(module の配列・文字列変数は未対応)、局所変数が同名なら局所を優先。*Module variables become `static mut` shared through a `&mut` alias at the top of each procedure and main (one unsafe line). f25 matches gfortran; all 26 samples match on x86 and s390x; 91 tests pass; the sample moved to `tests/samples/xlang/`. Limits: scalar numeric/logical only; a same-named local shadows it.*

- **2026-12-02 依存更新(url 脆弱性・メジャー更新) / Dependency updates (url advisory, majors)**: `converters/cobol_to` の `url` を 2.5.9 へ(RUSTSEC-2026-0592)。`rfd` 0.18(Windows で `cargo check` 成功)、`sha2` 0.11、`sysinfo` 0.40(`System::new()` が `Result` に。失敗時はメモリ0扱いで最小LLM候補)、`ureq` 3(`tls` は `ureq/rustls`、`.set`→`.header`、`.timeout`→`config().timeout_global`、`Error::Status` はステータス確認で再現)。ルートの `cargo test` は全件成功(WSL Ubuntu-24.04)。**未確認**: `cobol_to` のGUIはWSLにwayland開発ライブラリが無くLinuxでは未ビルド、`rfd` 0.18 の実画面での動作は未確認。*Updated `url` to 2.5.9 in cobol_to (RUSTSEC-2026-0592), `rfd` 0.18 (Windows `cargo check` OK), `sha2` 0.11, `sysinfo` 0.40 (`System::new()` now returns `Result`; on failure memory counts as 0, picking the smallest LLM), and `ureq` 3 (`tls` = `ureq/rustls`, new header/timeout API, status errors reproduced by checking the code). Root `cargo test` passes in WSL. Unverified: the cobol_to GUI is not built on Linux (no wayland dev libs in WSL) and `rfd` 0.18 was not exercised on a real screen.*

- **2026-12-02 ワープロ文書: 罫線・ルビ・字下げ・外字 / ruled lines, ruby, indent, gaiji** (`src/wp.rs`, `pl2pl wp-text`)
  **日本語**: (1) 罫線: Shift_JIS の罫線文字(0x849F〜0x84BE の ─│┌┐┘└├┬┤┴┼・太線・二重線、全角の ＋ー｜)で囲まれた表を検出し、docx は `w:tbl`(`w:tblBorders`、細/太/二重)、RTF は `\trowd \clbrdr*` の表にする。罫線だけの行は段落罫線(`w:pBdr` / `\brdrb`)。区切りの罫線があればその間を1行(セル内は複数行)、無ければ1行ずつを1行とする。逆方向: docx の表と段落罫線は `wp-text` で罫線文字のテキスト(細線)に戻る。(2) ルビ: `｜親《ルビ》`・`漢字《かんじ》`(青空文庫風)を docx の `w:ruby`、RTF の EQ フィールドへ。docx から `｜親《ルビ》` に戻る。(3) 字下げ: 行頭の全角空白(1個=210twip)・タブ(840)を `w:ind firstLine` / `\fi` へ。読み戻しは全角空白。(4) 外字: 0xF040〜0xF9FC は私用領域 U+E000〜U+E757 に写して保持し、`wp-text` が元の Shift_JIS コードを一覧表示。読めないバイトは `〔SJIS:8F40〕` と注記して残す(置換文字にしない)。**実測**: cargo test 95件成功(表・ルビ・字下げ・外字の往復)、WSL の pandoc 3.1.3 で docx も RTF も 4行×2列の表とセル文字が一致、docx の XML に `w:ind`・`w:ruby`・U+E000/U+E757 を確認。**未了/限界**: pandoc は `w:ruby` と字下げを読み込まない(ルビの親文字が消える。当方の読み戻しは保持)、RTF のルビは Word の EQ フィールドで Word 実機未確認、RTF から読み戻したルビは親文字のみ、結合セル・斜線・色・左インデント(行全体)・機種固有のルビ記法・各社の外字の字形対応表は未対応(資料未調査)、罫線に挟まれた独立の罫線行は表の区切り行になる。
  **English**: (1) Ruled lines: tables drawn with Shift_JIS box characters (0x849F-0x84BE, thick/double, and full-width ＋ー｜) become `w:tbl` with `w:tblBorders` (thin/thick/double) in docx and `\trowd \clbrdr*` tables in RTF; a lone rule line becomes a paragraph border (`w:pBdr` / `\brdrb`). Reverse: docx tables and paragraph borders return as box-character text (thin lines) through `wp-text`. (2) Ruby: Aozora-style `｜base《ruby》` and `漢字《かんじ》` become `w:ruby` in docx and an EQ field in RTF; docx returns to `｜base《ruby》`. (3) Indent: leading full-width spaces (210 twips each) and tabs (840) become `w:ind firstLine` / `\fi`; read-back gives full-width spaces. (4) Gaiji: 0xF040-0xF9FC map to the private use area U+E000-U+E757 and are kept; `wp-text` lists the original Shift_JIS codes. Undecodable bytes are kept as `〔SJIS:8F40〕` annotations, never replacement characters. **Measured**: 95 cargo tests pass; with WSL pandoc 3.1.3 both docx and RTF read back as a 4x2 table with identical cell text; the docx XML contains `w:ind`, `w:ruby` and U+E000/U+E757. **Open/limits**: pandoc ignores `w:ruby` and indents (the ruby base disappears; our own read-back keeps it); RTF ruby uses a Word EQ field, not checked in real Word; RTF read-back keeps only the ruby base; merged cells, diagonals, colors, whole-paragraph left indent, maker-specific ruby notation and glyph tables for maker gaiji are not handled (not researched); a standalone rule line between table rows acts as a row separator.

- **2026-12-02 f2rust module の配列・文字列 / module arrays and strings**: **日本語**: module の配列(1次元・2次元、サイズは数値か module の parameter)と `character(len=N)` 変数も `static mut` で共有(文字列は main の先頭で初期値を入れる)。配列の添字に実数への変換が入って `w((i as f32))` となり配列とみなされない不具合(実数配列全般)も直した。新サンプル f27・f28。実測: gfortran と f1〜f28 全件一致、s390x(qemu)28/28、cargo test 全成功。未対応: 配列の初期値リスト `(/ ... /)`、文字列の配列、サイズが実行時に決まる module 配列。 **English**: Module arrays (1-D and 2-D; sizes literal or module parameter) and `character(len=N)` variables are now shared through `static mut` too (strings are initialised at the top of main). Also fixed a bug where an integer index inside a real array (`w((i as f32))`) stopped the array from being recognised. New samples f27 and f28. Measured: f1-f28 all match gfortran, s390x (qemu) 28/28, cargo test passes. Not supported: array initialiser lists `(/ ... /)`, character arrays, module arrays sized at run time.

- **2026-12-02 f2rust 配列の初期値リスト・文字列配列 / array initializer lists and string arrays**: **日本語**: 数値配列の初期値リスト `(/ 1, 2, 3 /)`(`[1, 2, 3]` も可、1次元、module 変数・ローカルの両方)と、サイズが定数のローカル文字列配列の初期値リスト `(/ 'one  ', ... /)` に対応(`tests/samples/xlang/f29_arrinit.f90`・`f30_strarrinit.f90`)。WSL Ubuntu-24.04 の gfortran と rustc で f1〜f30 の出力が全件一致、`cargo test` 95件成功。未対応: 2次元の初期値リスト、`reshape`、`3*0` の繰り返し指定、module の文字列配列、実行時サイズの配列の初期値。 **English**: Numeric array initializer lists `(/ 1, 2, 3 /)` (also `[1, 2, 3]`, 1-D, for both module variables and locals) and initializer lists for local string arrays with constant size are supported (`f29_arrinit.f90`, `f30_strarrinit.f90`). Output of f1-f30 matches gfortran in WSL Ubuntu-24.04 (all samples), 95 `cargo test` pass. Not yet: 2-D initializer lists, `reshape`, `3*0` repeat counts, module string arrays, initializers for runtime-sized arrays.

- **2026-12-02 f2rust reshape・data 繰り返し・module 文字列配列 / reshape, data repeats, module string arrays**: **日本語**: 2次元の初期値 `reshape((/ ... /), (/ r, c /))`(列優先、ローカル・module とも)、`data a /3*0, 7, 8/` の繰り返し指定(宣言側の初期値リストへ展開)、module の文字列配列(`character(len=4) :: tag(3) = (/ ... /)`)に対応。実測で重要な点: gfortran は `(/ 3*0, 7, 8 /)` の `3*0` を**掛け算**として扱う(繰り返しは data 文の記法)ため、繰り返しは data 文だけを対象にした。新サンプル `f31_repeat.f90`・`f32_reshape.f90`・`f33_module_strarr.f90`。WSL Ubuntu-24.04 の gfortran と rustc で f1〜f33 の33本が全件一致、`cargo test` 全成功(95件+統合)。未対応: 実行時サイズの配列の初期値、3次元以上の reshape。 **English**: Added 2-D initializers via `reshape((/ ... /), (/ r, c /))` (column-major, locals and module variables), `data a /3*0, 7, 8/` repeat counts (expanded into the declaration's initializer list), and module string arrays (`character(len=4) :: tag(3) = (/ ... /)`). Measured detail: gfortran treats `3*0` inside `(/ ... /)` as **multiplication** (repeat counts belong to the data statement), so repeats are handled for data statements only. New samples `f31_repeat.f90`, `f32_reshape.f90`, `f33_module_strarr.f90`. Output of all 33 samples f1-f33 matches gfortran/rustc in WSL Ubuntu-24.04; `cargo test` passes (95 unit + integration). Not yet: initializers for runtime-sized arrays, reshape of 3 or more dimensions.


## pl2pl pyai(Python 2→3 と AI ライブラリ) / Python 2 to 3 and AI libraries
**日本語**: `pl2pl pyai <dir|file> --out <dir>` は Python 2 を判定して Python 3 へ機械変換し(安全な箇所のみ)、意味が変わる所や変換しきれない所は TODO としてレポートに残す。Python 3 は書き換えない。numpy・torch・transformers など約20の AI/数値ライブラリを検出し、Rust 側の対応先(ndarray・candle・burn・ort・polars、自前の aruaru-llm・rs-whisper)を案内する。Rust コードの自動生成は未了。
**English**: `pl2pl pyai <dir|file> --out <dir>` detects Python 2 and mechanically converts only the safe spots to Python 3, listing semantics-changing or unconvertible spots as TODO in the report. Python 3 files are untouched. It detects about 20 AI/numeric libraries (numpy, torch, transformers, ...) and points to Rust counterparts (ndarray, candle, burn, ort, polars, our aruaru-llm and rs-whisper). Generating Rust code is not done yet.


## 2026-12-02 pyai: 版専用ライブラリの扱い方針 / Policy for libraries tied to one Python version
**日本語**: (1)名前だけ変わった標準ライブラリ(ConfigParser→configparser、Queue→queue、cPickle→pickle、httplib→http.client など)は `import` を自動で書き換え、`as 旧名` を付けて以降の呼び出しをそのまま動かす。(2)Python 2 専用または 3 専用の第三者ライブラリ(MySQLdb・urllib2・PIL・mechanize・asyncio・dataclasses など)は、代わりの道(Python 3 の後継、Rust のクレート)を報告に出す。(3)どちらの版にも代わりが無いものは、**Rust で自作する候補**として報告し、サーバー側が要るなら RPoem、画面や連携が要るなら RPoRea を組み合わせて先に作っておく(自作の部品は `RPoem`/`RPoRea` に置き、pl2pl の対応表 `VERSION_ONLY` に追記して案内する)。実測: pyai のテスト3件成功。f2rust の `do while`・`cycle`・`exit`・負の刻みの試験(f37)も gfortran と出力一致。
**English**: (1) Stdlib modules that only changed name (ConfigParser→configparser, Queue→queue, cPickle→pickle, httplib→http.client, ...) get their `import` rewritten automatically with `as <old name>` so later calls keep working. (2) Third-party libraries tied to Python 2 or 3 (MySQLdb, urllib2, PIL, mechanize, asyncio, dataclasses, ...) get their alternatives (a Python 3 successor or a Rust crate) in the report. (3) Where neither version has a substitute, the library is reported as a **candidate to build in Rust**, combined with RPoem for server-side needs or RPoRea for UI/integration needs, built ahead of time (put such parts in `RPoem`/`RPoRea` and add them to pl2pl's `VERSION_ONLY` table). Measured: 3 pyai tests pass; the f2rust `do while`/`cycle`/`exit`/negative-step sample (f37) matches gfortran.


## 2026-12-02 版専用ライブラリを Rust で自作し、どこからでも使えるようにする設計 / Building missing libraries once in Rust, usable from everywhere
**日本語**: Python 2 専用・3 専用で代わりが無いライブラリは、**Rust で1回だけ作り**、次の3つの入口で配る。(1)Rust からはクレートとしてそのまま。(2)Python からは RPoRea の C ABI(ctypes。Python での実呼び出しは検証済み)か、必要になれば PyO3。(3)Mojo / RMojo からは RPoRea の C ABI(Mojo 1.2 の実呼び出しと Mojo 関数のコールバックは検証済み)。サーバー機能が要るものは RPoem、画面・連携が要るものは RPoRea を組み合わせる。pyai は、版専用のライブラリを見つけると、この届け方を報告に出す。**未了**: 実際の自作部品はまだ無い(第1弾の候補: urllib2 互換の薄い HTTP クライアント、MySQLdb 互換の薄い DB 接続)。実測: pyai テスト3件成功、f2rust の再帰関数・intent(out)・max/min/abs の試験(f38)が gfortran と一致。
**English**: Libraries tied to Python 2 or 3 with no substitute are **built once in Rust** and delivered through three entrances: (1) from Rust as a crate; (2) from Python through RPoRea's C ABI (ctypes; real calls from Python are verified), or PyO3 when needed; (3) from Mojo / RMojo through RPoRea's C ABI (real Mojo 1.2 calls and Mojo-function callbacks are verified). RPoem is added for server-side needs and RPoRea for UI or integration needs. pyai now prints this delivery route when it finds a version-tied library. **Open**: no actual component exists yet (first candidates: a thin urllib2-compatible HTTP client and a thin MySQLdb-compatible DB connector). Measured: 3 pyai tests pass; the f2rust sample with recursion, intent(out) and max/min/abs (f38) matches gfortran.


## 2026-12-02 自作部品の届け先に JavaScript・TypeScript 系を追加 / JS and TS family added as delivery targets
**日本語**: 自作部品の届け先に、JavaScript・TypeScript・RTypeScript(RTypeScript)・RHTML・RCSS を追加した。経路は2つ: (1)RPoRea / RPoem のサーバー越しの Connect 呼び出し(ブラウザの `fetch`、新しい REST は作らない)、(2)画面側で使う部品は WASM。Rust・Python・Mojo / RMojo は RPoRea の C ABI(検証済み)。**未検証**: JavaScript・TypeScript・RTypeScript・RHTML・RCSS からの実呼び出しはまだ試していない(設計のみ)。pyai は版専用ライブラリを見つけると、この届け方を報告に出す。実測: f2rust の実数出力(`sqrt`・`real()` が単精度 9 桁になる修正、f40)を含め f1〜f40 の40件が gfortran と出力一致、cargo test 全件成功。
**English**: JavaScript, TypeScript, RTypeScript (RTypeScript), RHTML and RCSS are added as delivery targets for self-built components. Two routes: (1) Connect calls through an RPoRea / RPoem server (browser `fetch`; no new REST), and (2) WASM for parts used on the page. Rust, Python and Mojo / RMojo use RPoRea's C ABI (verified). **Unverified**: real calls from JavaScript, TypeScript, RTypeScript, RHTML and RCSS have not been tried (design only). pyai prints this route when it finds a version-tied library. Measured: all 40 f2rust samples (f1 to f40) match gfortran, including the real-number print fix for `sqrt` and `real()` (single precision, 9 digits; f40), and all cargo tests pass.


## 用語 / Terms: RHTML・RCSS・RTypeScript
**日本語**: RHTML は Rust 版の HTML5、RCSS は Rust 版の CSS3、RTypeScript(RTypeScript)は Rust 版の TypeScript。自作部品の届け先(JavaScript・TypeScript 系)では、これらを画面側の部品として扱う。名称は利用者の指示による定義で、各リポジトリの実装状況は個別に確認すること(RTypeScript は姉妹リポジトリとして存在、RHTML・RCSS の実装は未確認)。
**English**: RHTML is the Rust edition of HTML5, RCSS the Rust edition of CSS3, and RTypeScript (RTypeScript) the Rust edition of TypeScript. In the delivery targets for self-built components (the JavaScript/TypeScript family) they serve as the page-side parts. These names are definitions given by the owner; check each repository's real state separately (RTypeScript exists as a sister repository; the RHTML and RCSS implementations are unverified).


## 2026-12-02 f2rust: size() 対応 / size() support
**日本語**: 配列の `size(a)`・`size(a, 1)`・`size(a, 2)` を Rust の長さ(確保は 0..=N なので長さ-1)へ変換するようにした。2次元配列の行列積と `size` の試験(f41)を追加。実測: f1〜f41 の41件が gfortran と出力一致、cargo test 全件成功。未了: 3次元以上の `reshape`、2次元の `(/ /)`、`size` の第2引数が 3 以上の場合。
**English**: Array `size(a)`, `size(a, 1)` and `size(a, 2)` now convert to Rust lengths (arrays are allocated 0..=N, so length minus 1). Added a 2-D matrix-multiply sample with `size` (f41). Measured: all 41 samples (f1 to f41) match gfortran and all cargo tests pass. Open: `reshape` of 3 or more dimensions, 2-D `(/ /)`, and `size` with a dimension of 3 or more.


## 2026-12-02 f2rust: allocatable 配列 / allocatable arrays
**日本語**: `integer, allocatable :: v(:)`・`real, allocatable :: m(:,:)` の宣言、`allocate(v(n))`・`allocate(m(r, c))`、`deallocate(v)` を Rust の `Vec` へ変換する(1 始まりのため大きさは +1)。`size` の整数判定と第2引数(実数文脈の `2.0`)も直した。試験 f42(1次元)・f43(2次元)を追加。実測: f1〜f43 の43件が gfortran と出力一致、cargo test 全件成功。未了: `allocate` の複数同時指定・`allocated()`・`move_alloc`・3次元以上。バックグラウンドで 2RPoRea(署名付き cookie)と RFastAPI(メモリの先回り停止)を並行開発中(結果は各リポジトリに記録)。
**English**: `integer, allocatable :: v(:)` and `real, allocatable :: m(:,:)` declarations, `allocate(v(n))`, `allocate(m(r, c))` and `deallocate(v)` now convert to Rust `Vec` (sizes are +1 because of 1-based indexing). The integer check for `size` and its second argument (`2.0` in a real context) were fixed too. Samples f42 (1-D) and f43 (2-D) added. Measured: all 43 samples (f1 to f43) match gfortran and all cargo tests pass. Open: several arrays in one `allocate`, `allocated()`, `move_alloc`, 3 or more dimensions. 2RPoRea (signed cookies) and RFastAPI (pre-emptive memory stop) are being developed in parallel in the background (results are recorded in their own repositories).


## 2026-12-02 紹介ページのダウンロードリンク修正 / Fixed download links on the intro page
**日本語**: 紹介ページ(easy-web.tokyo/pl2pl)の Mac・Linux のダウンロード 4 件が古い版名(0.1.0)で 404 だった(実測)。最新リリース v0.2.3 の実ファイル名に直した。リリースのファイル名に版が入るため、新しい版を出すたびにこの 4 行を更新する(Windows の exe は版なしの名前で自動追従)。f2rust は any/all/count・部分範囲の sum を追加(f44、f1〜f44 の44件が gfortran と一致)。
**English**: The four Mac and Linux download links on the intro page (easy-web.tokyo/pl2pl) used the old version name (0.1.0) and returned 404 (measured). They now use the real v0.2.3 file names. Because the release file names contain the version, update these four lines on every new release (the Windows exe has a versionless name and follows automatically). f2rust gained any/all/count and sliced sum (f44; all 44 samples f1 to f44 match gfortran).


## 2026-12-02 f2rust: allocated() に対応 / allocated() supported
**日本語**: `allocated(v)` を `(!v.is_empty())` に変換(`ops()` の先頭)。f45(未割り当て→allocate→deallocate の判定)が gfortran と出力一致、f1〜f45 の45件一致、cargo test 99件成功。先の失敗の原因は、編集スクリプトが正規表現の `\b` をバックスペース文字として書き込んでいたこと(`cat -v` で `^H` と見えた)。**注意**: 正規表現を自動で書き込むときは `\b` が制御文字になっていないか `cat -v` で確認する。未了: 3次元以上の reshape、2次元 `(/ /)`、`move_alloc`。
**English**: `allocated(v)` now converts to `(!v.is_empty())` (at the top of `ops()`). f45 (not allocated, allocate, deallocate) matches gfortran; all 45 samples f1 to f45 match; 99 cargo tests pass. The earlier failure came from my edit script writing the regex `\b` as a backspace control character (it showed as `^H` in `cat -v`). **Caution**: when writing regexes by script, check with `cat -v` that `\b` is not a control character. Open: reshape of 3+ dimensions, 2-D `(/ /)`, `move_alloc`.
**再開用メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` と `F:\pl2pl\PORTING.md` 末尾「2026-12-02」を読み、未了(f2rust の3次元以上 reshape・2次元 `(/ /)`・`move_alloc`、2RPoRea の式 redirect、RFastAPI 実サーバー、pyai の自作部品、RHTML/RCSS、2RPoRea 紹介ページ)を確認なしで1つずつ。決まり: 実測してから完了、秘密なし、`.tmp-*` は add しない、新RESTなし、日英4文書→push→VPS ff、日本語で返答。 / Continuing from before: read the end of both PORTING.md files and work through the open items above one by one; measure first, no secrets, never add `.tmp-*`, no new REST, update four docs in JA/EN, push, VPS ff, reply in Japanese.


## 2026-12-02 f2rust: 配列リテラル代入・maxloc/minloc・merge / array-literal assignment, maxloc/minloc, merge
**日本語**: `a = (/ 4, 9, 2 /)`(または `[ ]`)の代入、`maxloc(a)`/`minloc(a)`(`, 1` つきも。最初の最大・最小の位置)、`merge(a, b, 条件)` に対応(f46)。f1〜f46 の46件が gfortran と出力一致、cargo test 99件成功。未了: 3次元以上の reshape、2次元 `(/ /)` の代入、`move_alloc`、`maxloc` の複数次元。
**English**: Added assignment from `(/ 4, 9, 2 /)` (or `[ ]`), `maxloc(a)`/`minloc(a)` (with or without `, 1`; first maximum/minimum position) and `merge(a, b, cond)` (f46). All 46 samples f1 to f46 match gfortran; 99 cargo tests pass. Open: reshape of 3+ dimensions, 2-D `(/ /)` assignment, `move_alloc`, multi-dimensional `maxloc`.
**再開用メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` と `F:\pl2pl\PORTING.md` の末尾「2026-12-02」を読み、未了(上記、2RPoRea の式 redirect、RFastAPI 実サーバー、pyai の自作部品、RHTML/RCSS、2RPoRea 紹介ページ)を確認なしで1つずつ。注意: スクリプトで正規表現を書くときは `cat -v` で `\b` が制御文字になっていないか確認、WSL に python3 は無く手元は `python`。決まり: 実測してから完了、秘密なし、`.tmp-*` は add しない、新RESTなし、日英4文書→push→VPS ff。 / Continuing: read the ends of both PORTING.md files and work through the open items one by one. Tip: check with `cat -v` that scripted regexes keep `\b`; there is no python3 in Git Bash (use `python`). Rules as before.


## 2026-12-02 改名: Rust 版の名前を R 始まりに統一 / Rename: Rust editions use the R prefix
**日本語**: ユーザー指示で、TypeScript の Rust 版は **RTypeScript**(旧 RS-TypeScript)、JavaScript の Rust 版は **RJavaScript**(旧 RS-JavaScript)、BootStrap の Rust 版は **RBootStrap**(旧 RS-BootStrap)に統一した。GitHub のリポジトリ名・手元フォルダー(`F:\RTypeScript` など)・crate 名(`rtypescript`・`rjavascript`・`rbootstrap`)・文書・参照(pl2pl、runo、Reaxt、RPoem、RPoRea、RNode.js、open-easy-web ほか)を一括で置換し push 済み(旧URLは自動で転送)。RTypeScript 65件・RBootStrap 26件・RNode.js 42件(`--features ts`)の試験が成功。VPS の紹介ページ(easy-web.tokyo/RNode.js)も更新。**未確認/未了**: `RCSS`・`RHTML`・`RS-React`・`RS-GraphQL` など他の `RS-` 名(指示は3つのみ)、`runo/repository/RFrontEnd/` 内の古い複製フォルダー名、Cargo.lock を持つ依存先の再生成。f2rust は `move_alloc`(f47)に対応、f1〜f47 の47件が gfortran と一致(f は Fortran の試料番号)。
**English**: At the user's request the Rust editions are unified: **RTypeScript** (was RS-TypeScript), **RJavaScript** (was RS-JavaScript) and **RBootStrap** (was RS-BootStrap). GitHub repository names, local folders (for example `F:\RTypeScript`), crate names (`rtypescript`, `rjavascript`, `rbootstrap`), docs and references (pl2pl, runo, Reaxt, RPoem, RPoRea, RNode.js, open-easy-web and more) were replaced in one pass and pushed (old URLs redirect). Tests pass: RTypeScript 65, RBootStrap 26, RNode.js 42 (`--features ts`). The VPS intro page (easy-web.tokyo/RNode.js) was updated. **Unverified/open**: other `RS-` names such as `RCSS`, `RHTML`, `RS-React`, `RS-GraphQL` (only three were requested), the old copy folders under `runo/repository/RFrontEnd/`, and regenerating lock files in dependents. f2rust now handles `move_alloc` (f47); all 47 samples f1 to f47 match gfortran (the f is the Fortran sample number).
**再開用メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` と `F:\pl2pl\PORTING.md` の末尾「2026-12-02」を読み、未了(他の `RS-` 名を統一するかをユーザーに確認、f2rust の3次元以上 reshape と2次元 `(/ /)`、2RPoRea の式 redirect、RFastAPI 実サーバー、pyai の自作部品、RHTML/RCSS、2RPoRea 紹介ページ)を進める。決まり: 実測してから完了、秘密なし、`.tmp-*` は add しない、新RESTなし、日英4文書→push→VPS ff、日本語で返答。 / Continuing: read the ends of both PORTING.md files; ask whether to unify the other `RS-` names, then the open items above. Rules as before.

## 2026-12-02 py2rust(Python→Rust) / py2rust
**日本語**: `pl2pl py2rust <dir> --out <dir>` を追加。簡単な Python(int/float/str、算術、print と f文字列、if/elif/else、while/break/continue、`for … in range`、関数・再帰、整数リスト、2変数同時代入、`math.sqrt/pi`)を Rust へ変換。サンプル p1〜p16 が python3 と出力一致。未対応: 文字列リスト、dict、クラス、例外、文字列メソッド(TODO 行で残す)。
**English**: Added `pl2pl py2rust <dir> --out <dir>`: simple Python (int/float/str, arithmetic, print and f-strings, if/elif/else, while/break/continue, `for … in range`, functions and recursion, integer lists, two-variable assignment, `math.sqrt/pi`) to Rust. Samples p1–p16 match python3 output. Unsupported: string lists, dicts, classes, exceptions, string methods (left as TODO lines).

**py2rust の制限 / py2rust limits (2026-12-02)**: **日本語**: Python の整数は無限桁だが、変換後は `i64`(約9.2×10^18 まで)。階乗など大きな値は桁あふれする(未対応。`i128` や多倍長は今後)。リストを関数へ渡す・関数がリストを返す・キーワード引数は未対応。 **English**: Python integers are unbounded, but converted code uses `i64` (up to about 9.2×10^18), so large values such as big factorials overflow (unsupported; `i128` or bignums later). Passing lists to functions, returning lists, and keyword arguments are unsupported.

- py2rust: 文字列リスト対応(p17) / string lists supported (p17). 未了=dict・クラス・例外 / open: dict, classes, exceptions.

- py2rust: dict対応(p18、値は整数のみ) / dict supported (p18, integer values only). 未了=クラス・例外 / open: classes, exceptions.

- py2rust: 例外対応(p19) / exceptions supported (p19). 未了=クラス / open: classes.

- py2rust: クラス対応(p20) / classes supported (p20). 未了=継承・リスト引数 / open: inheritance, list params.

- py2rust: リスト引数/戻り値対応(p21) / list params and returns (p21). 未了=継承・キーワード引数 / open: inheritance, kwargs.

- py2rust: キーワード引数対応(p22) / keyword arguments (p22). 未了=継承・予約語の退避 / open: inheritance, reserved-word escaping.

- py2rust: Rust予約語の退避(p23) / reserved-word escaping (p23). 未了=継承 / open: inheritance.

- f2rust: 2次元where・2次元全配列代入(f63) / 2-D where and whole-array assignment (f63). 未了=3次元where・vprintf/va_copy / open: 3-D where, vprintf/va_copy.

- c2rust: va_copy 対応(c_variadic5) / va_copy support. 未了=vprintf等へのva_list渡し / open: passing va_list to vprintf.

- 2026-12-03 c2rust: vprintfラッパーの展開(c_vprintf) / vprintf wrappers inlined. 未了=vsnprintf・vfprintf / open: vsnprintf, vfprintf.

- 2026-12-03 f2rust: 複数文のwhereブロックと右辺の配列名置換(f64、f1〜f64一致) / multi-statement where blocks and rhs array substitution (f1-f64 match). 未了=3次元where / open: 3-D where.

- 2026-12-03 f2rust: 3次元whereと3次元全配列代入(f65) / 3-D where and whole-array assignment (f65). 未了=3次元の要素ごとの組込み関数・vsnprintf / open: 3-D intrinsics, vsnprintf.

## 2026-12-03 c2rust: vfprintf
日本語: `vfprintf(stdout/stderr, fmt, ap)` を使う可変長ラッパーを呼び出し側へ展開(c_vfprintf.c が gcc と標準出力・標準エラーとも一致、cargo test 全件成功)。未対応: vsnprintf ラッパー、書式が文字列リテラルでない呼び出し。
English: variadic wrappers using `vfprintf(stdout/stderr, fmt, ap)` are inlined at call sites (c_vfprintf.c matches gcc on stdout and stderr; all cargo tests pass). Not yet: vsnprintf wrappers, non-literal formats.

## 2026-12-03 c2rust: vsnprintf / snprintf
日本語: vsnprintf・vsprintf へ渡すだけの可変長ラッパーを呼び出し側へ展開。snprintf が指定の大きさで切り詰めるように修正(以前は切り詰めず書き込んでいた)。c_vsnprintf.c が gcc と一致、cargo test 全件成功。
English: wrappers forwarding to vsnprintf/vsprintf are inlined at call sites. Fixed snprintf to truncate to the given size (it previously wrote the whole string). c_vsnprintf.c matches gcc; all cargo tests pass.

## 2026-12-03 py2rust: type hints / kwargs
日本語: 型注釈つきの def、メソッドとコンストラクターのキーワード引数・既定値、利用者の main() との名前衝突に対応(p24.py)。py2rust の全24サンプルが python3 と出力一致、cargo test 全件成功。型注釈は読み捨てで、引数は整数として扱う。
English: handles annotated defs, keyword/default arguments for methods and constructors, and a user main() clashing with Rust main (p24.py). All 24 py2rust samples match python3; all cargo tests pass. Hints are discarded and parameters are treated as integers.

## 2026-12-03 py2rust: inheritance
日本語: 単一継承を、親のメソッドを子に書き写して対応(上書き・多段も可、p25.py)。全25サンプルが python3 と一致、cargo test 全件成功。未対応: super()、多重継承、親型としての受け渡し。
English: single inheritance is handled by copying parent methods into the child (overrides and multi-level work; p25.py). All 25 samples match python3; all cargo tests pass. Not yet: super(), multiple inheritance, passing a child as the parent type.

## 2026-12-03 py2rust: float params
日本語: `x: float` の注釈がある引数を f64 にする(関数・メソッド、呼び出し側の整数リテラルは小数化、p26.py)。全26サンプルが python3 と一致、cargo test 全件成功。未対応: float 引数へ整数変数を渡す形、str 引数、コンストラクター(クラスのフィールド)の float。
English: parameters annotated `x: float` become f64 (functions and methods; integer literals at call sites become floats; p26.py). All 26 samples match python3; all cargo tests pass. Not yet: passing integer variables to float params, str params, float constructor fields.

## 2026-12-03 py2rust: int to float param
日本語: float 引数へ整数変数を渡す形に対応(`as f64` を付ける)。26サンプルが python3 と一致、cargo test 全件成功。未対応: float 引数へ整数の式を渡す形。
English: integer variables passed to float parameters are now cast with `as f64`. All 26 samples match python3; all cargo tests pass. Not yet: integer expressions passed to float parameters.

## 2026-12-03 py2rust: str params
日本語: `s: str` の引数を String にし、文字列を返す関数・メソッドと、その結果の代入に対応(p27.py)。全27サンプルが python3 と一致、cargo test 全件成功。未対応: 文字列の比較や長さなどの操作、str のクラスフィールドへの代入経路の確認。
English: `s: str` parameters become String; string-returning functions/methods and assigning their results work (p27.py). All 27 samples match python3; all cargo tests pass. Not yet: string operations such as comparison or length, and str class fields from parameters.

## 2026-12-03 c2rust: 書式が変数の printf / printf with non-literal format
日本語: `printf(c ? "a" : "b", x)` と、一度だけ代入される `char *fmt = ".."` を使う printf を変換できるようにしました。gcc と出力一致、cargo test 全件成功。書き換えられる書式や配列要素の書式は未対応。
English: c2rust now converts `printf(c ? "a" : "b", x)` and printf with a `char *fmt = ".."` that is never reassigned. Output matches gcc and all tests pass. Reassigned or array-element formats are still unsupported.

## 2026-12-03 py2rust: 文字列の len・比較・str フィールド / str len, compare, fields
日本語: str の len(文字数)と比較、str を持つクラスのフィールド、bool を返す関数の print(True/False)に対応。28サンプルすべて python3 と一致、cargo test 全件成功。文字列の添字・スライス・メソッドは未確認。
English: py2rust handles len (character count) and comparison of str, str class fields, and printing bool-returning calls as True/False. All 28 samples match python3 and all tests pass. String indexing, slicing and methods are unverified.

## 2026-12-03 py2rust: 文字列の添字・スライス・メソッド / str index, slice, methods
日本語: s[i]・s[-1]・s[a:b]、upper/lower/strip/replace/find/startswith/endswith、for ch in 文字列 に対応(位置は文字単位)。29サンプルすべて python3 と一致、cargo test 全件成功。split/join、ステップ付きスライス、メソッドの連結は未対応。
English: py2rust handles s[i], s[-1], s[a:b], upper/lower/strip/replace/find/startswith/endswith and for ch in a string (character positions). All 29 samples match python3 and all tests pass. split/join, step slices and method chains are not supported yet.

## 2026-12-03 py2rust: split・join・逆順 / split, join, reverse
日本語: split(区切りあり/なし)、join、s[::-1]、リストの負の定数添字に対応。30サンプルすべて python3 と一致、cargo test 全件成功。その他のステップ指定、メソッドの連結、変数の区切り文字は未対応。
English: py2rust handles split (with and without a separator), join, s[::-1] and negative constant list indexes. All 30 samples match python3 and all tests pass. Other steps, method chains and variable separators are not supported yet.

## 2026-12-03 py2rust: メソッドの連結と変数の区切り文字 / method chains, variable separators
日本語: s.strip().upper() などの連結、split(sep)・sep.join(parts) の変数区切りに対応。31サンプルすべて python3 と一致、cargo test 全件成功。title/count/isdigit などは未対応。
English: py2rust handles chains such as s.strip().upper() and variable separators in split(sep) and sep.join(parts). All 31 samples match python3 and all tests pass. title, count, isdigit and others are not supported yet.

## 2026-12-03 py2rust: count・isdigit・isalpha・title・in
日本語: 文字列の count / isdigit / isalpha / title、部分文字列の in / not in、int(str) に対応。32サンプルすべて python3 と一致、cargo test 全件成功。Unicode の特殊な文字の判定差は未確認。
English: py2rust handles str count, isdigit, isalpha, title, substring in / not in and int(str). All 32 samples match python3 and all tests pass. Differences for unusual Unicode characters are unverified.

## 2026-12-03 py2rust: Unicode の isdigit / isalpha
日本語: 分数(½)やローマ数字(Ⅻ)で python3 と判定が違っていたのを直しました。全角数字・日本語・アクセント付き文字を含む33サンプルが一致、cargo test 全件成功。確認していない文字では差が残る可能性があります。
English: Fixed a difference from python3 for fractions (½) and Roman numerals (Ⅻ). All 33 samples, including fullwidth digits, Japanese and accented text, match and all tests pass. Characters not checked may still differ.

## 2026-12-03 py2rust: isdigit / isalpha を全文字で一致 / exact for all code points
日本語: 前の近似では全文字の比較で isdigit 964字・isalpha 1458字の差がありました。python3(Unicode 15.0.0)の表から判定を生成し、全コードポイントで一致を確認。表は使うときだけ出力します。33サンプル一致、cargo test 全件成功。upper/lower/title の全文字一致は未確認。
English: The earlier approximation differed on 964 (isdigit) and 1458 (isalpha) code points. Both are now generated from python3 tables (Unicode 15.0.0) and match on every code point; tables are emitted only when used. 33 samples match and all tests pass. upper/lower/title are not verified for all characters.

## 2026-12-03 py2rust title
日本語: `str.title()` を Python と同じ規則(大小文字の有無・タイトルケース・語末シグマ)にした。全文字の比較で差は 8 文字(upper も 8 文字、lower は 0)。差の文字は Rust の Unicode が Python(15.0.0)より新しいためと推定(未確認)。34 本すべて一致、cargo test 成功。
English: `str.title()` now follows Python rules (cased characters, titlecase, final sigma). Over all code points 8 differ (upper: 8, lower: 0), presumably because Rust has newer Unicode data than Python 15.0.0 (unverified). All 34 samples match; cargo test passes.

## 2026-12-03 py2rust title sigma
日本語: 前回未確認だった語末シグマを確認し、アポストロフィなど「大小文字の判定で無視する文字」を挟む場合の不一致を直した(p35 で Python と一致)。35 本の一括確認は次の実行まで p1〜p34 の 34 本が一致。
English: Checked the previously unverified final-sigma case and fixed the mismatch when case-ignorable characters (e.g. apostrophe) intervene (p35 matches Python). The batch run covered p1-p34: all 34 match.

## 2026-12-03 c2rust reassigned format
日本語: 文字列リテラルだけを代入し直す書式変数の `printf(fmt, ...)` に対応(番号の int と if の分岐へ置き換え)。refmt.c で gcc と出力一致、cargo test 成功。配列要素・三項式の代入などは未対応。
English: `printf(fmt, ...)` now works when `fmt` is reassigned only to string literals (replaced by an int tag and if branches). refmt.c matches gcc output; cargo test passes. Array elements and ternary assignments are not supported.

## 2026-12-03 c2rust table and ternary formats
日本語: 書式が文字列の配列の要素 `printf(tbl[i], ...)`(添字は変数か数値)、三項式の代入 `fmt = c ? "a" : "b";` に対応。tblfmt.c で gcc と出力一致、cargo test 成功。書き換えられる配列や、添字が式のものは未対応。
English: Added `printf(tbl[i], ...)` with a string-literal table (index a variable or number) and `fmt = c ? "a" : "b";`. tblfmt.c matches gcc output; cargo test passes. Mutated tables and expression indexes are not supported.

## 2026-12-03 c2rust table index expressions
日本語: 書式の配列の添字に、副作用の無い式(例 `rows[(j + 1) % 3]`)を使えるようにした。tblfmt.c で gcc と出力一致、cargo test 成功。`++`・関数呼び出し・入れ子の添字は未対応。
English: Side-effect-free expression indexes into format tables (e.g. `rows[(j + 1) % 3]`) now work. tblfmt.c matches gcc output; cargo test passes. `++`, function calls and nested indexing are not supported.

## 2026-12-03 py2rust floor division
日本語: 小数の式の中の `//` が通常の割り算になる誤りを直した(床への切り捨て)。float 注釈の引数に整数の式を渡す形も確認(p36)。37 本すべて一致、cargo test 成功。未対応: float 引数へ `abs(n) // 2` のように整数関数を含む式を渡す形。
English: Fixed `//` inside float expressions turning into plain division (now floors). Integer expressions passed to float-annotated parameters checked (p36). All 37 samples match; cargo test passes. Not supported: passing expressions with integer functions, e.g. `abs(n) // 2`, to float parameters.

## 2026-12-03 py2rust abs in float context
日本語: 小数の式の中の `abs()` が整数版になる誤りを直し、`abs(n) // 2` を float の引数へ渡せるようにした(前項の未対応を解消、p38)。38 本すべて一致、cargo test 成功。
English: Fixed `abs()` using the integer version inside float expressions; `abs(n) // 2` can now be passed to float parameters (resolves the previous limitation, p38). All 38 samples match; cargo test passes.

## 2026-12-03 py2rust floor mod
日本語: 割る数が負のときの `//` と `%` が Python と違う結果になる誤りを直した(以前は `7 % -3` が 1、正しくは -2)。`//=` `%=`、小数の `%`、引数3つ以上の max/min も対応(p39)。39 本すべて一致、cargo test 成功。
English: Fixed wrong results for `//` and `%` with a negative divisor (e.g. `7 % -3` gave 1 instead of -2). `//=`, `%=`, float `%`, and max/min with 3+ arguments also work (p39). All 39 samples match; cargo test passes.

## 2026-12-03 c2rust unsigned check
日本語: 負の数の割り算と余りは gcc と一致することを確認。一方、unsigned の折り返し(例 `3u - 5u`)は再現されず値が違うことを実測した。直せてはいないので、unsigned を含む入力はレポートに警告を出すようにした。未対応: unsigned の折り返し。cargo test 成功。
English: Signed negative division and remainder match gcc. However, unsigned wraparound (e.g. `3u - 5u`) is NOT reproduced (measured: different output). Not fixed yet; inputs using unsigned now get a warning in the report. Open: unsigned wraparound. cargo test passes.

## 2026-12-03 c2rust unsigned 32bit wrap
日本語: 32ビットの `unsigned` 変数への代入(`=` `-=` `++` `<<=` など、1行の文)で C の折り返しを再現するようにした。uwrap.c(ハッシュ計算を含む)で gcc と出力一致、cargo test 成功。未対応: 式の途中の値(`printf("%u", u - v)`)、`unsigned long`、配列・構造体・引数、同じ行に複数の文。
English: Assignments to 32-bit `unsigned` variables (`=`, `-=`, `++`, `<<=`, etc., one statement per line) now wrap like C. uwrap.c (incl. a hash loop) matches gcc; cargo test passes. Not covered: intermediate expression values (`printf("%u", u - v)`), `unsigned long`, arrays/structs/params, multiple statements per line.

## 2026-12-03 c2rust: unsigned printf
日本語: `printf` の `%u` に渡す式(例 `p - q`)を32ビットで折り返すようにし、`%08u` の `u` が消える不具合を直した。gcc と出力一致、テスト成功。未対応: 引数に括弧や文字列がある呼び出し、unsigned long、配列・構造体・引数、1行に複数の文。
English: Expressions passed to `%u` in `printf` (e.g. `p - q`) now wrap at 32 bits, and the bug dropping `u` from `%08u` is fixed. Output matches gcc; tests pass. Not yet: calls with parentheses or strings in arguments, unsigned long, arrays/structs/params, several statements per line.

## 2026-12-03 c2rust: unsigned declarations
日本語: `unsigned a = 1, b;`、`unsigned int` の宣言、1行の複数文(括弧・文字列の無い行)でも32ビットの折り返しを再現するようにした。gcc と出力一致、テスト成功。未対応: unsigned long、配列・構造体・引数、括弧や文字列を含む printf 引数。
English: 32-bit wraparound now also applies to `unsigned a = 1, b;`, `unsigned int` declarations and several statements on one line (lines without parentheses or strings). Output matches gcc; tests pass. Not yet: unsigned long, arrays/structs/params, printf arguments containing parentheses or strings.

## 2026-12-03 c2rust: unsigned printf with parentheses
日本語: `%u` の引数に括弧や関数呼び出しがあっても(括弧2段まで)32ビットで折り返すようにした。gcc と出力一致、テスト成功。未対応: 引数に文字列がある呼び出し、unsigned long、配列・構造体・引数。
English: `%u` arguments with parentheses or function calls (up to two levels) now wrap at 32 bits. Output matches gcc; tests pass. Not yet: calls with string arguments, unsigned long, arrays/structs/params.

## 2026-12-03 py2rust: more str methods
日本語: `isupper`・`islower`・`rfind`・`lstrip`・`rstrip`・`zfill`・`文字列 * 整数` に対応。Python と出力一致(40/40 サンプル)、テスト成功。未対応: `swapcase`、`s[0] * 3` のような式への掛け算、`print` 内の三項演算子。
English: Added `isupper`, `islower`, `rfind`, `lstrip`, `rstrip`, `zfill` and `str * int`. Output matches Python (40/40 samples); tests pass. Not yet: `swapcase`, repeating an expression like `s[0] * 3`, ternaries inside `print`.

## 2026-12-03 py2rust: ternary in print
日本語: `print("a" if 条件 else "b")`(両方が文字列リテラル)に対応。Python と出力一致(41/41 サンプル)、テスト成功。未対応: 文字列以外の分岐や変数の分岐を持つ三項演算子、`swapcase`、`s[0] * 3`。
English: Added `print("a" if cond else "b")` when both branches are string literals. Output matches Python (41/41 samples); tests pass. Not yet: ternaries with non-string or variable branches, `swapcase`, `s[0] * 3`.

## 2026-12-03 py2rust: ternary variables, repeat
日本語: `print` の三項演算子で分岐が文字列変数でも変換し、数値の三項演算子も確認した。`s[0] * 3`・`s[1:3] * 2` に対応。Python と出力一致(42/42 サンプル)、テスト成功。未対応: `swapcase`、代入文の中の文字列の三項演算子は未確認。
English: String-variable branches in `print` ternaries now convert, numeric ternaries were checked, and `s[0] * 3` / `s[1:3] * 2` work. Output matches Python (42/42 samples); tests pass. Not yet: `swapcase`; string ternaries in assignments are unchecked.

## 2026-12-03 py2rust: assignment ternary, swapcase
日本語: 代入文の文字列の三項演算子(`u = "a" if c else "b"`、分岐が文字列変数も可)と `swapcase` に対応。Python と出力一致(新サンプル p43)、既存 42 件も一致。未対応: 分岐に式(連結やメソッド)を書く三項演算子、タイトルケース文字の `swapcase` は Python と異なる可能性(未確認)。
English: String ternaries in assignments (`u = "a" if c else "b"`, str-variable branches too) and `swapcase` now convert. Output matches Python (new sample p43; the existing 42 also match). Not yet: ternaries with expressions as branches; `swapcase` on titlecase characters may differ from Python (unchecked).

## 2026-12-03 py2rust: swapcase check
日本語: `swapcase` を全コードポイントで Python と照合。語末のシグマ(Σ→ς)の違いを直した。残る差は151文字で、どれも Python 側は変化させない文字(Unicode の版の差と推定、未確認)。43/43 サンプル一致、テスト成功。
English: Compared `swapcase` with Python over all code points and fixed the Greek final sigma (Σ→ς). 151 differences remain, all on characters Python leaves unchanged (presumably the Unicode version gap, unverified). 43/43 samples match; tests pass.

## 2026-12-03 py2rust: isupper/islower check
日本語: `isupper`・`islower` を全コードポイントで Python と照合した。差は273件で、Python で割り当て済みの文字は U+0295 の1件だけ(Unicode の版の差と推定、未確認)。コード変更なし。
English: Compared `isupper`/`islower` with Python over all code points: 273 differences, only one (U+0295) on a character assigned in Python (presumably the Unicode version gap, unverified). No code change.

## 2026-12-03 py2rust: strip whitespace
日本語: `strip`・`lstrip`・`rstrip` が Python と同じく U+001C〜U+001F も取り除くようにした。新サンプル p44 を含め 44 件が Python と一致、テスト成功。引数なしの `split` などの同じ違いは未確認。
English: `strip`/`lstrip`/`rstrip` now also remove U+001C..U+001F as Python does. All 44 samples including p44 match Python; tests pass. The same difference in no-argument `split` etc. is unchecked.

## 2026-12-03 安全と低メンテナンスの強化(第1弾) / Security and low-maintenance hardening, step 1

**日本語**
- GitHub(`aon-co-jp`): 脆弱性通知(Dependabot alerts)を154リポジトリで有効化(失敗0)。公開153リポジトリで秘密の検出と push 時の阻止を有効化(失敗0)。自動修正PRは有効化していません。
- pl2pl の生成物: 依存の `"*"` をやめて版の系列を固定(axum 0.8・tower-http 0.7・poem 3・serde_json 1・tokio 1・sqlx 0.9)。tokio は必要な機能だけ。axum・Poem は本文64KiBまで、Go はタイムアウトを設定。Rust の生成物に `dependabot.yml` を追加。
- pl2pl 本体: `dependabot.yml` と毎日の `cargo audit`(GitHub Actions)を追加。手元の `cargo audit` で指摘なし。
- 実測: `cargo test` 成功。C を橋渡しした axum・Poem(db=sqlite)をリリースビルドし、呼び出し成功・100KBの本文は413・静的ファイル200。
- 未確認・未了: Go と RPoem の生成物の今回のビルド、新しい Actions の実行結果、全リポジトリの Rust 化 / RPoem・RPoRea への移行、既に出ている脆弱性通知の修正。生成物の `sqlx` は追加しただけでコードからは未使用。画面の Bootstrap は CDN の `@5` のまま。

**English**
- GitHub (`aon-co-jp`): Dependabot alerts enabled on 154 repositories (0 failures); secret scanning and push protection on 153 public repositories (0 failures). Automatic fix PRs were not enabled.
- pl2pl output: replaced `"*"` dependencies with fixed release lines (axum 0.8, tower-http 0.7, poem 3, serde_json 1, tokio 1, sqlx 0.9), only the needed tokio features, a 64 KiB body limit for axum and Poem, timeouts for Go, and `dependabot.yml` for Rust output.
- pl2pl itself: added `dependabot.yml` and a daily `cargo audit` workflow; a local `cargo audit` reported nothing.
- Measured: `cargo test` passes; axum and Poem apps bridging a C program (db=sqlite) build in release, answer the call, return 413 for a 100 KB body and 200 for static files.
- Unverified / open: building the Go and RPoem output this time, results of the new workflow, moving all repositories to Rust or RPoem/RPoRea, fixing the existing alerts. `sqlx` in the output is declared but unused; the page still loads Bootstrap `@5` from a CDN.

## 2026-12-03 Go・RPoem 生成物の確認 / Go and RPoem output checked

**日本語**: Go の生成物は本文64KiB超に 400 ではなく 413 を返すよう修正。Go 1.22 で `go vet`・ビルドし、呼び出し成功と 413 を確認。`--backend rpoem` の生成物もリリースビルドが通りました(`RPOEM_DIR` に RPoem の場所を指定)。`cargo test` 103件成功。

**English**: Go output now returns 413 (was 400) for bodies over 64 KiB. With Go 1.22 it passes `go vet`, builds, answers the call and returns 413. `--backend rpoem` output also builds in release mode (point `RPOEM_DIR` at RPoem). `cargo test`: 103 passed.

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

## 2026-12-03 RPoem・RPoRea の生成物の不具合を修正 / Fixed generated RPoem and RPoRea apps

**日本語**
- 画面が配信されなかった(`/` が400)ので、`web/` をバイナリに埋め込んで配るようにした。
- 大きすぎる本文を拒否していなかったので、64KiB の上限を追加した。
- COBOL からの経路で `Cargo.toml` の `[lib]` が重複してビルドできなかったのを直した。
- WSL で確認: C の橋渡し(rpoem・rporea)と COBOL(rpoem)をビルドして呼び出し成功、画面200、超過は413(分割送信は429)。Go の生成物もビルドして呼び出し・413・画面200。試験103件成功。
- 注意: Linux の COBOL→RPoem は環境変数 `RPOEM_DIR` が必要(COBOL_to の既定が `F:/RPoem`)。生成物は RPoem などを隣のフォルダーに置く前提。整形(`rustfmt`)は未確認。

**English**
- The web page was not served (`/` returned 400); `web/` is now embedded in the binary and served.
- Oversized bodies were accepted; added a 64 KiB limit.
- The COBOL path produced a duplicate `[lib]` in `Cargo.toml` and could not build; fixed.
- Verified on WSL: the C bridge (rpoem, rporea) and COBOL (rpoem) build and answer calls, the page returns 200, oversized bodies get 413 (chunked ones 429). The Go output also builds, answers, returns 413 and serves the page. 103 tests pass.
- Note: COBOL to RPoem on Linux needs `RPOEM_DIR` (COBOL_to defaults to `F:/RPoem`). The output expects RPoem and siblings next to it. `rustfmt` cleanliness is unverified.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾と pl2pl の POLICY を読み、変換系(RFastAPI+RMojo、RPoem、RPoRea、2RPoRea、Reaxt、言語間変換)を優先して、生成物を実際にビルド・実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。残り: 生成物の整形、COBOL_to の `F:/RPoem` 既定、rfastapi・fastapi の出力確認、脆弱性通知(後回し)。 / Continuing: read the end of `F:\runo\PORTING.md` and pl2pl's POLICY, prioritize the converters, verifying outputs by building and running them, until 2026-12-03 21:00 without asking. Open: formatting of outputs, COBOL_to's `F:/RPoem` default, checking rfastapi/fastapi output, dependency alerts (lower priority).

## 2026-12-03 fastapi・rfastapi の生成物を修正 / Fixed generated FastAPI and RFastAPI apps

**日本語**
- rfastapi の COBOL 出力は依存に `fastapi` が入らず、main.py の import が失敗する状態だった。依存を固定した版の系列(fastapi・uvicorn)にし、RFastAPI は入っていれば高速化に使う形にした。
- 本文の上限 64KiB(分割送信も 413)、不正な入力は 400、無い名前は 404、`nosniff`、自動の API 画面は無効。main.py は読めるテンプレートファイルにした。
- WSL で C と COBOL の両方 × fastapi・rfastapi を起動して上記の応答を確認。試験104件成功。
- 未確認: RFastAPI の拡張が入った状態での高速化そのもの。DB 付き(sqlalchemy)の生成物の実行。

**English**
- The COBOL output for rfastapi did not list `fastapi`, so main.py could not import. Dependencies now use pinned release lines, and RFastAPI is used for acceleration only when installed.
- 64 KiB body limit (413, chunked included), 400 for bad input, 404 for unknown names, `nosniff`, API docs pages disabled. main.py is now a readable template file.
- Verified on WSL by running C and COBOL outputs for both fastapi and rfastapi. 104 tests pass.
- Unverified: the acceleration itself with the RFastAPI extension installed, and running outputs with a database.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、変換系(rust-axum・Poem の整形、2RPoRea、Reaxt、言語間変換、COBOL_to の `F:/RPoem` 既定)を生成物を実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md` and keep verifying converter outputs (rust-axum/Poem formatting, 2RPoRea, Reaxt, cross-language conversion, COBOL_to's `F:/RPoem` default) until 2026-12-03 21:00 without asking.

## 2026-12-03 生成した Rust の整形と RPoem の既定の場所 / Formatting generated Rust and the RPoem default path

**日本語**
- `pl2pl web` が出力した Rust を `rustfmt` で整えるようにした(無い場合は知らせるだけ)。
- COBOL_to の RPoem の既定の場所を `F:/RPoem` から `../RPoem` に変えた(環境変数 `RPOEM_DIR` は従来どおり)。以前の記録の「既定 `F:/RPoem`」はこの変更で古くなりました。Windows で `F:\RPoem` の隣でない場所に出力する場合は `RPOEM_DIR` を指定してください。
- 確認(WSL): C と COBOL × rust-axum・rust-poem・rpoem の6通りで、整形の差分なし、ビルド・起動・呼び出し成功、画面200。試験は pl2pl 104件、COBOL_to 26件成功。
- 未確認: fortran・cpp の出力の整形後の実行、Windows 上の生成。

**English**
- `pl2pl web` now formats the generated Rust with `rustfmt` (it only reports when rustfmt is unavailable).
- COBOL_to's default RPoem location changed from `F:/RPoem` to `../RPoem` (`RPOEM_DIR` works as before). Earlier notes saying the default is `F:/RPoem` are outdated. On Windows, set `RPOEM_DIR` if the output is not next to RPoem.
- Verified on WSL: C and COBOL with rust-axum, rust-poem and rpoem (six combinations) have no formatting diff, build, start, answer calls and serve the page (200). pl2pl 104 tests and COBOL_to 26 tests pass.
- Unverified: running Fortran and C++ outputs after formatting, and generation on Windows.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、変換系(Fortran・C++ の出力、DB 付きの出力、2RPoRea、Reaxt、言語間変換)を生成物を実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md` and keep verifying converter outputs (Fortran and C++, outputs with a database, 2RPoRea, Reaxt, cross-language conversion) until 2026-12-03 21:00 without asking.

## 2026-12-03 生成する Rust サーバーをテンプレート化し安全側に / Safer, template-based generated Rust servers

**日本語**
- 生成する axum・Poem のサーバーと橋渡しの `lib.rs` を `src/templates/` の読めるファイルにした。
- 橋渡しで呼ぶプログラムは30秒で停止し、出力は1MiBまで。無い名前は404。使っていない `sqlx` は依存に入れず、コメント行にした。
- 確認(WSL): 試験104件成功。C と COBOL × rust-axum・rust-poem・rpoem の6通りで、呼び出し200・無い名前404・100KBの本文413・`nosniff`。時間切れは rust-axum で約32秒を実測(他の2つは時間切れの実測なし)。
- 制限: 時間切れの応答は 200 と `{"output":"error: timed out"}`。DB に接続するコードは生成しない。Windows 上の生成は未確認。

**English**
- The generated axum and Poem servers and the bridge `lib.rs` are now readable files under `src/templates/`.
- Bridged programs are stopped after 30 s and output is capped at 1 MiB; unknown names return 404; the unused `sqlx` dependency is now a commented line.
- Verified on WSL: 104 tests pass. C and COBOL with rust-axum, rust-poem and rpoem: call 200, unknown name 404, 100 KB body 413, `nosniff`. The timeout was measured on rust-axum (about 32 s), not on the other two.
- Limits: a timeout answers 200 with `{"output":"error: timed out"}`; no database code is generated; generation on Windows is unverified.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、変換系(2RPoRea、Reaxt、言語間変換、RMojo/Mojo、Windows 上の生成、時間切れの応答コード)を実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md` and keep verifying the converters (2RPoRea, Reaxt, cross-language conversion, RMojo/Mojo, generation on Windows, the timeout status code) until 2026-12-03 21:00 without asking.

## 2026-12-03 生成サーバーの時間切れを 504 に / Generated servers answer 504 on timeout

**日本語**
- axum・Poem・RPoem の生成サーバーは、呼び出しが30秒を超えると 504(`deadline_exceeded`)を返す。直前の記録の「時間切れは200」はこれで古くなりました。
- 確認(WSL): 100秒眠る C を3つのサーバーで呼び、いずれも504(約32秒)。C と COBOL の6通りで200・404・413も再確認。
- 制限: 変換した COBOL はプロセス内で動くため、504 を返した後も処理は止まりません。C などの橋渡しは子プロセスを止めます。

**English**
- Generated axum, Poem and RPoem servers now answer 504 (`deadline_exceeded`) when a call exceeds 30 s. The earlier note about a 200 response is outdated.
- Verified on WSL: a C program sleeping 100 s gave 504 on all three servers (about 32 s). 200, 404 and 413 were rechecked for C and COBOL (six combinations).
- Limit: converted COBOL runs in-process, so it keeps running after the 504. Bridged programs are killed.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、変換系(2RPoRea、Reaxt、言語間変換、RMojo/Mojo、Windows 上の生成、Go と FastAPI の橋渡しの時間制限)を実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md` and keep verifying the converters (2RPoRea, Reaxt, cross-language conversion, RMojo/Mojo, generation on Windows, timeouts in the Go and FastAPI bridges) until 2026-12-03 21:00 without asking.

## 2026-12-03 Go・FastAPI の橋渡しに時間制限と出力上限 / Timeouts and output caps in Go and FastAPI bridges

**日本語**
- Go と FastAPI/RFastAPI の生成物も、30秒超は 504(`deadline_exceeded`)、プログラムの出力は約1MiBまで。Go の生成物は gofmt の指摘なし。
- 確認(WSL): C の橋渡し×go/fastapi/rfastapi で 200・404・413・504・出力上限、COBOL×fastapi で 200・404・413。`cargo test` 104件成功。
- 見つかった不足(次に直す): `--backend rporea` の出力は RPoem 版と同じで RPoRea/Reaxt を使っていない。rpoem/rporea の `--frontend none` はビルドに失敗する。`rust-wasm` の画面は WASM ではなく素の HTML+JS。

**English**
- Go and FastAPI/RFastAPI outputs now answer 504 (`deadline_exceeded`) after 30 s and cap program output at about 1 MiB. The Go output is gofmt-clean.
- Verified on WSL: C bridge with go/fastapi/rfastapi (200, 404, 413, 504, capped output) and COBOL with fastapi (200, 404, 413). 104 tests pass.
- Gaps found (next): `--backend rporea` output equals the RPoem one and uses neither RPoRea nor Reaxt; `--frontend none` fails to build for rpoem/rporea; the `rust-wasm` page is plain HTML+JS, not WASM.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、pl2pl の本物の RPoRea(+Reaxt)出力と `--frontend none` の修正を、生成物を実行して確かめながら 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md`, then build a real RPoRea (+Reaxt) output in pl2pl and fix `--frontend none`, verifying by running the outputs, until 2026-12-03 21:00.

## 2026-12-03 本物の RPoRea 出力と「画面なし」の修正 / A real RPoRea output and a fix for no-frontend builds

**日本語**
- pl2pl の `--backend rporea` が、Reaxt の App(画面は SSR でプログラム一覧、呼び出しは Connect 形式)を RPoRea で起動するコードを出すようになった(以前は RPoem 版と同じだった)。64KiB 上限、30秒で 504、`application/json` 以外は 400、待ち受けは 127.0.0.1。依存の場所は `RPOREA_DIR`(既定 `../RPoRea`、隣に Reaxt と RPoem が必要)。
- `--frontend none` の rpoem/rporea がビルドできない不具合を修正。
- Reaxt は 504 のエラーコードを `deadline_exceeded` にした(試験61件成功)。
- 確認(WSL): C・C++・Fortran・COBOL・混在×rporea(画面あり/なし)と C×rpoem(なし)でビルド・整形・200・404・413、混在で 504。
- 未了: `rust-wasm` の画面は WASM ではなく素の JavaScript。2RPoRea の出力の再試験。

**English**
- pl2pl `--backend rporea` now emits a Reaxt App (SSR page listing programs, Connect-style call) served by RPoRea; before, it was identical to the RPoem output. 64 KiB limit, 504 after 30 s, 400 for non-JSON content types, binds to 127.0.0.1. Dependency location: `RPOREA_DIR` (default `../RPoRea`, with Reaxt and RPoem beside it).
- Fixed rpoem/rporea builds failing with `--frontend none`.
- Reaxt now maps 504 to the `deadline_exceeded` code (61 tests pass).
- Verified on WSL: C, C++, Fortran, COBOL and mixed with rporea (with and without a page) and C with rpoem (no page): build, formatting, 200, 404, 413; 504 on mixed.
- Open: the `rust-wasm` page is plain JavaScript, not WASM; 2RPoRea outputs need retesting.

**再開メッセージ / Resume message**: 前の続きです。`F:\runo\PORTING.md` の末尾を読み、2RPoRea の Reaxt 出力の実行確認と rust-wasm 画面の WASM 化を 2026-12-03 21:00 まで確認なしで進めてください。 / Continuing: read the end of `F:\runo\PORTING.md`, then verify 2RPoRea's Reaxt output by running it and work on a real WASM page, until 2026-12-03 21:00.

## 2026-12-03 言語 × backend の総当たり試験 / Language x backend matrix test

**日本語**
- pl2pl に `scripts/matrix.sh` を追加。C・C++・Fortran・COBOL の小さな見本を各 backend で生成し、ビルド・起動して、呼び出し200・無い名前404・画面200・100KBの本文413を確認する。使い方はファイル先頭。
- 結果(WSL Ubuntu-24.04): 28通りのうち27通りが成功。rust-axum・rust-poem・rpoem・rporea・fastapi・rfastapi は4言語すべて、go は C・C++・Fortran。
- 未対応: COBOL × go(pl2pl が理由を表示して終了する)。
- 確認していないこと: 引数や入力のあるプログラム、複数言語の混在、DB 付き、RFastAPI の拡張を入れた状態の高速化。

**English**
- Added `scripts/matrix.sh` to pl2pl: it generates small C, C++, Fortran and COBOL samples for each backend, builds and starts them, and checks call 200, unknown name 404, page 200 and a 100 KB body 413. Usage is at the top of the file.
- Result (WSL Ubuntu-24.04): 27 of 28 combinations pass. rust-axum, rust-poem, rpoem, rporea, fastapi and rfastapi pass for all four languages; go passes for C, C++ and Fortran.
- Not supported: COBOL with go (pl2pl exits and says why).
- Not checked: programs with arguments or input, mixed-language projects, database outputs, and the speed-up with the RFastAPI extension installed.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL × go への対応と、引数・混在プロジェクトの総当たり試験です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-03 24:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: COBOL with go, then matrix tests with arguments and mixed projects. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-03 24:00.

## 2026-12-03 Go・PHP・Python の単体プログラムを全 backend から呼べるように / Go, PHP and Python programs callable from every backend

**日本語**
- `pl2pl web` の橋渡しに、Go(`main` を持つファイル)と、Web フレームワークを使わない Python・PHP のスクリプトを追加。書き換えずに実行します。Rust への変換ではありません。
- 安全の修正: `build.sh` に埋め込むファイル名を引用し、記号を含むファイル名がシェルに解釈されないようにした。同じ名前(hello.c と hello.py など)は言語名を付けて区別。
- 実測(WSL): C・COBOL・Go・Python × rust-axum・rust-poem・rpoem・rporea の16通り、C++・Fortran・Go・Python × fastapi・rfastapi・go の12通りで、呼び出し200・無い名前404・画面200・大きい本文413。pl2pl の単体試験101件、2RPoRea(Reaxt 出力)の試験136件が成功。
- 未確認・未対応: PHP は手元の試験環境に PHP が無く、実行の確認をしていない。COBOL × go は未対応。橋渡しは引数や入力を渡さない。Go は1ファイルのプログラムだけ。Web サーバー型の Go は対象外。

**English**
- The `pl2pl web` bridge now also takes Go programs (files with `main`) and Python or PHP scripts that use no web framework. They run unchanged; this is not a conversion to Rust.
- Security fix: file names written into `build.sh` are now quoted so the shell cannot interpret them. Duplicate names (hello.c and hello.py) get the language as a suffix.
- Verified on WSL: C, COBOL, Go and Python with rust-axum, rust-poem, rpoem and rporea (16 combinations), and C++, Fortran, Go and Python with fastapi, rfastapi and go (12): call 200, unknown name 404, page 200, large body 413. 101 pl2pl unit tests and 136 2RPoRea (Reaxt output) tests pass.
- Unverified / unsupported: PHP was not run because the test environment has no PHP. COBOL with go is still unsupported. The bridge passes no arguments or input. Go programs must be a single file; Go web servers are excluded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL × go、PHP の実行確認(試験環境に php-cli が必要)、引数・入力・混在プロジェクトの試験です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 02:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: COBOL with go, running the PHP bridge (needs php-cli in the test environment), and tests with arguments, input and mixed projects. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 02:00.

## 2026-12-03 COBOL × go に対応 / COBOL with the go backend

**日本語**
- `pl2pl web <dir> --backend go` が COBOL に対応。COBOL_to で Rust に変換し、小さな実行ファイルにして Go の入口から呼ぶ。`sh build.sh` のあと `go run .`。実行には cargo と go の両方が必要。
- 実測(WSL): COBOL × go と C × go が呼び出し200・無い名前404・画面200・大きい本文413。rust-axum も再確認。pl2pl の単体試験102件成功。直前までの記録の「COBOL × go は未対応」はこれで解消。
- 未対応・未確認: Java と Web フレームワークの変換結果の go 出力は未対応。PHP の実行は未確認(試験環境に PHP なし)。ファイル入出力や SQL を使う COBOL の go 出力は未確認。

**English**
- `pl2pl web <dir> --backend go` now handles COBOL: COBOL_to converts it to Rust, which is built into a small executable and called from the Go entry point. Run `sh build.sh`, then `go run .`. Both cargo and go are required.
- Verified on WSL: COBOL and C with go give call 200, unknown name 404, page 200 and large body 413; rust-axum rechecked. 102 pl2pl unit tests pass. This resolves the earlier "COBOL with go is unsupported".
- Unsupported / unverified: go output for converted Java and web frameworks; running the PHP bridge (no PHP in the test environment); COBOL using file I/O or SQL with go.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は引数・入力を持つプログラム、複数言語の混在、ファイル入出力や SQL を使う COBOL の試験、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 02:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: programs with arguments or input, mixed-language projects, COBOL with file I/O or SQL, and running the PHP bridge (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 02:00.

## 2026-12-03 COBOL の NOT AT END を修正と混在プロジェクト試験 / COBOL NOT AT END fix and mixed-project test

**日本語**
- 不具合を修正(COBOL_to): `AT END MOVE "Y" TO E NOT AT END DISPLAY REC` の `NOT AT END` を直前の `MOVE` が転記先として読み、読み込んだ行が表示されず末尾に余分な表示が出ていた。`NOT` は予約語なので、対象や転記先の区切りにした。試験27件成功。見本20本の rust-poem 向け出力は修正前と同じ。
- 実測(WSL): ファイル出力と読み込みをする COBOL が go・rust-axum・rpoem で `ALPHA`、`BETA` の2行を返す。同じフォルダーの C・Go・Python は legacy アプリとして別に生成され、3 backend とも呼び出し成功。
- 制限と未確認: cobol アプリと legacy アプリは同じ 127.0.0.1:8080 を使うので同時には起動できない。本物の COBOL 処理系(GnuCOBOL)との出力比較、SQL を使う COBOL の go 出力、引数・入力、PHP の実行は未確認。

**English**
- Fixed a bug in COBOL_to: in `AT END MOVE "Y" TO E NOT AT END DISPLAY REC`, the preceding `MOVE` read `NOT AT END` as targets, so records were not displayed and one extra line appeared at the end. `NOT` is reserved, so it now ends operand and target lists. 27 tests pass; rust-poem output for the 20 samples is unchanged.
- Verified on WSL: a COBOL program that writes and reads a file returns `ALPHA` and `BETA` with go, rust-axum and rpoem. C, Go and Python in the same folder are generated as a separate legacy app and answer on all three backends.
- Limits and unverified: the cobol and legacy apps both use 127.0.0.1:8080, so they cannot run at the same time. No comparison with a real COBOL compiler (GnuCOBOL); COBOL using SQL with go, arguments or input, and running PHP are unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`COBOL_to`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は引数・入力を持つプログラム、SQL を使う COBOL の go 出力、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: programs with arguments or input, COBOL using SQL with go, and running the PHP bridge (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-03 C・Rust から Go への変換を追加 / Added C and Rust to Go conversion

**日本語**
- 追加: `pl2pl c2go` と `pl2pl rust2go`。単純な C / Rust(変数・for・while・if・関数・出力)を Go にする。`gofmt` があれば整える。
- 実測(WSL): C の見本2本と Rust の見本1本で、元と変換後の標準出力が一致。pl2pl の単体試験104件と言語間変換の通し試験が成功。
- 直した点: Go は定数の計算を高精度で行うため `0.1 + 0.2` の表示が元と違った。小数の定数が複数ある式は `float64` に固定した。
- 制限: 配列・ポインタ・構造体・break などは未対応(TODO とレポート)。int と小数の混在は Go のビルドエラーになる。
- 相互変換の現状(C・COBOL・Go・PHP・Python): ソース同士の変換は、C→Go(今回)、Python→Rust など一部だけ。Go・PHP・Python を元にした C・Go・COBOL への変換はない。組み合わせの全部には対応していない。Web 生成の橋渡し(元のプログラムをそのまま呼ぶ)は5言語とも rust-axum・rust-poem・rpoem などで利用できる(PHP の実行は未確認)。

**English**
- Added `pl2pl c2go` and `pl2pl rust2go` for simple C and Rust (variables, for, while, if, functions, printing). Output is formatted with `gofmt` when available.
- Verified on WSL: for two C samples and one Rust sample the original and converted stdout match. 104 pl2pl unit tests and the cross-language end-to-end test pass.
- Fixed: Go evaluates constant arithmetic at high precision, so `0.1 + 0.2` printed differently; expressions with several float constants are pinned to `float64`.
- Limits: arrays, pointers, structs, break and so on are unsupported (TODO plus report). Mixing int and float fails the Go build.
- Cross-conversion status (C, COBOL, Go, PHP, Python): source-to-source covers only some pairs such as C to Go (new) and Python to Rust. There is no conversion from Go, PHP or Python to C, Go or COBOL, so not every pair is supported. The web bridge, which calls the original program unchanged, works for all five languages (running PHP is unverified).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は c2py(C→Python)などの未対応の組み合わせ、break/continue と配列の対応、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: missing pairs such as c2py (C to Python), break/continue and arrays, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-03 言語間変換に break / continue、OS 向けビルド確認 / break and continue in converters; per-OS build check

**日本語**
- 追加: `c2go`・`rust2go`・`rust2c`・`rust2f`・`c2f` で `break` / `continue` を変換する(Fortran では `exit` / `cycle`)。C の1行形式 `if (c) break;` も読む。ラベル付きは未対応。
- 実測(WSL): ループを抜ける C と Rust の見本で、gcc / rustc と変換後(C・Fortran・Go)の出力が一致。pl2pl の単体試験104件と通し試験が成功。Windows でも `cargo test` が成功。
- OS・CPU 向けの `cargo check`: Windows x86_64(Windows 上)、Linux x86_64 と Linux s390x(ビッグエンディアン、WSL 上)は成功。wasm32 は getrandom の設定がなく失敗。Windows から macOS・Linux・Android 向けは、`ring` の C クロスコンパイラがこの PC に無いため確認できない。確認はビルド検査だけで、s390x などでの実行は未確認。

**English**
- Added `break` / `continue` to `c2go`, `rust2go`, `rust2c`, `rust2f` and `c2f` (`exit` / `cycle` in Fortran), including the C one-line form `if (c) break;`. Labelled jumps are unsupported.
- Verified on WSL: for C and Rust samples with early loop exits, gcc / rustc output matches the converted C, Fortran and Go. 104 pl2pl unit tests and the end-to-end tests pass; `cargo test` also passes on Windows.
- `cargo check` per OS/CPU: Windows x86_64 (on Windows), Linux x86_64 and Linux s390x (big-endian, on WSL) succeed. wasm32 fails (getrandom needs configuration). macOS, Linux and Android targets from Windows could not be checked because no C cross compiler for `ring` is installed. These are build checks only; nothing was run on s390x or other hardware.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は配列の変換対応、c2py(C→Python)などの未対応の組み合わせ、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: array conversion, missing pairs such as c2py (C to Python), and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-03 C・Rust から Python への変換を追加 / Added C and Rust to Python conversion

**日本語**
- 追加: `pl2pl c2py` と `pl2pl rust2py`。単純な C / Rust(変数・for・while・if・関数・出力・break / continue)を Python 3 にする。整数の割り算と余りは C / Rust と同じ0方向の切り捨てになる補助関数を使う。
- 対応外(ライブラリ関数、配列、ポインタ、構造体など)は、実行時に `NotImplementedError` で止まり、レポートにも残る。
- 実測(WSL): C の見本4本と Rust の見本2本で、gcc / rustc と変換後の Python の標準出力が一致。pl2pl の単体試験108件と通し試験が成功。Windows でも `cargo test` が成功。
- 制限: 32/64ビット整数の桁あふれは再現しない。`for` の上限は開始時に1回だけ計算するため、本体で上限の変数を変えるプログラムは結果が変わる。

**English**
- Added `pl2pl c2py` and `pl2pl rust2py` for simple C and Rust (variables, for, while, if, functions, printing, break / continue) to Python 3. Integer division and remainder use helpers that truncate toward zero like C and Rust.
- Unsupported constructs (library calls, arrays, pointers, structs and so on) stop with `NotImplementedError` at run time and are listed in the report.
- Verified on WSL: for four C samples and two Rust samples, gcc / rustc stdout matches the converted Python. 108 pl2pl unit tests and the end-to-end tests pass; `cargo test` also passes on Windows.
- Limits: 32/64-bit integer overflow is not reproduced. A `for` bound is evaluated once at loop start, so programs that change the bound variable inside the loop behave differently.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は配列の変換対応、for の上限を本体で変える場合の検出、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: array conversion, detecting loops that change their own bound, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-03 for の上限を本体で変えるループを検出 / Detect loops that change their own bound

**日本語**
- C の `for` は上限を毎回評価し、Rust の範囲は最初の1回だけ評価する。本体で上限や増分の変数を変えるループを、評価の仕方が違う言語へ変換する場合(`c2py`・`c2f`・`rust2c`・`rust2go`)は、ループの前に TODO を入れてレポートに残す。`c2py` では実行時に `NotImplementedError` で止まる。
- `c2f`・`rust2c`・`rust2go` の TODO はコメントなので、レポートを見て `while` に直す必要がある。
- 検出するのはループ本体の代入だけで、関数やポインタ経由の変更は検出しない。
- 試験: WSL で単体109件と通し試験が成功。Windows でも `cargo test` が成功。

**English**
- C re-evaluates a `for` bound on every iteration; a Rust range evaluates it once. When a loop body changes a bound or step variable and the target evaluates differently (`c2py`, `c2f`, `rust2c`, `rust2go`), a TODO is placed before the loop and reported. In `c2py` it raises `NotImplementedError` at run time.
- In `c2f`, `rust2c` and `rust2go` the TODO is only a comment, so check the report and rewrite as `while`.
- Only assignments in the loop body are detected, not changes made through functions or pointers.
- Tests: 109 unit tests and the end-to-end tests pass on WSL; `cargo test` passes on Windows.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は配列の変換対応と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: array conversion and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の1次元配列を Python・Go へ変換 / C one-dimensional arrays to Python and Go

**日本語**
- `c2py` と `c2go` が、固定長の1次元配列(`int a[6] = {..};`、`double w[] = {..};`、`a[i] = x`、`a[i] += x`)を変換する。足りない初期値は C と同じく0。
- `c2f`・`rust2c`・`rust2f`・`c2cpp` は配列に未対応で、TODO とレポートに残す。
- 実測(WSL): 配列の見本で gcc と、変換後の Python・Go の標準出力が一致。単体110件と通し試験が成功。
- 制限: 多次元・長さが定数でない配列・配列を引数に渡す関数は未対応。範囲外の添字は C と結果が違う(Python の負の添字は末尾を指し、Go は停止する)。`a[i]++` は未対応(TODO)。

**English**
- `c2py` and `c2go` now convert fixed-size one-dimensional arrays (`int a[6] = {..};`, `double w[] = {..};`, `a[i] = x`, `a[i] += x`). Missing initialisers are zero, as in C.
- `c2f`, `rust2c`, `rust2f` and `c2cpp` do not support arrays and report a TODO.
- Verified on WSL: for the array sample, gcc output matches the converted Python and Go. 110 unit tests and the end-to-end tests pass.
- Limits: no multi-dimensional arrays, non-constant lengths or array parameters. Out-of-range indexes behave differently from C (a negative index counts from the end in Python; Go panics). `a[i]++` is unsupported (TODO).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `a[i]++`、配列を引数に渡す関数、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `a[i]++`, array parameters, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 配列要素の ++ / -- / ++ and -- on array elements

**日本語**
- C の `a[i]++`、`--a[i]` のような1文を変換する(直前の記録の「`a[i]++` は未対応」はこれで解消)。
- 添字の中に `++` がある式(`a[i++]`)は変換せず、TODO にする。
- 実測(WSL): 配列の見本で gcc と、Python・Go の出力が一致。単体110件と通し試験が成功。

**English**
- One-statement forms such as `a[i]++` and `--a[i]` are now converted, resolving the earlier "`a[i]++` is unsupported".
- An index containing `++` (`a[i++]`) is not converted and stays a TODO.
- Verified on WSL: gcc output matches Python and Go for the array sample. 110 unit tests and the end-to-end tests pass.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は配列を引数に渡す関数と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: array parameters and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 配列を引数に渡す関数 / Array parameters

**日本語**
- `c2py` と `c2go` が、1次元配列を引数に取る関数(`void fill(int a[], int n)`)を変換する。呼び出し先で書き換えた内容は、C と同じく呼び出し元にも反映される。
- Go では配列をスライスにして渡す。
- 実測(WSL): 見本で gcc と Python・Go の出力が一致。単体110件と通し試験が成功。
- 制限: 多次元の配列、ポインタ(`int *a`)の引数は未対応。`c2f` の配列引数は未対応(レポートに出す)。

**English**
- `c2py` and `c2go` now convert functions taking one-dimensional arrays (`void fill(int a[], int n)`). As in C, writes inside the callee are visible to the caller.
- Go output passes slices.
- Verified on WSL: gcc output matches Python and Go for the sample. 110 unit tests and the end-to-end tests pass.
- Limits: multi-dimensional arrays and pointer parameters (`int *a`) are unsupported. `c2f` does not support array parameters (reported).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は多次元配列と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: multi-dimensional arrays and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の2次元配列を Python・Go へ変換 / C two-dimensional arrays to Python and Go

**日本語**
- `c2py` と `c2go` が、固定長の2次元配列(`int g[3][4] = {{1, 2}, {3}};`、`g[i][j] += x`、`g[i][j]++`)を変換する。足りない初期値は C と同じく0。
- 実測: 見本 c6.c で gcc と、変換後の Python・Go の標準出力が一致(WSL)。単体110件と通し試験が WSL と Windows で成功。
- 制限: 初期値は行ごとに波括弧で書く形だけ。3次元以上、2次元配列の引数は未対応。`c2f`・`rust2c`・`rust2f`・`c2cpp` は TODO とレポート。

**English**
- `c2py` and `c2go` now convert fixed-size two-dimensional arrays (`int g[3][4] = {{1, 2}, {3}};`, `g[i][j] += x`, `g[i][j]++`). Missing initialisers are zero, as in C.
- Verified: for the sample c6.c, gcc output matches the converted Python and Go (WSL). 110 unit tests and the end-to-end tests pass on WSL and Windows.
- Limits: initialisers must be braced per row; three or more dimensions and 2-D array parameters are unsupported. `c2f`, `rust2c`, `rust2f` and `c2cpp` report a TODO.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は引数・標準入力を持つプログラムの試験と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: tests for programs with arguments or stdin, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の標準入力(scanf)を Python・Go へ変換 / C scanf to Python and Go

**日本語**
- `c2py` と `c2go` が、数値を読む `scanf`(`%d` `%ld` `%lld` `%lf`、`&変数` の形)を変換する。
- 実測(WSL): 標準入力を読む見本を、空・途中で切れる入力を含む4通りで実行し、gcc と Python・Go の出力が一致。試験 `tests/stdin_e2e.rs` を追加。単体110件と通し試験が成功。Windows は gcc が無いため標準入力の通し試験は飛ばす(単体と他の試験は成功)。
- 制限: 文字列・文字・配列要素への読み込み、`scanf` の戻り値を使う書き方は未対応。数値でない入力では C と結果が違うことがある(`%d` に `3.5` など)。`c2f`・`rust2c`・`c2cpp` は TODO とレポート。int と double を混ぜた式は Go でビルドエラーになる(`(double)x` が必要)。

**English**
- `c2py` and `c2go` now convert numeric `scanf` calls (`%d`, `%ld`, `%lld`, `%lf`, arguments written as `&name`).
- Verified on WSL: a sample reading stdin was run with four inputs, including empty and truncated ones, and gcc, Python and Go output match. Added `tests/stdin_e2e.rs`. 110 unit tests and the end-to-end tests pass. On Windows the stdin test is skipped because gcc is absent.
- Limits: reading strings, characters or array elements, and using the return value of `scanf`, are unsupported. Non-numeric input (such as `3.5` for `%d`) may behave differently from C. `c2f`, `rust2c` and `c2cpp` report a TODO. Mixed int and double expressions fail to build in Go (write `(double)x`).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Go で int と double が混ざる式の型変換、`while (scanf(...) == 1)` の対応、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: Go type conversion for mixed int and double expressions, `while (scanf(...) == 1)`, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 Go 出力の int / double 混在の型変換 / Mixed int and double in Go output

**日本語**
- `c2go`(と `rust2go`)が、int・long・double が混ざる式に C と同じ昇格の型変換を入れる(`src/gotype.rs`)。代入・初期値・関数の引数と戻り値・`+=` なども対象。整数に小数を `+=`・`*=` する場合は小数で計算してから切り捨てる。直前の記録の「Go でビルドエラーになる」はこれで解消。
- 実測(WSL): 混在の見本 c7.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が WSL と Windows で成功(Windows は gcc が無いため gcc 比較の試験は飛ばす)。
- 制限: 型が分からない式(ライブラリ関数、同じ名前を違う型で宣言した変数など)はそのまま出すので、Go のビルドエラーになる。比較の結果を整数に代入する書き方は未対応。整数の桁あふれの違いは確認していない。

**English**
- `c2go` (and `rust2go`) now insert C-style numeric promotions for mixed int, long and double expressions (`src/gotype.rs`): assignments, initialisers, function arguments and return values, and compound assignments. `+=` or `*=` of a double onto an integer is computed in floating point and then truncated. This resolves the Go build failure noted above.
- Verified on WSL: for the mixed sample c7.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass on WSL and Windows (gcc comparisons are skipped on Windows, which has no gcc).
- Limits: expressions of unknown type (library calls, a name declared with different types) are left as written and fail to build in Go. Assigning a comparison result to an integer is unsupported. Integer overflow differences were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `while (scanf(...) == 1)` の対応、比較結果の整数代入、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `while (scanf(...) == 1)`, assigning comparison results to integers, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 while (scanf(...) == N) を Python・Go へ変換 / while (scanf(...) == N) to Python and Go

**日本語**
- `c2py` と `c2go` が、数値を読めている間だけ繰り返す `while (scanf("%d %d", &a, &b) == 2)` を変換する(`N` は読む変数の数と同じ場合だけ)。
- 実測(WSL): 見本 loop.c を入力4通り(空、奇数個、末尾に文字)で実行し、gcc と Python・Go の出力が一致。単体111件と通し試験が WSL で成功。Windows の単体111件も成功(gcc が無いため gcc 比較は飛ばす)。
- 制限: 数値の途中が読めない入力(`%d` に `1.5` など)では C と結果が違う。`!= EOF` の形、他の言語への変換は未対応(実行されないループと TODO、レポートに出す)。

**English**
- `c2py` and `c2go` now convert `while (scanf("%d %d", &a, &b) == 2)` (only when `N` equals the number of variables).
- Verified on WSL: loop.c with four inputs (empty, odd count, trailing text) gives identical output from gcc, Python and Go. 111 unit tests and the end-to-end tests pass on WSL; the 111 unit tests also pass on Windows (gcc comparisons are skipped there).
- Limits: partially numeric input (such as `1.5` for `%d`) behaves differently from C. The `!= EOF` form and other target languages are unsupported (a never-executed loop with a TODO, reported).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は比較結果の整数代入と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: assigning comparison results to integers, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 比較の結果を整数として使う C を Go へ / C comparisons used as integers, to Go

**日本語**
- `c2go`(と `rust2go`)が、比較や `&&` の結果を整数に代入・加算・表示する書き方と、整数をそのまま条件にする書き方(`if (i % 2)`、`while (left)`、`!x`)を変換する。必要な時だけ小さな補助関数 `b2i` を出力する。
- 実測(WSL): 見本 c8.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 制限: 型が分からない式は変換せず、Go のビルドエラーになる。整数の桁あふれの違いは確認していない。

**English**
- `c2go` (and `rust2go`) now convert comparison and `&&` results assigned, added or printed as integers, and integers used directly as conditions (`if (i % 2)`, `while (left)`, `!x`). A small `b2i` helper is emitted only when needed.
- Verified on WSL: for the sample c8.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Limits: expressions of unknown type are left as written and fail to build in Go. Integer overflow differences were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `switch` / `do while` / 三項演算子の変換と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: converting `switch`, `do while` and the ternary operator, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の do while と三項演算子を変換 / C do-while and the ternary operator

**日本語**
- C の `do { .. } while (c);` と、値全体が三項演算子の代入・初期値・`return`(入れ子も可)を変換する。三項演算子は `if / else` になる。
- 実測(WSL): 見本 c9.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 制限(TODO とレポート): do-while 自身の `continue`、式の一部だけの三項演算子、`printf` の引数の三項演算子。条件式の中の三項演算子はレポートに出すだけで書き換えない。1行にまとめた do-while は未対応。`switch` は未対応。

**English**
- C `do { .. } while (c);` and assignments, initialisers and `return` statements whose whole value is a ternary (nested too) are now converted; ternaries become `if / else`.
- Verified on WSL: for the sample c9.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Limits (TODO and report): `continue` belonging to a do-while, a ternary that is only part of an expression, and ternaries in `printf` arguments. Ternaries inside conditions are reported but not rewritten. One-line do-while is unsupported. `switch` is unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `switch` の変換と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: converting `switch`, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の switch を変換 / C switch

**日本語**
- C の `switch` を `if / else if` に変換する。対象は、各 `case` が `break` か `return` で終わる形(中身のない `case` の並び、`default`、波括弧つきの `case`、内側の繰り返しの `break` を含む)。
- 変換できない形はブロック全体を1つの TODO にしてレポートに出す。以前は `switch` の閉じ括弧が `main` の終わりと解釈され、後ろのコードが消えることがあった。
- 実測(WSL): 見本 c10.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 制限: 次の `case` へ処理が落ちる形、`case` 内の `if` の中の `break`、整数以外のラベル(文字・定数名)、複雑な `switch` の式、1行にまとめた `switch` は未対応。

**English**
- C `switch` is now converted to `if / else if` when every `case` ends with `break` or `return` (including empty case lists, `default`, braced cases and `break` in inner loops).
- Unsupported forms become one TODO for the whole block and are reported. Previously the closing brace of a `switch` could be read as the end of `main`, dropping the code after it.
- Verified on WSL: for the sample c10.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Limits: fall-through, `break` inside an `if` within a case, non-integer labels (characters, constant names), complex switch expressions and one-line `switch` are unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `#define` 定数の対応と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `#define` constants, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の #define 定数に対応 / C #define constants

**日本語**
- C の数値の `#define`(整数・小数、負の値、先に定義した定数を使う式)を、使う場所へ書き込んでから変換する。以前は定義を黙って飛ばし、名前だけが残っていた。
- あわせて、負の定数の増分(`i += -2`)を持つ `for` を変換できるようにした。
- 実測(WSL): 見本 c11.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 未対応: 引数つきマクロ、文字列のマクロ、`#undef` や再定義のある名前はレポートに出して置き換えない。`#if` などの条件分岐は解釈しない。

**English**
- Numeric C `#define` constants (integers, decimals, negative values, expressions using earlier constants) are now substituted before conversion. Previously the definitions were silently skipped, leaving bare names.
- `for` loops with a negative constant step (`i += -2`) are now converted.
- Verified on WSL: for the sample c11.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: function-like and string macros, and names that are `#undef`ed or redefined, are reported and not substituted. Conditional directives such as `#if` are not interpreted.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `#if` / `#ifdef` の扱いと PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: handling `#if` / `#ifdef`, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の #ifdef / #if 0 に対応 / C #ifdef and #if 0

**日本語**
- `#ifdef` `#ifndef` `#else` `#endif` `#if 0` `#if 1` `#if defined(X)` `#if !defined(X)` で外れる行を取り除いてから変換する。以前は両方の枝が混ざって出力されていた。
- 実測(WSL): 見本 c12.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 制限: その他の `#if` の式と `#elif` は解釈せず、全部の行を残してレポートに出す。`_` で始まる名前(コンパイラや OS が定義するもの)は未定義とみなしてレポートに出すため、OS ごとの分岐は gcc と結果が違うことがある。`#include` した先の定義と `-D` の指定は見ない。

**English**
- Lines excluded by `#ifdef`, `#ifndef`, `#else`, `#endif`, `#if 0`, `#if 1`, `#if defined(X)` and `#if !defined(X)` are removed before conversion. Previously both branches ended up in the output.
- Verified on WSL: for the sample c12.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Limits: other `#if` expressions and `#elif` are not interpreted; all lines are kept and reported. Names starting with `_` (compiler or OS macros) are treated as undefined and reported, so OS-specific branches may differ from gcc. Definitions from `#include`d files and `-D` options are not considered.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次はポインタ引数と PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: pointer parameters, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C のポインタ引数(配列として使う場合) / C pointer parameters used as arrays

**日本語**
- `c2py` と `c2go` が、`int *a`、`const double *w` のような引数を、添字で使うか別の関数へそのまま渡すだけの場合に配列の引数として変換する。
- 実測(WSL): 見本 c13.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 未対応: `*p = x` のような出力引数、`&x` を渡す呼び出し、ポインタ演算、NULL 判定は TODO にしてレポートに出す。

**English**
- `c2py` and `c2go` now convert parameters such as `int *a` or `const double *w` as array parameters when they are only indexed or passed on unchanged.
- Verified on WSL: for the sample c13.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported (TODO and report): out-parameters such as `*p = x`, calls passing `&x`, pointer arithmetic and NULL checks.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は出力引数(`*p` と `&x`)の対応、pl2pl 本体のコンパイル警告の解消、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: out-parameters (`*p` and `&x`), fixing compiler warnings in pl2pl itself, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の出力引数(*p と &x) / C out-parameters (*p and &x)

**日本語**
- `c2py` と `c2go` が、`*p` で読み書きする出力引数と、`&x` を渡す呼び出しを、長さ1の配列にして変換する。配列の要素を引数にした呼び出し文も変換できるようにした。
- 実測(WSL): 見本 c14.c で gcc と、変換後の Go・Python の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 未対応: ポインタ演算、NULL 判定、`*p++`、`scanf` で読む変数を他の関数へ `&x` で渡す形。

**English**
- `c2py` and `c2go` now convert out-parameters used through `*p`, and calls passing `&x`, by boxing them in one-element arrays. Call statements with array elements as arguments are also converted.
- Verified on WSL: for the sample c14.c, gcc output matches the converted Go and Python. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: pointer arithmetic, NULL checks, `*p++`, and passing `&x` of a variable that is also read by `scanf` to another function.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は pl2pl 本体のコンパイル警告の解消、プログラム引数の試験、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: fixing compiler warnings in pl2pl, testing program arguments, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 pl2pl のコンパイル警告を解消 / Removed compiler warnings in pl2pl

**日本語**
- pl2pl 本体のビルドで出ていた警告7件(未使用の import・変数・関数、不要な代入と mut)を解消した。動作の変更はない。
- 実測: `cargo build --release` で警告なし。単体111件と通し試験が WSL で成功。Windows の単体111件も成功(gcc 比較は飛ばす)。

**English**
- Fixed the seven warnings shown when building pl2pl (unused import, variables and function, a dead assignment and a needless `mut`). No behaviour change.
- Verified: `cargo build --release` is warning-free. 111 unit tests and the end-to-end tests pass on WSL; the unit tests also pass on Windows (gcc comparisons are skipped there).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次はコマンドライン引数を使う C の変換、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: converting C that uses command-line arguments, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C のコマンドライン引数を Python・Go へ / C command-line arguments to Python and Go

**日本語**
- `c2py` と `c2go` が `main(int argc, char *argv[])` の `argc`、`atoi(argv[i])`、`atof(argv[i])` を変換する。
- 実測(WSL): 見本 args.c を4通りの引数で実行し、gcc と、変換後の Python・Go の標準出力が一致(`tests/args_e2e.rs`)。単体111件と通し試験が成功。Windows の単体111件も成功(gcc が無いため引数の比較は飛ばす)。
- 未対応: 文字列としての `argv[i]`(表示や比較)、`strtol` など他の読み方。`c2f`・`c2cpp` などの扱いは変えていない。

**English**
- `c2py` and `c2go` now convert `argc`, `atoi(argv[i])` and `atof(argv[i])` of `main(int argc, char *argv[])`.
- Verified on WSL: args.c run with four argument lists gives identical stdout from gcc, Python and Go (`tests/args_e2e.rs`). 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (the argument comparison is skipped there, no gcc).
- Unsupported: using `argv[i]` as a string (printing, comparing) and other parsers such as `strtol`. `c2f`, `c2cpp` and others are unchanged.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は文字列としての `argv`、COBOL の SQL を使う Go 出力の確認、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `argv` as strings, checking the Go output for COBOL with SQL, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の argv を文字列として表示 / Printing C argv as strings

**日本語**
- `c2py` と `c2go` が `printf("%s", argv[i])` を変換する(直前の記録の「文字列としての `argv[i]` は未対応」のうち、表示は解消)。
- 実測(WSL): 見本 args.c を4通りの引数で実行し、gcc と、変換後の Python・Go の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc が無いため gcc 比較は飛ばす)。
- 未対応・未確認: 文字列の比較(`strcmp`)、`argv[i][j]`、文字列変数への代入。引数の数を超える `argv[i]` は C と結果が違う。

**English**
- `c2py` and `c2go` now convert `printf("%s", argv[i])`, resolving the printing part of the earlier "`argv[i]` as a string is unsupported".
- Verified on WSL: args.c run with four argument lists gives identical stdout from gcc, Python and Go. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported / unverified: string comparison (`strcmp`), `argv[i][j]`, assigning to string variables. An `argv[i]` beyond the argument count behaves differently from C.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `strcmp` による引数の比較、SQL を使う COBOL の Go 出力の確認、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: comparing arguments with `strcmp`, checking the Go output for COBOL with SQL, and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の strcmp による引数の比較 / Comparing C arguments with strcmp

**日本語**
- `c2py` と `c2go` が、引数と文字列定数の `strcmp(..) == 0`、`!= 0`、`!strcmp(..)` を `==` / `!=` に変換する。
- 実測(WSL): 見本 args.c を4通りの引数(`-v` や `x` を含む)で実行し、gcc と、変換後の Python・Go の標準出力が一致。単体111件と通し試験が成功。Windows の単体111件も成功(gcc 比較は飛ばす)。
- 未対応: 大小の比較(`strcmp(..) < 0`)、戻り値を変数に入れる形、文字配列や文字列変数、`strncmp`。

**English**
- `c2py` and `c2go` now convert `strcmp(..) == 0`, `!= 0` and `!strcmp(..)` between arguments and string literals into `==` / `!=`.
- Verified on WSL: args.c run with four argument lists (including `-v` and `x`) gives identical stdout from gcc, Python and Go. 111 unit tests and the end-to-end tests pass; the unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: ordering comparisons (`strcmp(..) < 0`), storing the result in a variable, character arrays or string variables, `strncmp`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は SQL を使う COBOL の Go 出力の確認、文字列変数(`const char *`)の対応、PHP の実行確認(php-cli が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: checking the Go output for COBOL with SQL, string variables (`const char *`), and running PHP (needs php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 SQL を使う COBOL の変換結果を知らせる / Warn about converted COBOL that uses SQL

**日本語**
- 確認(WSL): SQL を使う COBOL の見本 sql1〜7 は go と rust-axum の両方でビルド・起動・呼び出しができるが、DB の実行先が未登録なので SQL 文は失敗する(例: `SQLCODE=-1`)。応答は 200 のまま。
- 追加: `pl2pl web` が、`EXEC SQL` を使うプログラム名と `set_sql_handler` での登録が必要なことを表示する。
- 試験: 単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。警告の表示は sql1 で確認。
- 未対応: 実 DB への接続コードの生成(`--db` を指定しても COBOL の SQL とはつながらない)。

**English**
- Checked on WSL: the SQL samples sql1 to sql7 build, start and answer with both go and rust-axum, but no database handler is registered, so SQL statements fail (for example `SQLCODE=-1`) while the response is still 200.
- Added: `pl2pl web` now names the programs using `EXEC SQL` and says a handler must be registered with `set_sql_handler`.
- Tests: 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there). The warning was checked with sql1.
- Unsupported: generating real database connection code (`--db` does not connect to COBOL SQL).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は C の文字列変数(`const char *`)の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: C string variables (`const char *`), and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の文字列変数を Python・Go へ変換 / C string variables to Python and Go

**日本語**
- `c2py` と `c2go` が、文字列定数か引数で初期化した `char *` 変数を変換する(代入、`printf` の `%s`、`strcmp` の一致・不一致)。
- 実測(WSL): 見本 strvar.c で gcc と、変換後の Python の標準出力が一致(通し試験。go がある環境では Go も比較)。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 対象外(TODO のまま): 添字、ポインタ演算、変数どうしの比較、文字配列(`char s[]`)、関数の引数や戻り値の文字列、`c2f` などほかの出力先。

**English**
- `c2py` and `c2go` now convert `char *` variables initialised with a string literal or a program argument (assignment, `printf` `%s`, equality tests with `strcmp`).
- Verified on WSL: for the sample strvar.c, gcc output matches the converted Python (end-to-end test; Go is compared too where go is installed). 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Still TODO: indexing, pointer arithmetic, comparing two variables, character arrays (`char s[]`), string parameters and return values, and other targets such as `c2f`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は文字列を受け取る関数の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions taking strings, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の文字列を受け取る関数を Python・Go へ変換 / C functions taking strings to Python and Go

**日本語**
- `c2py` と `c2go` が、`const char *` / `char *` の引数を受け取る関数と、文字列定数を引数にした呼び出し文(`show("taro");`)を変換する。
- 実測(WSL): 見本 strfn.c で gcc と、変換後の Python・Go の標準出力が一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 未対応: 文字列の戻り値、添字、ポインタ演算、文字配列(`char s[]`)。`c2f` の文字列引数は未対応としてレポートに出す。

**English**
- `c2py` and `c2go` now convert functions with `const char *` / `char *` parameters, and call statements with string literal arguments (`show("taro");`).
- Verified on WSL: for the sample strfn.c, gcc output matches the converted Python and Go. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: string return values, indexing, pointer arithmetic, character arrays (`char s[]`). `c2f` reports string parameters as unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は文字列を返す関数の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions returning strings, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の文字列を返す関数を Python・Go へ変換 / C functions returning strings to Python and Go

**日本語**
- `c2py` と `c2go` が、`char *` / `const char *` を返す関数と、その戻り値を変数へ入れる・`printf` の `%s` に直接渡す書き方を変換する。
- 実測: 見本 strret.c で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 未対応: `malloc` や `strdup` で作る文字列、添字、ポインタ演算、文字配列(`char s[]`)。`c2f` は文字列の戻り値を未対応としてレポートに出す。

**English**
- `c2py` and `c2go` now convert functions returning `char *` / `const char *`, including storing the result in a variable and passing it directly to `printf` `%s`.
- Verified: for the sample strret.c, gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: strings built with `malloc` or `strdup`, indexing, pointer arithmetic, character arrays (`char s[]`). `c2f` reports string return values as unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は文字配列(`char s[]`)の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: character arrays (`char s[]`), and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の文字配列(char s[])を Python・Go へ変換 / C character arrays to Python and Go

**日本語**
- `c2py` と `c2go` が、文字列定数で初期化し、文字列全体としてだけ使う文字配列(`char name[] = "taro";`)を変換する。
- 実測: 見本 chararr.c で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 未対応: 添字、`strcpy`・`sprintf`・`scanf` などで書き換える配列、`strlen`、初期値のない配列。配列を自作の関数の中で書き換える形は確認していない。

**English**
- `c2py` and `c2go` now convert character arrays that are initialised with a string literal and used only as whole strings (`char name[] = "taro";`).
- Verified: for the sample chararr.c, gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: indexing, arrays modified through `strcpy`, `sprintf`, `scanf` and the like, `strlen`, arrays without an initialiser. Modifying an array inside your own function was not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `strlen` の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strlen`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の strlen を Python・Go へ変換 / C strlen to Python and Go

**日本語**
- `c2py` と `c2go` が、文字列変数・文字列定数・引数の `strlen` を変換する。C と同じくバイト数を返す(日本語1文字は UTF-8 で3)。
- 実測: 見本 strlen.c で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 未対応: 関数呼び出しの結果を直接 `strlen` に渡す形、`c2f` などほかの出力先。UTF-8 以外の引数の文字コードは確認していない。

**English**
- `c2py` and `c2go` now convert `strlen` of string variables, literals and arguments. It returns the byte length as in C (a Japanese character is 3 in UTF-8).
- Verified: for the sample strlen.c, gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: passing a function call result directly to `strlen`, and other targets such as `c2f`. Non-UTF-8 argument encodings were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `strcpy`・`sprintf` の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strcpy` and `sprintf`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の strcpy を Python・Go へ変換 / C strcpy to Python and Go

**日本語**
- `c2py` と `c2go` が、初期値のない文字配列(`char s[64];`)へ `strcpy(s, x);` で書き込む形を文字列の代入にする(`x` は文字列定数・文字列変数・引数)。
- 実測: 見本 strcpy.c で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 注意: C では配列の大きさを超える `strcpy` は壊れるが、変換後は切り詰めも停止もしない。
- 未対応: `sprintf`・`strcat`・`strncpy`、引数で受け取った配列への `strcpy`、添字を使う配列。

**English**
- `c2py` and `c2go` now turn `strcpy(s, x);` into a string assignment for uninitialised character arrays (`char s[64];`), where `x` is a literal, a string variable or a program argument.
- Verified: for the sample strcpy.c, gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Note: an oversized `strcpy` corrupts memory in C; the converted code neither truncates nor stops.
- Unsupported: `sprintf`, `strcat`, `strncpy`, `strcpy` into array parameters, and indexed arrays.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `sprintf`・`strcat` の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `sprintf` and `strcat`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の strcat を Python・Go へ変換 / C strcat to Python and Go

**日本語**
- `c2py` と `c2go` が、`strcpy` と同じ条件の文字配列への `strcat(s, x);` を連結に変換する。
- 実測: 見本 strcpy.c(strcat を追加)で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 注意: C では配列の大きさを超えると壊れるが、変換後は切り詰めも停止もしない。
- 未対応: `sprintf`・`snprintf`・`strncpy`・`strncat`、引数で受け取った配列、添字を使う配列。

**English**
- `c2py` and `c2go` now convert `strcat(s, x);` into concatenation, under the same conditions as `strcpy`.
- Verified: for the sample strcpy.c (now using strcat), gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Note: overflowing the array corrupts memory in C; the converted code neither truncates nor stops.
- Unsupported: `sprintf`, `snprintf`, `strncpy`, `strncat`, array parameters and indexed arrays.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `sprintf`・`snprintf` の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `sprintf` and `snprintf`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の sprintf / snprintf を Python・Go へ変換 / C sprintf and snprintf to Python and Go

**日本語**
- `c2py` と `c2go` が、初期値のないローカルの文字配列への `sprintf`・`snprintf` を変換する。書式は `%s`・`%d`・`%%` だけ。`snprintf` は大きさが正の整数か `sizeof` の場合に、C と同じく大きさ-1 バイトへ切り詰める。
- 実測: 見本 sprintf.c で gcc と、変換後の Python・Go の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 注意: `sprintf`・`strcpy`・`strcat` は配列の大きさを超えても切り詰めない。文字の途中で切れた日本語の表示が C と一致するかは未確認。
- 未対応: `%f`・`%ld`・幅や桁の指定、1行に収まらない呼び出し、戻り値を使う形、引数で受け取った配列、`strncpy`・`strncat`。

**English**
- `c2py` and `c2go` now convert `sprintf` and `snprintf` into uninitialised local character arrays. Only `%s`, `%d` and `%%` are supported. `snprintf` with a positive integer or `sizeof` size truncates to size-1 bytes as in C.
- Verified: for the sample sprintf.c, gcc output matches the converted Python and Go in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Note: `sprintf`, `strcpy` and `strcat` never truncate on overflow. Truncation in the middle of a multi-byte character has not been compared with C.
- Unsupported: `%f`, `%ld`, width or precision, calls spanning several lines, using the return value, array parameters, `strncpy`, `strncat`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `strncpy`・`strncat` の変換と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strncpy` and `strncat`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.

## 2026-12-04 C の strncpy / strncat を Python・Go へ変換 / C strncpy and strncat to Python and Go

**日本語**
- `c2py` と `c2go` が、初期値のないローカルの文字配列への `strncat` と `strncpy` を変換する。`strncat` の長さは正の整数か `sizeof(d)-strlen(d)-1`。`strncpy` は長さが配列より小さい整数か `sizeof(d)-1` で、次の行が同じ位置の `d[n] = '\0';` の場合だけ。
- 実測: 見本 strncpy.c で gcc と変換後の出力が WSL の通し試験で一致。単体112件と通し試験が WSL で成功。Windows の単体112件も成功(gcc 比較は飛ばす)。
- 未対応: 終端の行がない `strncpy`(TODO のまま)、変数の長さ、引数で受け取った配列、添字を使う配列。文字の途中で切れた日本語の表示は未確認。

**English**
- `c2py` and `c2go` now convert `strncat` and `strncpy` into uninitialised local character arrays. `strncat` takes a positive integer or `sizeof(d)-strlen(d)-1`. `strncpy` is converted only when the length is an integer smaller than the array or `sizeof(d)-1` and the next line is `d[n] = '\0';` at that position.
- Verified: for the sample strncpy.c, gcc output matches the converted output in the WSL end-to-end test. 112 unit tests and the end-to-end tests pass on WSL; the 112 unit tests also pass on Windows (gcc comparisons are skipped there).
- Unsupported: `strncpy` without the terminating line (left as TODO), variable lengths, array parameters and indexed arrays. Truncation in the middle of a multi-byte character is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `sprintf` の `%ld`・`%f`・幅指定と、PHP の実行確認(php-cli の導入許可が必要)です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。期限は 2026-12-04 07:00。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%ld`, `%f` and widths in `sprintf`, and running PHP (needs permission to install php-cli). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese. Deadline 2026-12-04 07:00.


## 2026-12-04 C の sprintf の %ld・%f・幅指定を変換 / %ld, %f and widths in C sprintf

**日本語**
- `c2py` と `c2go` の `sprintf`・`snprintf` が、`%ld`・`%lld`・`%f`・`%lf`、フラグ(`-` `+` 空白 `0`)、幅、`%f` と `%s` の桁に対応しました。`%s` の幅と桁は C と同じくバイト数です。
- あわせて、整数の接尾辞(`9000000000LL`)が残って Go がビルドできない不具合を直しました。
- 実測: 見本 `sprintffmt.c` を含む通し試験で、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `*`、`#`、`%x`・`%c`・`%g` など、整数の桁指定(`%.3d`)、1行に収まらない呼び出し、戻り値を使う形、引数で受け取った配列。無限大や非数の表示が C と一致するかは未確認です。
- PHP の橋渡しを実行して確認しました(以前の「未確認」はこれで解消)。手元でビルドしたアプリを、PHP 8.3.31 がある VPS の一時フォルダーで、隔離したネットワーク内で起動し、go・rust-axum・rust-poem・rpoem・rporea の5つとも、呼び出しで PHP の出力(日本語を含む)が返り、無い名前404・画面200・大きい本文413でした。一時ファイルは削除し、何も導入していません。fastapi・rfastapi の PHP は未確認です。
- 気づいた点(未対応): 橋渡し先を起動できない場合も、応答は 200 とエラー文になります。

**English**
- `sprintf` and `snprintf` in `c2py` and `c2go` now support `%ld`, `%lld`, `%f`, `%lf`, the flags `-`, `+`, space and `0`, widths, and precision for `%f` and `%s`. Width and precision of `%s` count bytes, as in C.
- Also fixed: integer suffixes such as `9000000000LL` were left in Go output and broke the build.
- Verified: in the end-to-end test including the sample `sprintffmt.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `*`, `#`, `%x`, `%c`, `%g` and others, integer precision (`%.3d`), multi-line calls, using the return value, array parameters. Whether infinity and NaN print like C is unverified.
- The PHP bridge has now been run (resolving the earlier "unverified"). Apps built locally were started in a temporary folder on the VPS, which has PHP 8.3.31, inside an isolated network: with go, rust-axum, rust-poem, rpoem and rporea the call returned the PHP output (including Japanese), unknown name 404, page 200 and large body 413. Temporary files were removed and nothing was installed. PHP with fastapi and rfastapi is unverified.
- Noticed (not fixed): when the bridged program cannot be started, the response is still 200 with an error message.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、橋渡し先を起動できないときに 200 を返す点の修正、`sprintf` の `%x`・`%c` への対応です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: stop answering 200 when the bridged program cannot start, and `%x` and `%c` in `sprintf`. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 橋渡し先を起動できないときは 500 / 500 when the bridged program cannot start

**日本語**
- これまでは、橋渡し先を起動できなくても 200 とエラー文を返していました。今後は 500(`{"code":"internal"}`)を返し、詳しい理由はサーバーのログにだけ出します。直前の記録の「200 のまま」はこれで解消です。
- 対象: ビルド前(実行ファイルが無い)と、起動用の sh が呼ぶ先(php など)を実行できない場合(終了コード 126・127 で出力なし)。
- 実測(WSL): go・rust-axum・rust-poem・rpoem・rporea・fastapi・rfastapi の7つで、ビルド前500、呼ぶ先なし500、ビルド後200。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: 起動できたプログラムが失敗の終了コードで終わった場合は、これまでどおり 200 です。出力が無く 126・127 で終わるプログラムは 500 になります。

**English**
- Previously the response was 200 with an error message even when the bridged program could not be started. It is now 500 (`{"code":"internal"}`), with details only in the server log. This resolves the earlier "still 200".
- Covered: not built yet (no executable), and the launcher script being unable to run its target such as php (exit code 126 or 127 with no output).
- Verified on WSL for all seven backends (go, rust-axum, rust-poem, rpoem, rporea, fastapi, rfastapi): 500 before building, 500 with a missing target, 200 after building. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Not changed: a program that starts and then exits with a failure code still answers 200. A program that exits 126 or 127 with no output now gets 500.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `sprintf` の `%x`・`%c` への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%x` and `%c` in `sprintf`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の sprintf の %x・%c を変換 / %x and %c in C sprintf

**日本語**
- `c2py` と `c2go` の `sprintf`・`snprintf` が、`%x`・`%X`(`l`・`ll` 付きも)と `%c` に対応しました。`%x` はフラグ `-` `0` と幅、`%c` はフラグ `-` と幅が使えます。負の値は C と同じく 2 の補数の16進になります。
- `%c` の引数は、整数の式か、1文字の定数(`'a'`)です。
- 実測: 見本 `sprintfxc.c` を含む通し試験で、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `*`、`#`、`%g`・`%o`・`%u`、整数の桁指定、`'\n'` などのエスケープを含む文字定数と `'%'` 以外の特殊な定数。`%c` で ASCII 以外のバイトを出す場合の表示は未確認です。

**English**
- `sprintf` and `snprintf` in `c2py` and `c2go` now support `%x`, `%X` (also with `l` and `ll`) and `%c`. `%x` takes the flags `-` and `0` and a width; `%c` takes the flag `-` and a width. Negative values print as two's complement hex, as in C.
- A `%c` argument may be an integer expression or a one-character constant (`'a'`).
- Verified: in the end-to-end test including the sample `sprintfxc.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `*`, `#`, `%g`, `%o`, `%u`, integer precision, character constants with escapes such as `'\n'`. Printing non-ASCII bytes with `%c` is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `sprintf` の `%u`・`%o`・`%g` への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%u`, `%o` and `%g` in `sprintf`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の sprintf の %u・%o・%g・%e を変換 / %u, %o, %g and %e in C sprintf

**日本語**
- `c2py` と `c2go` の `sprintf`・`snprintf` が、`%u`・`%o`(`l`・`ll` 付きも)と `%g`・`%G`・`%e`・`%E` に対応しました。`%u`・`%o` はフラグ `-` `0` と幅、`%g`・`%e` はフラグ・幅・桁が使えます。
- Go の `%g` は桁を指定しないと最短表記になるため、C の既定の6桁を補います。
- 実測: 見本 `sprintfuog.c`(0、1.5、10万、100万、小さい値、負の値、6.02e23)で、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `*`、`#`、`%a`・`%p`、整数の桁指定、`printf` 側の同じ書式(今回は `sprintf`・`snprintf` だけ)。無限大・非数・マイナス0の表示は未確認です。

**English**
- `sprintf` and `snprintf` in `c2py` and `c2go` now support `%u`, `%o` (also with `l` and `ll`) and `%g`, `%G`, `%e`, `%E`. `%u` and `%o` take the flags `-` and `0` and a width; `%g` and `%e` take flags, width and precision.
- Go's `%g` without a precision prints the shortest form, so C's default of 6 digits is added.
- Verified: for the sample `sprintfuog.c` (0, 1.5, 100000, 1000000, small and negative values, 6.02e23), gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `*`, `#`, `%a`, `%p`, integer precision, and these formats in `printf` (only `sprintf` and `snprintf` were changed). Printing infinity, NaN and negative zero is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `printf` 側の `%x`・`%c`・`%u` などの対応確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check `%x`, `%c`, `%u` and others in `printf`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の printf のフラグや %x などを正しく変換 / printf flags, %x and others

**日本語**
- 不具合を修正: `printf("%05d", n)` の `0` や `%.3g` の桁が黙って落ち、C と違う出力になっていました。
- `c2py` と `c2go` の `printf` は、フラグ、`%c`・`%x`・`%X`・`%u`・`%o`・`%e`・`%G`、`%s` の幅と桁、`%g` の桁を、`sprintf` と同じ方法で変換します。
- Fortran など他の出力先は、これらの書式を TODO にしてレポートに出します。
- 実測: 見本 `printffmt.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `*`、`#`、`%a`・`%p`、整数の桁指定。上の書式を含む `printf` で、`%s` の引数が式の場合は TODO になります。

**English**
- Bug fixed: the `0` in `printf("%05d", n)` and the precision in `%.3g` were silently dropped, so output differed from C.
- `c2py` and `c2go` now convert `printf` flags, `%c`, `%x`, `%X`, `%u`, `%o`, `%e`, `%G`, widths and precision on `%s`, and precision on `%g` the same way as `sprintf`.
- Other targets such as Fortran report these formats as TODO.
- Verified: for the sample `printffmt.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `*`, `#`, `%a`, `%p`, integer precision. In a `printf` using the formats above, a `%s` argument that is an expression becomes a TODO.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `putchar` と文字定数の扱いの確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check `putchar` and character constants. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の putchar と文字定数を変換 / C putchar and character constants

**日本語**
- `c2py` と `c2go` が、ASCII の文字定数(`'a'`、`'\n'`、`'\0'` など)を文字コードの整数として扱い、1行の `putchar(x);` を変換します。`sprintf` の `%c` で `','` などを渡す形も扱えます。文字列とコメントの中は変えません。
- 実測: 見本 `charlit.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `char c = 'a';` のような文字型の変数(`int` で宣言すれば変換できます)、ASCII 以外の文字定数、8進・16進のエスケープ、`getchar`、他の文の中の `putchar`。

**English**
- `c2py` and `c2go` now treat ASCII character constants (`'a'`, `'\n'`, `'\0'` and so on) as their integer codes and convert one-line `putchar(x);`. Passing constants such as `','` to `%c` in `sprintf` also works. Strings and comments are left unchanged.
- Verified: for the sample `charlit.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: character-typed variables such as `char c = 'a';` (declaring them as `int` converts), non-ASCII constants, octal and hex escapes, `getchar`, and `putchar` inside another statement.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は文字型の変数(`char c`)への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: character-typed variables (`char c`). Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の char 型の変数を変換 / C char variables

**日本語**
- `c2py` と `c2go` が、1文字の変数(`char c;`、`char c = 'a';`、`signed char`)を変換します。代入・`+=`・`-=`・`*=`・`++`・`--` は、C の符号つき8ビットと同じ回り込み(127 の次は -128)にします。
- 安全のため、ほかの形で書き込む変数、`&c` を使う変数、同じ関数で別の型にも宣言された名前は変換せず TODO のままにします。
- 実測: 見本 `charvar.c`(回り込みを含む)で gcc(x86_64)と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 注意: `char` が符号なしの環境(ARM など)の C とは結果が違います。
- 未対応: `unsigned char`、`char` の引数と戻り値、`char a, b;` のような複数の宣言、繰り返しの変数の回り込み、`getchar`。

**English**
- `c2py` and `c2go` now convert single-character variables (`char c;`, `char c = 'a';`, `signed char`). Assignment, `+=`, `-=`, `*=`, `++` and `--` wrap like a C signed 8-bit value (127 is followed by -128).
- For safety, variables written in any other form, used as `&c`, or declared with another type in the same function are left as TODO.
- Verified: for the sample `charvar.c` (including wrap-around), gcc on x86_64 matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Note: results differ from C on platforms where `char` is unsigned (such as ARM).
- Unsupported: `unsigned char`, `char` parameters and return values, multiple declarators such as `char a, b;`, wrap-around of loop variables, `getchar`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `char` の引数と戻り値への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `char` parameters and return values. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の char の引数と戻り値を変換 / C char parameters and return values

**日本語**
- `c2py` と `c2go` が、`char` の引数と戻り値を、C の符号つき8ビットと同じ回り込みで変換します。関数の `static` は外します。
- gcc との比較で見つけた不具合を修正: 条件の `&& c` をアドレス演算子と取り違え、回り込みが入らないことがありました。回り込みを入れられない `char` の引数は、黙って `int` にせず TODO を残します。
- あわせて、利用者の関数名 `next` などが Python の組み込みと重なって変換できない点を直しました。
- 実測: 見本 `charfn.c` で gcc(x86_64)と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `unsigned char`、`char` の配列引数の添字、`{` が次の行にある関数定義、`char a, b;`。符号なし `char` の環境とは結果が違います。

**English**
- `c2py` and `c2go` now convert `char` parameters and return values with C signed 8-bit wrap-around. `static` on such functions is dropped.
- Bug found by comparing with gcc and fixed: `&& c` in a condition was mistaken for the address-of operator, so wrap-around could be skipped. A `char` parameter that cannot be wrapped now leaves a TODO instead of silently becoming `int`.
- Also fixed: user function names such as `next` clashed with Python built-ins and failed to convert.
- Verified: for the sample `charfn.c`, gcc on x86_64 matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `unsigned char`, indexing `char` array parameters, function definitions with `{` on the next line, `char a, b;`. Results differ on platforms with unsigned `char`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `getchar` を使う入力ループへの対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: input loops using `getchar`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の getchar の入力ループを変換 / C getchar input loops

**日本語**
- `c2py` と `c2go` が、`getchar()` と `EOF` を変換します。`while ((c = getchar()) != EOF) {` の形(`&& c != '!'` のような追加の条件も)に対応します。
- 実測: 見本 `getc.c` を、日本語を含む4通りの入力(空を含む)で実行し、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `scanf` と `getchar` を混ぜるプログラム(変換せず TODO)、`for` や `do while` の条件の中の代入、`fgets`・`gets`・`getc`。Windows 上で生成物を実行したときの改行の扱いは未確認です。

**English**
- `c2py` and `c2go` now convert `getchar()` and `EOF`, including `while ((c = getchar()) != EOF) {` with extra conditions such as `&& c != '!'`.
- Verified: the sample `getc.c` with four inputs (including Japanese text and empty input) gives identical output from gcc and the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: programs mixing `scanf` and `getchar` (left as TODO), assignments inside `for` or `do while` conditions, `fgets`, `gets`, `getc`. Newline handling when running the output on Windows is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `fgets` を使う行の読み込みへの対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: line input with `fgets`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の fgets による行の読み込みを変換 / C line input with fgets

**日本語**
- `c2py` と `c2go` が、`fgets(v, sizeof(v), stdin)` を使う文字配列を変換します。`while` と `if` の条件(`!= NULL` あり・なし)、単独の呼び出し、`v[strcspn(v, "\n")] = '\0';`、`atoi(v)` に対応します。入力の終わりでは、C と同じく中身を変えません。
- 実測: 見本 `fgets.c` を、大きさを超える行・最後の改行なし・空を含む4通りの入力で実行し、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 注意: 初期化していない配列を何も読めないまま表示する場合、C の中身は不定ですが、変換後は空文字列です。
- 未対応: `== NULL` の形、添字を使う配列、`scanf` と混ぜるプログラム、標準入力以外、`fgets` の戻り値を変数に入れる形。

**English**
- `c2py` and `c2go` now convert character arrays read with `fgets(v, sizeof(v), stdin)`: `while` and `if` conditions (with or without `!= NULL`), plain calls, `v[strcspn(v, "\n")] = '\0';` and `atoi(v)`. At end of input the contents stay unchanged, as in C.
- Verified: the sample `fgets.c` with four inputs (over-long lines, no final newline, empty) gives identical output from gcc and the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Note: printing an uninitialised array when nothing was read is undefined in C; the converted code prints an empty string.
- Unsupported: the `== NULL` form, indexed arrays, programs mixing `scanf`, streams other than standard input, and storing the result of `fgets`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `fgets(...) == NULL` の形と `scanf("%s", ...)` への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: the `fgets(...) == NULL` form and `scanf("%s", ...)`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の fgets == NULL と scanf %s を変換 / fgets == NULL and scanf %s

**日本語**
- `c2py` と `c2go` が、`if (fgets(...) == NULL) {` の形と、文字配列へ読む `scanf("%s", v)`(数値との混在、`while (scanf(...) == 1)` も)を変換します。単語は C と同じく ASCII の空白だけで区切り、全角の空白は区切りません。
- 実測: 見本 `fgetsnull.c` と `words.c`(日本語と全角の空白、空の入力を含む)で、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 注意: C では配列より長い単語は壊れますが、変換後は切り詰めも停止もしません。
- 未対応: 幅の指定(`%31s`)、`%c`・`%[` の読み込み、`else if (fgets...)` の形、添字を使う配列、`scanf` と `fgets`・`getchar` を混ぜるプログラム。

**English**
- `c2py` and `c2go` now convert `if (fgets(...) == NULL) {` and `scanf("%s", v)` into character arrays (also mixed with numbers and in `while (scanf(...) == 1)`). Words are split on ASCII white space only, as in C, so a full-width space does not separate them.
- Verified: for the samples `fgetsnull.c` and `words.c` (including Japanese text, full-width spaces and empty input), gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Note: a word longer than the array corrupts memory in C; the converted code neither truncates nor stops.
- Unsupported: widths (`%31s`), reading with `%c` or `%[`, the `else if (fgets...)` form, indexed arrays, and programs mixing `scanf` with `fgets` or `getchar`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は幅の指定がある `scanf("%31s", ...)` と `%c` の読み込みへの対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `scanf("%31s", ...)` with a width, and reading with `%c`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の scanf の %c と幅指定を変換 / scanf %c and widths

**日本語**
- `c2py` と `c2go` が、`scanf("%c", &c)`、`scanf(" %c", &c)`、`scanf("%31s", v)` を変換します(単独の文と `== 1` の `while`・`if`)。幅は C と同じくバイト数で、残りは次の読み込みに残ります。
- 安全のため、プログラム中の `scanf` がすべて1項目の `%c`・`%s` の形のときだけ変換します。
- 不具合を修正: `printf("op=%c", op)` のように文字列の中に `変数名=` があると、書き込みと誤って判定し、`char` の変数が変換されませんでした。
- 実測: 見本 `scanc.c`(幅を超える語、日本語、空の入力を含む)で、gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: 数値の `scanf` と `%c`・幅指定を混ぜるプログラム、1回で複数項目を読む形、`%[`、`!= 1` の条件。

**English**
- `c2py` and `c2go` now convert `scanf("%c", &c)`, `scanf(" %c", &c)` and `scanf("%31s", v)` (plain statements and `while` or `if` with `== 1`). Widths count bytes as in C, and the rest stays for the next read.
- For safety, this applies only when every `scanf` in the program is a single `%c` or `%s` item.
- Bug fixed: text such as `printf("op=%c", op)` was mistaken for a write to the variable, so the `char` variable was not converted.
- Verified: for the sample `scanc.c` (over-width words, Japanese text, empty input), gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: mixing numeric `scanf` with `%c` or widths, several items in one call, `%[`, and `!= 1` conditions.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `struct` を使う C の `c2py`・`c2go` の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check `c2py` and `c2go` on C using `struct`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の関数内の構造体の変数を変換 / C local struct variables

**日本語**
- `c2py` と `c2go` が、数値の項目だけの構造体(`struct T` と `typedef struct`)の関数内の変数を、項目ごとの変数(`p__x`)にして変換します。初期値、項目の読み書き、同じ型どうしの丸ごと代入に対応します。
- あわせて、`L`・`LL` の付いた整数定数を long として扱い、Go で桁あふれのエラーになる点を直しました。
- 実測: 見本 `structs.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: 構造体の引数・戻り値・配列・ポインタ(`p->x`)・入れ子・文字列の項目・グローバル変数・名前指定の初期値(`.x = 1`)。これらは TODO のままです。初期値の無い項目は、C では不定ですが変換後は 0 です。

**English**
- `c2py` and `c2go` now convert local variables of structs with numeric fields only (`struct T` and `typedef struct`) into one variable per field (`p__x`): initialisers, field access and whole assignment between the same type.
- Also fixed: integer constants with `L` or `LL` are now treated as long, which resolves an overflow error in Go.
- Verified: for the sample `structs.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported (left as TODO): struct parameters, return values, arrays, pointers (`p->x`), nesting, string fields, global variables and designated initialisers (`.x = 1`). Fields without an initialiser are undefined in C but 0 in the converted code.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `enum` を使う C の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check C using `enum`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 C の enum を変換 / C enum

**日本語**
- `c2py` と `c2go` が、`enum` と `typedef enum` を変換します。定数は値に、型の名前は `int` にします。値の指定は、整数か「前の定数 ± 整数」に対応します。引数・戻り値・`switch` の `case` でも使えます。
- 実測: 見本 `enums.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 注意: 変換後のコードは定数名ではなく数値になるため、読みやすさは下がります。
- 未対応: ほかの式(シフトや `|`)で値を指定する定数、定数と同じ名前の変数があるプログラム、`enum T { .. } 変数;` の形。

**English**
- `c2py` and `c2go` now convert `enum` and `typedef enum`: constants become their values and the type name becomes `int`. Values may be an integer or "an earlier constant ± an integer". Parameters, return values and `case` labels work too.
- Verified: for the sample `enums.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Note: the converted code shows numbers instead of constant names, which reads worse.
- Unsupported: constants defined with other expressions (shifts, `|`), programs with a variable of the same name as a constant, and the `enum T { .. } name;` form.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は変換後の `enum` の定数名を残す改善です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: keep `enum` constant names in the converted code. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 変換後も enum の定数名を残す / enum constant names are kept

**日本語**
- `c2py` と `c2go` の出力が、`enum` の定数名をそのまま使うようになりました(Python は定数の代入、Go は `const`)。直前の記録の「数値になる」はこれで解消です。
- `case` のラベルと、配列の大きさ・添字に定数1つだけを書いた所は、数値になります。
- 実測: 見本 `enums.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: シフトや `|` で値を指定する定数。定数名が出力先の予約語や関数名と重なる場合は未確認です。

**English**
- `c2py` and `c2go` output now keeps `enum` constant names (assignments in Python, `const` in Go), resolving the earlier "become numbers".
- `case` labels, and array sizes or indexes written as a single constant, are still numbers.
- Verified: for the sample `enums.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: constants defined with shifts or `|`. Names clashing with reserved words or function names in the target are unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次はビット演算で値を指定する `enum` と `#define` への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `enum` and `#define` values given with bit operations. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 ビット演算の定数と、2つの不具合の修正 / Bit-operation constants and two bug fixes

**日本語**
- `c2py` と `c2go` が、ビット演算(`<<` `>>` `|` `&` `^`)や16進で値を指定する `#define` と `enum`、`|=` `&=` `^=` `<<=` `>>=` に対応しました。
- 不具合を修正(1): Go は `&` や `<<` が `+` より強いため、`100 & (MASK + 1)` のような式の結果が C と違っていました。括弧を付け直します。
- 不具合を修正(2): ループの外で宣言した変数を、ループの後で使うと値が C と違っていました(Python は最後の値のまま、Go は別の変数になり元のまま)。
- 実測: 見本 `bits.c`・`loopvar.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 未対応: `~`、32ビットを超える定数、Fortran など他の出力先の同じ2点(今回は Python・Go だけ)。整数の桁あふれは再現しません。

**English**
- `c2py` and `c2go` now support `#define` and `enum` values given with bit operations (`<<` `>>` `|` `&` `^`) or hex, and the operators `|=` `&=` `^=` `<<=` `>>=`.
- Bug fixed (1): Go binds `&` and `<<` tighter than `+`, so expressions such as `100 & (MASK + 1)` gave different results from C. Parentheses are now rebuilt.
- Bug fixed (2): a variable declared outside a loop and used after it had a different value from C (Python kept the last value; Go created a separate variable and left the outer one unchanged).
- Verified: for the samples `bits.c` and `loopvar.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Unsupported: `~`, constants wider than 32 bits, and the same two points in other targets such as Fortran (only Python and Go were changed). Integer overflow is not reproduced.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `~` 演算子と、他の出力先(Rust への変換など)でのループ後の変数の値の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: the `~` operator, and checking loop-variable values after loops in other targets such as Rust. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 ビット反転(~)への対応と、見つかった不具合2件 / The ~ operator, and two bugs found

**日本語**
- `c2py` と `c2go` が `~`(ビット反転)に対応しました。`#define` と `enum` の定数でも使えます。Go では `^` になります。
- 実測: 見本 `bits.c` で gcc と変換後の Python・Go の出力が WSL で一致。試験は WSL と Windows で成功(Windows は gcc 比較を飛ばします)。
- 見つかった不具合(まだ直していません): (1) Rust の整数に対する `!` はビット反転ですが、`rust2py`・`rust2go`・`rust2c` は論理否定にしてしまい、警告なしに結果が変わります。`rust2f` はコンパイルできません。(2) `c2rust` は、ループの外で宣言した変数をループの後で使うと、値が C と違います(見本 `loopvar.c` で確認)。`c2f` と `c2cpp` は一致しました。

**English**
- `c2py` and `c2go` now support `~` (bitwise not), including in `#define` and `enum` constants. In Go it becomes `^`.
- Verified: for the sample `bits.c`, gcc output matches the converted Python and Go on WSL. Tests pass on WSL and Windows (gcc comparisons are skipped on Windows).
- Bugs found (not fixed yet): (1) Rust `!` on an integer is bitwise not, but `rust2py`, `rust2go` and `rust2c` turn it into logical not, silently changing results; `rust2f` output does not compile. (2) With `c2rust`, a variable declared outside a loop and used after it has a different value from C (checked with `loopvar.c`). `c2f` and `c2cpp` matched.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、記録した不具合2件(`c2rust` のループ後の変数、Rust の整数の `!`)を直します。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: fix the two recorded bugs (loop variables after loops in `c2rust`, and Rust integer `!`). Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2rust: ループの後で使う変数の値を修正 / c2rust: loop variable values after loops

**日本語**
- 不具合を修正: `c2rust` は、ループの外で宣言した変数(`for (i = 0; ...)`)を後で使うと、値が C と違っていました。後で値を読むループだけを `while` に開きます。使わないループは今までどおり Rust の `for` になります。
- 実測: 見本 `loopvar.c`・`loopvar_allman.c` で gcc と変換後の Rust の出力が一致。c2rust の通し試験を含む全試験が WSL で成功し、Windows の試験も成功(Windows は gcc 比較を飛ばします)。
- 注意: 「後で読むか」は行の並びで判定する簡易な方法です。外側のループの次の周回で、内側のループより前の行がその変数を読むような形は確認していません。`while` に開けない形(本体に `continue;` と内側のループがある)は TODO の行を出します(この形は実測していません)。
- 未修正: Rust の整数の `!`(`rust2py`・`rust2go`・`rust2c`・`rust2f`)。

**English**
- Bug fixed: with `c2rust`, a variable declared outside a loop (`for (i = 0; ...)`) and used afterwards had a different value from C. Only loops whose variable is read later are now opened into `while`; others still become Rust `for`.
- Verified: for the samples `loopvar.c` and `loopvar_allman.c`, gcc output matches the converted Rust. All tests including the c2rust end-to-end test pass on WSL, and the Windows tests pass (gcc comparisons are skipped on Windows).
- Note: "read later" is decided from line order, a simple method. A case where an outer loop's next iteration reads the variable before the inner loop was not checked. A loop that cannot be opened (with `continue;` and a nested loop) gets a TODO line (this case was not exercised).
- Not fixed yet: Rust integer `!` in `rust2py`, `rust2go`, `rust2c` and `rust2f`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust の整数の `!`(ビット反転)を `rust2py`・`rust2go`・`rust2c`・`rust2f` で正しく変換することです。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert Rust integer `!` (bitwise not) correctly in `rust2py`, `rust2go`, `rust2c` and `rust2f`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 Rust の整数の ! を正しく変換 / Rust integer ! converted correctly

**日本語**
- 不具合を修正: Rust の整数に対する `!` はビット反転です。`rust2py`・`rust2go`・`rust2c`・`rust2f` が型を調べ、整数ならビット反転(`~`・`^`・`not()`)に、`bool` なら論理否定に変換します。
- 型が分からない対象(配列の要素、メソッド呼び出しなど)は論理否定のままにして、レポートに出します。
- 実測: 見本 `rust_bitnot.rs` で rustc と4つの変換後の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未確認: レポートに出る側の見本は試していません。Rust と C・Fortran の演算の優先順位の違い(`a & 1 == 0` など)は次に確認します。

**English**
- Bug fixed: Rust `!` on an integer is bitwise not. `rust2py`, `rust2go`, `rust2c` and `rust2f` now check the type and emit bitwise not (`~`, `^`, `not()`) for integers and logical not for `bool`.
- Operands of unknown type (array elements, method calls and so on) stay logical not and are listed in the report.
- Verified: for the sample `rust_bitnot.rs`, rustc output matches all four converted outputs on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unverified: the report path was not exercised by a sample. Operator precedence differences between Rust and C or Fortran (such as `a & 1 == 0`) are next to check.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、Rust と変換先の言語で演算の優先順位が違うビット演算(`a & 1 == 0` など)の確認と修正です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check and fix bit operations whose precedence differs between Rust and the target languages (such as `a & 1 == 0`). Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 Rust のビット演算の優先順位を修正 / Rust bit-operator precedence fixed

**日本語**
- 不具合を修正: Rust は `& ^ |` が比較より強いのに、C などでは弱いため、`a & 1 == 0` が変換後に別の意味になっていました。比較の隣のビット演算を括弧で囲みます。
- 不具合を修正: `let` の初期値に `&&` やビット演算の `&` があると、参照とみなして未対応(TODO)にしていました。参照の `&` だけを未対応にします。`let x = a << 1;` を `bool` と判定する誤りも直しました。
- `c2f` と `rust2f` は、ビット演算(`& | ^ << >>`)を Fortran に変換できないことをレポートに出すようにしました(出力はコンパイルできません。以前、`c2f` はレポートが空でした)。
- 実測: 見本 `rust_bitprec.rs` で rustc と `rust2py`・`rust2go`・`rust2c` の出力が一致。C の見本では `c2py` と `c2go` が gcc と一致しました。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: Fortran のビット演算、`c2rust` の `if (a & 1 == 0)` と同様の式(TODO とレポート)。

**English**
- Bug fixed: Rust binds `& ^ |` tighter than comparisons while C and others do not, so `a & 1 == 0` changed meaning. Bit operations next to a comparison are now parenthesised.
- Bug fixed: a `let` initialiser containing `&&` or a bitwise `&` was treated as a reference and left as TODO. Only reference `&` is rejected now. `let x = a << 1;` was also wrongly typed as `bool`.
- `c2f` and `rust2f` now report that bit operations (`& | ^ << >>`) are not converted to Fortran (the output does not compile; the `c2f` report used to be empty).
- Verified: for the sample `rust_bitprec.rs`, rustc output matches `rust2py`, `rust2go` and `rust2c`. For a C sample, `c2py` and `c2go` match gcc. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: bit operations in Fortran output, and expressions like `if (a & 1 == 0)` in `c2rust` (TODO and report).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` と `rust2f` のビット演算を Fortran の `iand`・`ior`・`ieor`・`ishft` に変換することです。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert bit operations in `c2f` and `rust2f` to Fortran `iand`, `ior`, `ieor` and `ishft`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 Fortran 出力のビット演算 / Bit operations in Fortran output

**日本語**
- `c2f` と `rust2f` が、ビット演算を `iand`・`ior`・`ieor`・`ishft`・`shifta`(右シフト)・`not` に変換します。16進の定数は10進にします。`if (a & 2)` のような条件は「0 でない」の比較にします。
- 実測: C の見本 `fbits.c` は gcc と、Rust の見本 `rust_bitprec.rs` は rustc と、gfortran で作った出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 比較の結果を整数として表示・計算する書き方(`printf("%d", a == 1)` や `a & 1 == 0`)は、`c2f` の出力がコンパイルできず、レポートにも出ません。`|=` などの複合代入は TODO です。

**English**
- `c2f` and `rust2f` now convert bit operations to `iand`, `ior`, `ieor`, `ishft`, `shifta` (right shift) and `not`. Hex constants become decimal. Conditions such as `if (a & 2)` become a not-equal-to-zero comparison.
- Verified: on WSL, gfortran builds match gcc for the C sample `fbits.c` and rustc for the Rust sample `rust_bitprec.rs`. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: using a comparison result as an integer (`printf("%d", a == 1)` or `a & 1 == 0`) produces `c2f` output that does not compile and is not reported. Compound assignments such as `|=` remain TODO.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` で比較の結果を整数として使う書き方への対応と、`|=` などの複合代入です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: comparison results used as integers in `c2f`, and compound assignments such as `|=`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2f: 比較の結果と整数の混在 / c2f: comparisons used as integers

**日本語**
- `c2f` が、C の「真偽値も整数」という書き方に対応しました。比較の結果を整数として表示・代入・加算する所は `merge(1, 0, ...)` にし、整数を条件に使う所(`if (a)`、`while (i)`、`!a`)は 0 との比較にします。
- 複合代入 `|=` `&=` `^=` `<<=` `>>=` も Fortran に変換します。
- 実測: 見本 `fbool.c` で gcc と gfortran で作った出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未確認: 関数に分かれたプログラムの戻り値や引数に比較を使う形は、見本で試していません。配列、文字列は `c2f` の未対応のままです。

**English**
- `c2f` now handles C's use of truth values as integers: comparison results printed, assigned or added become `merge(1, 0, ...)`, and integers used as conditions (`if (a)`, `while (i)`, `!a`) become comparisons with zero.
- Compound assignments `|=`, `&=`, `^=`, `<<=` and `>>=` are converted to Fortran too.
- Verified: for the sample `fbool.c`, gcc output matches the gfortran build on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unverified: comparisons in function arguments or return values of multi-function programs were not exercised by a sample. Arrays and strings remain unsupported in `c2f`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の関数の引数・戻り値に比較やビット演算を使う形の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check comparisons and bit operations in function arguments and return values with `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 呼び出し文の引数に比較を渡す形を修正 / Comparisons passed to call statements

**日本語**
- 不具合を修正: 戻り値の無い関数の呼び出し文に比較を渡す(`show(s == 6);`)と、`c2go` と `c2f` の出力がコンパイルできませんでした。引数の型をそろえます。
- 実測: 見本 `fnbool.c`(関数の引数・戻り値に比較やビット演算を使う C)で、gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の配列・文字列。

**English**
- Bug fixed: passing a comparison in a call statement to a function with no return value (`show(s == 6);`) produced `c2go` and `c2f` output that did not compile. Argument types are now matched.
- Verified: for the sample `fnbool.c` (comparisons and bit operations in arguments and return values), gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: arrays and strings in `c2f`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の固定長の1次元配列への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: fixed-size one-dimensional arrays in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2f: 固定長の1次元配列 / c2f: fixed-size one-dimensional arrays

**日本語**
- `c2f` が、固定長の1次元配列(`int a[6] = {5, 2};`、`a[i] = x`、`a[i] += x`、`a[a[3]]`)を Fortran の `a(0:5)` に変換します。足りない初期値は C と同じく0です。関数の中の配列にも対応します。
- 実測: 見本 `farray.c` で gcc と `c2f`(gfortran)の出力が WSL で一致。同じ見本は `c2py`・`c2go` でも一致しました。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 見つかった不具合(まだ直していません): `for (j = 0; j + 1 < n; j++)` のように条件がループの変数で始まらない形は、どの変換でも TODO になり、その後の行の対応も崩れます(レポートには出ます)。
- 未対応: 2次元配列、配列を引数に渡す関数、`sizeof` を使う長さの計算(いずれも `c2f`)。

**English**
- `c2f` now converts fixed-size one-dimensional arrays (`int a[6] = {5, 2};`, `a[i] = x`, `a[i] += x`, `a[a[3]]`) to Fortran `a(0:5)`. Missing initialisers are zero, as in C. Arrays inside functions work too.
- Verified: for the sample `farray.c`, gcc output matches the `c2f` (gfortran) build on WSL; `c2py` and `c2go` match on the same sample. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Bug found (not fixed yet): a `for` whose condition does not start with the loop variable, such as `for (j = 0; j + 1 < n; j++)`, becomes a TODO in every converter and the following lines get out of step (it is reported).
- Unsupported in `c2f`: two-dimensional arrays, passing arrays to functions, and lengths computed with `sizeof`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、条件がループの変数で始まらない `for`(`j + 1 < n` など)の変換です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert `for` loops whose condition does not start with the loop variable (such as `j + 1 < n`). Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 一般形の for の変換 / General for loops

**日本語**
- 不具合を修正: `for (j = 0; j + 1 < n; j++)` のように条件がループの変数で始まらない形と、`i != 8` のような条件は TODO になり、後の行の対応も崩れていました。`i < n && a[i] < 6` は上限の式として読まれていました。これらを `while` に開いて変換します(`c2py`・`c2go`・`c2f`)。
- 実測: 見本 `forgeneral.c`(`continue` と、ループ内で宣言した変数を含む)で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 本体に内側の繰り返しと `continue` の両方がある一般形、`if (x) continue;` のような1行形式の `continue` がある一般形(TODO のまま)。波括弧の無い一般形の `for` は確認していません。

**English**
- Bug fixed: loops whose condition does not start with the loop variable (`for (j = 0; j + 1 < n; j++)`) or uses `!=` became TODO and put the following lines out of step; `i < n && a[i] < 6` was read as the upper bound. They are now opened into `while` (`c2py`, `c2go`, `c2f`).
- Verified: for the sample `forgeneral.c` (with `continue` and loop-declared variables), gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (left as TODO): general loops containing both a nested loop and `continue`, or a one-line `if (x) continue;`. General `for` loops without braces were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は波括弧の無い一般形の `for` と、1行形式の `continue` の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check general `for` loops without braces and one-line `continue`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 波括弧の無い for と continue のある一般形 / Braceless for and general loops with continue

**日本語**
- 不具合を修正: 波括弧の無い一般形の `for`、`{` が次の行にある `for`、本体に `if (x) continue;` がある一般形、内側の繰り返しもある `continue` 付きの一般形が TODO になり、`continue` がループの外に出てビルドできない出力になっていました。`c2py`・`c2go`・`c2f` で変換できるようになりました。
- 実測: 見本 `forbare.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応・未確認: 波括弧の無い `while`・`do` を内側に持ち `continue` がある形は TODO のままです。波括弧の無い本体が複数の行にわたる形(入れ子の `for` など)は確認していません。

**English**
- Bug fixed: general `for` loops without braces, with `{` on the next line, with `if (x) continue;` in the body, or with `continue` alongside a nested loop became TODO and produced output with `continue` outside any loop. `c2py`, `c2go` and `c2f` now convert them.
- Verified: for the sample `forbare.c`, gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported / unverified: bodies with a braceless inner `while` or `do` together with `continue` stay TODO. Braceless bodies spanning several lines (such as nested `for`) were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は波括弧の無い入れ子の `for` と `if` の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check braceless nested `for` and `if`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 波括弧を省いた if・else・for・while / Braceless if, else, for and while

**日本語**
- 不具合を修正: 波括弧を省いた `if`・`else`・`for`・`while`(入れ子を含む)は、見出しの行だけが TODO になり、`c2f` と `c2go` の出力では本体が無条件に実行されることがありました(レポートには出ていました)。変換の前に波括弧を補います(`c2py`・`c2go`・`c2f`)。
- 実測: 見本 `braceless.c`(入れ子の `for`、`else if` の連なり、1行の `if (c) x;` と `else`、`{` が次の行の形)で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 注意: 波括弧を補ったファイルでは、レポートの行番号が元のソースとずれます。
- 未確認: 条件が複数の行にわたる書き方、`do 文; while (c);`、波括弧の無い `switch` は試していません。

**English**
- Bug fixed: with braceless `if`, `else`, `for` and `while` (including nesting), only the header line became TODO, so in `c2f` and `c2go` output the body could run unconditionally (it was reported). Braces are now added before conversion (`c2py`, `c2go`, `c2f`).
- Verified: for the sample `braceless.c` (nested `for`, `else if` chains, one-line `if (c) x;` with `else`, `{` on the next line), gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Note: in files where braces were added, report line numbers differ from the original source.
- Unverified: conditions spanning several lines, `do statement; while (c);` and braceless `switch` were not tried.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次はレポートの行番号を元のソースに合わせることと、複数行の条件の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: make report line numbers match the original source, and check multi-line conditions. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 レポートの行番号を元のソースに合わせる(C) / Report line numbers match the C source

**日本語**
- 不具合を修正: `c2py`・`c2go`・`c2f` のレポートの行番号は、波括弧の補いや `for` の展開、関数ごとの分割のせいで元のソースとずれていました。引用した行を元のソースから探し直して番号を付けます。見つからない行は番号を付けません。
- 実測: 追加した単体試験(波括弧の補いと関数の分割があるソースで9行目を指すこと)を含め、全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 注意: 同じ内容の行が複数あると、出てきた順に対応させるので、一部だけが未対応の場合は別の同じ行を指すことがあります。
- 未対応: `rust2*` のレポートの行番号(複数の関数があると関数内の番号になります)。

**English**
- Bug fixed: `c2py`, `c2go` and `c2f` report line numbers were off because of added braces, expanded `for` loops and per-function splitting. The quoted line is now looked up in the original source; if it cannot be found, no number is shown.
- Verified: all tests, including a new unit test (a source with added braces and several functions must point at line 9), pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Note: identical lines are matched in order of appearance, so if only some of them are unsupported a different identical line may be named.
- Unsupported: line numbers in `rust2*` reports (with several functions they are relative to the function).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `rust2*` のレポートの行番号と、複数行の条件の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: line numbers in `rust2*` reports, and multi-line conditions. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 複数行の条件と、rust2* のレポートの行番号 / Multi-line conditions and rust2* report line numbers

**日本語**
- 丸括弧が閉じていない行(複数行にわたる条件、`for` の見出し、`printf` の引数)を1行にまとめてから変換します(`c2py`・`c2go`・`c2f`)。以前は TODO になっていました。
- `rust2py`・`rust2go`・`rust2c`・`rust2f` のレポートの行番号も、元のソースの行に合わせました。
- 実測: 見本 `multicond.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。行番号の単体試験を追加。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 制限: `/* */` のコメントがある行と、20行を超えて閉じない行はまとめません。引用した行を元のソースで見つけられないレポートには行番号が付きません。

**English**
- Lines with unclosed parentheses (multi-line conditions, `for` headers, `printf` arguments) are now joined before conversion (`c2py`, `c2go`, `c2f`). They used to become TODO.
- Report line numbers of `rust2py`, `rust2go`, `rust2c` and `rust2f` now match the original source too.
- Verified: for the sample `multicond.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. A line-number unit test was added. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Limits: lines involving `/* */` comments and statements not closed within 20 lines are not joined. Reports whose quoted line cannot be found in the source have no line number.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `/* */` コメントのある C と `do 文; while (c);` の確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check C with `/* */` comments and `do statement; while (c);`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 ブロックコメントと、波括弧の無い do-while / Block comments and braceless do-while

**日本語**
- 不具合を修正: `/* */` のコメントがある行(宣言や `if` の行末など)が TODO になっていました。行数を変えずにコメントを除いてから変換します(`c2py`・`c2go`・`c2f`)。文字列の中の `/* */` は残します。
- 波括弧の無い `do 文; while (c);` に対応しました。
- 実測: 見本 `comments.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 見つかった不具合(まだ直していません): `s += ++i > 0` のように式の中で `++` を使う行は、`c2go` と `c2f` がそのまま出力してビルドできず、レポートにも出ません。
- 注意: 変換後の出力には元の `/* */` コメントは残りません。

**English**
- Bug fixed: lines with `/* */` comments (declarations, trailing comments on `if` lines and so on) became TODO. Comments are now removed without changing the line count before conversion (`c2py`, `c2go`, `c2f`). `/* */` inside strings is kept.
- Braceless `do statement; while (c);` is now supported.
- Verified: for the sample `comments.c`, gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Bug found (not fixed yet): lines using `++` inside an expression, such as `s += ++i > 0`, are copied unchanged by `c2go` and `c2f`; the output does not build and the line is not reported.
- Note: the original `/* */` comments are not carried into the output.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は式の中の `++`・`--` を TODO にしてレポートに出すことです。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: turn `++` and `--` inside expressions into reported TODOs. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 式の中の ++ / -- をレポートに出す / ++ and -- inside expressions are reported

**日本語**
- 不具合を修正: `s += ++i > 0` のように式の中で `++`・`--` を使う行は変換していないのに、レポートに出ないことがありました。`c2py`・`c2go`・`c2f` で、行番号と式をレポートに出します。
- これは報告だけの修正です。式そのものの変換はしていません。出力はビルドできないか、実行時に止まる状態のままなので、前後の別の文に分けて書き直してください。
- 実測: 追加した単体試験(5行目を1件だけ報告し、文字列の中の `--` は報告しないこと)を含め、全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未確認: `for` の見出しや配列の添字の中の形の報告は、今回の試験では確かめていません(添字の中の `++` は以前から TODO です)。

**English**
- Bug fixed: lines using `++` or `--` inside an expression, such as `s += ++i > 0`, were not converted yet could be missing from the report. `c2py`, `c2go` and `c2f` now report them with the line number and expression.
- This is a reporting fix only; the expression is still not converted. The output does not build or stops at run time, so rewrite it as separate statements.
- Verified: all tests, including a new unit test (exactly one report for line 5, none for `--` inside a string), pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unverified: reporting for these inside `for` headers or array indexes was not checked here (`++` in an index was already a TODO).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は式の中の `++i`・`i++` を、安全に書き換えられる単純な形から変換することです。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert simple, safely rewritable uses of `++i` and `i++` inside expressions. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 式の中の ++ / -- の変換 / Converting ++ and -- inside expressions

**日本語**
- `c2py`・`c2go`・`c2f` が、`a[n++] = 3;`、`s += ++i > 0;`、`s = s + twice(k--);`、`if (++i > 1) {` のような形を、別の文に分けて変換します。
- 書き換えるのは安全な形だけです: その変数がその文に1回だけ現れ、`&&`・`||`・`?:` が無いもの。`if` の条件は前置だけです。
- 実測: 見本 `increments.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応(レポートに出ます): 同じ変数が2回現れる式、`while` の条件、`return x++;`、`if (x++ > 0)`、配列の要素や `*p` への式の中の `++`。
- 注意: 同じ文で呼ぶ関数が、増やす対象の大域変数を読む場合は、順序が変わることがあります。

**English**
- `c2py`, `c2go` and `c2f` now convert forms such as `a[n++] = 3;`, `s += ++i > 0;`, `s = s + twice(k--);` and `if (++i > 1) {` by splitting them into separate statements.
- Only safe forms are rewritten: the variable appears exactly once in the statement and there is no `&&`, `||` or `?:`. In `if` conditions only the prefix form is rewritten.
- Verified: for the sample `increments.c`, gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (reported): expressions using the variable twice, `while` conditions, `return x++;`, `if (x++ > 0)`, and `++` on array elements or `*p` inside expressions.
- Note: if a function called in the same statement reads a global that is being incremented, the order may differ.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `while (i++ < n)` のような `while` の条件の `++` の変換です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert `++` in `while` conditions such as `while (i++ < n)`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 while の条件の ++ / -- / ++ and -- in while conditions

**日本語**
- `c2py`・`c2go`・`c2f` が、`while (i++ < n)`、`while (--j > 3)`、`while (k--)` を変換します。`while (1)` と `break` に開き、後置の形は条件を抜けるときも C と同じく1回増減します。
- 実測: 見本 `whileinc.c`(`continue`・`break`・波括弧の無い本体を含む)で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応(レポートに出ます): 条件に `&&`・`||`・`?:` がある形、同じ変数が2回現れる形、`do ... while (i++ < n);`、`if (x++ > 0)`。

**English**
- `c2py`, `c2go` and `c2f` now convert `while (i++ < n)`, `while (--j > 3)` and `while (k--)`. The loop is opened into `while (1)` with `break`; the postfix form also steps once when the condition fails, as in C.
- Verified: for the sample `whileinc.c` (with `continue`, `break` and a braceless body), gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (reported): conditions with `&&`, `||` or `?:`, the variable used twice, `do ... while (i++ < n);` and `if (x++ > 0)`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `if (x++ > 0)` と `do ... while (i++ < n);` の変換です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert `if (x++ > 0)` and `do ... while (i++ < n);`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 if と do-while の条件の ++ / -- / ++ and -- in if and do-while conditions

**日本語**
- `c2py`・`c2go`・`c2f` が、`if (x++ > 0)`、`if (k--)`、`do { .. } while (i++ < n);`、`do 文; while (--i > 2);` を変換します。後置の形は、条件の結果を `pl_c1` などの変数に取ってから増減します。
- 実測: 見本 `ifinc.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応(レポートに出ます): `else if` の条件、`return x++;`、条件に `&&`・`||`・`?:` がある形、同じ変数が2回現れる形。
- 注意: 変換元に `pl_c1` という名前の変数がある場合は試していません。

**English**
- `c2py`, `c2go` and `c2f` now convert `if (x++ > 0)`, `if (k--)`, `do { .. } while (i++ < n);` and `do statement; while (--i > 2);`. For the postfix form the condition result is saved in a variable such as `pl_c1` before stepping.
- Verified: for the sample `ifinc.c`, gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (reported): `else if` conditions, `return x++;`, conditions with `&&`, `||` or `?:`, and the variable used twice.
- Note: a source variable already named `pl_c1` was not tried.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `return x++;` と、`else if` の条件の `++` の変換です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert `return x++;` and `++` in `else if` conditions. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 else if の条件と return の後置の ++ / -- / ++ and -- in else-if conditions and returns

**日本語**
- `c2py`・`c2go`・`c2f` が、`} else if (k-- > 0) {` のような条件を、中の `if` に開いて変換します。
- `return n++;` は、その関数の中で宣言した自動変数なら、戻った後に値が残らないので増減を省いて変換します。`return --n;` は先に減らしてから返します。
- 実測: 見本 `elseinc.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応(レポートに出ます): 引数や大域変数の `return x++;`、条件に `&&`・`||`・`?:` がある形、同じ変数が2回現れる形、`for` の条件の中の `++`。
- 未確認: `static` の局所変数の `return n++;`(`static` で始まる宣言は省略の対象にしない作りですが、見本では試していません)。

**English**
- `c2py`, `c2go` and `c2f` now convert conditions such as `} else if (k-- > 0) {` by opening them into a nested `if`.
- `return n++;` is converted by dropping the step when `n` is an automatic variable declared in that function, since its value does not survive the return. `return --n;` decrements first.
- Verified: for the sample `elseinc.c`, gcc output matches all three on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (reported): `return x++;` for parameters or globals, conditions with `&&`, `||` or `?:`, the variable used twice, and `++` in a `for` condition.
- Unverified: `return n++;` with a `static` local (declarations starting with `static` are not treated as droppable, but no sample exercised it).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `static` の局所変数の扱いの確認です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check handling of `static` locals. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 符号の続く型変換と、static の確認 / Casts followed by a sign; static locals checked

**日本語**
- 不具合を修正: `(int)-d` のように型変換の直後に符号や `!` が続く式は、`c2go` と `c2f` の出力がビルドできませんでした。`(int)-3.9` のような小数の定数の型変換も、`c2go` でビルドできるようになりました(C と同じく0の方向へ切り捨て)。
- 実測: 見本 `casts.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 確認(未対応): `static` の局所変数は3つの変換とも TODO になり、レポートに行番号つきで出ます。変換には対応していません。
- 未対応: `c2f` の `printf` の `%-4d`・`%04d`・`%+d`(TODO とレポート)。

**English**
- Bug fixed: casts followed directly by a sign or `!`, such as `(int)-d`, produced `c2go` and `c2f` output that did not build. Casting decimal constants such as `(int)-3.9` now builds in `c2go` too (truncated toward zero as in C).
- Verified: for the sample `casts.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Checked (unsupported): `static` locals become TODO in all three converters and are reported with a line number. They are not converted.
- Unsupported: `%-4d`, `%04d` and `%+d` in `c2f` `printf` (TODO and report).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `printf` の `%-4d`・`%04d`・`%+d` への対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: support `%-4d`, `%04d` and `%+d` in `c2f` `printf`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2f の printf のフラグと幅 / printf flags and widths in c2f

**日本語**
- `c2f` が `%-4d`・`%04d`・`%+d`・`% d`(`int` の値)を変換します。幅だけの `%5d` も、値が幅を超えると Fortran では `*****` になっていたため、同じ補助関数 `rs_fmtd` にしました。
- 不具合を修正: `c2f` で `main` 以外の関数の中にある書き換えの要る `printf` は、Python・Go 用の呼び出し(`pl_cat` など)が Fortran に混ざっていました。対応していない指定は TODO とレポートになります。
- 実測: 見本 `fflags.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応・既知の不具合: `%5ld`・`%5lld` は値が幅を超えると `*` になります。戻り値のある関数を文として呼ぶと、`c2f` の出力はビルドできず、レポートにも出ません。

**English**
- `c2f` now converts `%-4d`, `%04d`, `%+d` and `% d` for `int` values. A plain `%5d` printed `*****` in Fortran when the value was wider, so it uses the same helper `rs_fmtd`.
- Bug fixed: in `c2f`, a `printf` needing rewriting inside a function other than `main` leaked Python/Go helper calls (such as `pl_cat`) into the Fortran. Unsupported specifiers are now TODO and reported.
- Verified: for the sample `fflags.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported / known bugs: `%5ld` and `%5lld` still print `*` when the value is wider. Calling a value-returning function as a statement produces `c2f` output that does not build and is not reported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` で戻り値のある関数を文として呼ぶ場合の対応です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: handle value-returning functions called as statements in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2f で戻り値のある関数を文として呼ぶ / Calling value-returning functions in c2f

**日本語**
- 不具合を修正: 戻り値のある関数を文として呼ぶ C(`show(i);`)は、`c2f` の出力がビルドできず、レポートにも出ませんでした。一時変数で受ける `block` にします。
- `printf` の引数で、中で出力する関数を呼ぶ場合も、先に一時変数へ受けてから出力します。1つの `printf` で出力する関数を2回以上呼ぶ式は TODO とレポートになります(C は評価の順が決まっていないため)。
- 実測: 見本 `fcall.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 既知の不具合: `c2f` で `double` の引数に整数(`half(5)`)を渡すと、Fortran の型が合わずビルドできません。`%5ld` の幅あふれも未対応です。

**English**
- Bug fixed: C calling a value-returning function as a statement (`show(i);`) produced `c2f` output that did not build, with nothing reported. The value is now received into a temporary inside a `block`.
- A function that itself prints, called in a `printf` argument, is also evaluated into a temporary before the output. An expression calling printing functions twice or more in one `printf` becomes TODO and is reported (C leaves the order unspecified).
- Verified: for the sample `fcall.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Known bugs: in `c2f`, passing an integer to a `double` parameter (`half(5)`) does not build because of the Fortran type mismatch. `%5ld` width overflow is also unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` で `double` の引数に整数を渡す場合の型変換です。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert integer arguments passed to `double` parameters in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2f の関数引数の型変換 / Argument type conversion in c2f

**日本語**
- 不具合を修正: `c2f` で `double` の引数に整数を渡す呼び出し(`half(5)`)と、整数の引数に小数の式を渡す呼び出しは、Fortran の型が合わずビルドできませんでした。C の暗黙の変換を `real(x, 8)`・`int(x)` として書き足します。
- 不具合を修正: 型変換の対象に括弧や呼び出しが入れ子になると、`c2f` の出力に C の型変換が残っていました。
- 実測: 見本 `fargs.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 既知の不具合(次に対応): `c2py` は、整数の引数に小数の式をそのまま渡すと(`whole(x * 3)`)、切り捨てず gcc と違う結果になり、レポートにも出ません。`c2f` の `%5ld` の幅あふれも未対応です。

**English**
- Bug fixed: in `c2f`, passing an integer to a `double` parameter (`half(5)`), or a floating expression to an integer parameter, did not build because of Fortran type mismatches. C's implicit conversions are now written out as `real(x, 8)` and `int(x)`.
- Bug fixed: casts whose operand contained nested parentheses or calls were left as C casts in `c2f` output.
- Verified: for the sample `fargs.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Known bug (next): `c2py` does not truncate a floating expression passed directly to an integer parameter (`whole(x * 3)`), so the result differs from gcc with nothing reported. `%5ld` width overflow in `c2f` is also unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2py` で整数の引数に小数の式を渡す場合の切り捨てです。2026-12-04 13:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: truncate floating expressions passed to integer parameters in `c2py`. Keep going automatically at one-minute intervals until 2026-12-04 13:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 c2py の整数への切り捨て漏れと、ループ終了時点のまとめ / Missing truncation in c2py, and end-of-loop summary

**日本語**
- 不具合を修正: `c2py` は、整数の引数へ小数の式を渡すと切り捨てず、gcc と違う結果になっていました(`whole(x * 3)`)。整数を返す関数の小数の `return` も切り捨てます。あわせて `c2go` の `(int)関数呼び出し` がビルドできない不具合も直しました。
- 実測: 見本 `trunc.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 既知の不具合・未対応: 戻り値が `long` の関数は変換されず、`c2f` と `c2go` の出力がビルドできません(`c2f` はレポートにも出ません)。`c2f` の `%5ld` の幅あふれ、`x * -5` の形への gfortran の警告も残っています。

**English**
- Bug fixed: `c2py` did not truncate floating expressions passed to integer parameters (`whole(x * 3)`), so results differed from gcc. Floating `return` values of int functions are truncated too. Also fixed a `c2go` build failure for `(int)` applied to a function call.
- Verified: for the sample `trunc.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Known bugs / unsupported: functions returning `long` are not converted, so `c2f` and `c2go` output does not build (`c2f` does not report it). `%5ld` width overflow in `c2f` and a gfortran warning on forms like `x * -5` also remain.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は戻り値が `long` の関数の変換です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert functions returning `long`. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-04 戻り値が long の関数と %ld の幅 / Functions returning long, and %ld widths

**日本語**
- 不具合を修正: 戻り値が `long`・`long int`・`long long int` の関数は変換されず、`c2f` の出力がビルドできませんでした(レポートにも出ませんでした)。
- `c2f` で `long` の引数に `int` の値や定数を渡す呼び出しは、型変換を書き足します。`%5ld`・`%-12ld` は値が幅を超えても `*` になりません。
- 実測: 見本 `longfn.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 確認: `sprintf` の `%ld`・`%f`・幅・桁は、`c2py` と `c2go` の出力が gcc と一致しました。`c2f` の `sprintf` は未対応で、TODO とレポートになります。
- 未実施: PHP の実行確認(試験環境に php-cli がなく、導入には所有者の許可が必要)。

**English**
- Bug fixed: functions returning `long`, `long int` or `long long int` were not converted, so `c2f` output did not build, with nothing reported.
- `c2f` now writes out conversions when `int` values or constants are passed to `long` parameters, and `%5ld` / `%-12ld` no longer print `*` when the value is wider.
- Verified: for the sample `longfn.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Checked: `sprintf` with `%ld`, `%f`, widths and precision matches gcc in `c2py` and `c2go`. `sprintf` is unsupported in `c2f` (TODO and report).
- Not done: running the PHP bridge (no php-cli in the test environment; installing it needs the owner's permission).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `sprintf` の対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: support `sprintf` in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の1次元配列の引数 / One-dimensional array parameters in c2f

**日本語**
- `c2f` が、1次元の数値配列を引数に取る関数(`void fill(int a[], int n)`)を変換します。Fortran では 0 始まりの配列 `a(0:*)` にし、書き換えは C と同じく呼び出し元に反映されます。
- 実測: 見本 `arrparam.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 多次元・文字列の配列の引数、`c2f` の `sprintf`(どちらもレポートに出ます)。ポインタ(`int *a`)の引数の `c2f` は今回確認していません。

**English**
- `c2f` now converts functions taking one-dimensional numeric arrays (`void fill(int a[], int n)`). They become zero-based `a(0:*)` arrays in Fortran, and writes are visible to the caller as in C.
- Verified: for the sample `arrparam.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: multi-dimensional and string array parameters, and `sprintf` in `c2f` (both reported). Pointer parameters (`int *a`) in `c2f` were not checked this time.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` のポインタ引数(配列として使う場合)の確認と対応です。その後に `c2f` の `sprintf`。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check and support pointer parameters used as arrays in `c2f`, then `sprintf` in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f のポインタ引数と出力引数 / Pointer and out-parameters in c2f

**日本語**
- `c2f` が出力引数(`void divmod(int a, int b, int *q, int *r)` と `&q` を渡す呼び出し)を、長さ1の配列にして変換します。以前は Fortran の構文が壊れた出力になっていました。
- 書き換えられないポインタ引数は、レポートに出します。定義の無い関数へ `&x` を渡すソースは書き換えず、これまでどおり TODO とレポートになります。
- 確認: 添字だけで使うポインタ引数(`int *a`、`const double *w`)は、変更前から `c2f` でも gcc と一致していました。
- 実測: 見本 `outparam.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: ポインタ演算、NULL 判定、多次元配列の引数、`c2f` の `sprintf`。

**English**
- `c2f` now converts out-parameters (`void divmod(int a, int b, int *q, int *r)` with calls passing `&q`) by boxing them in one-element arrays. Previously the Fortran output was syntactically broken.
- Pointer parameters that cannot be rewritten are reported. Sources passing `&x` to an undefined function are not rewritten and stay TODO and reported.
- Checked: pointer parameters used only through indexing (`int *a`, `const double *w`) already matched gcc in `c2f`.
- Verified: for the sample `outparam.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: pointer arithmetic, NULL checks, multi-dimensional array parameters, and `sprintf` in `c2f`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の文字列対応(`sprintf` と `printf` の `%s`)です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: string support in `c2f` (`sprintf` and `printf` `%s`). Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の文字列と、文字列の中身が書き換わる不具合 / Strings in c2f, and literals being rewritten

**日本語**
- `c2f` が、文字列定数で初期化する `char *` 変数の宣言・代入・`printf` の `%s` を変換します(長さが変わっても余分な空白が付かない可変長の文字列にします)。
- 不具合を修正: `c2go` は文字列の中の `(int)x` のような文字を型変換と誤って書き換え、gcc と違う表示になっていました(レポートなし)。`c2f` でも文字列の中の `!`・`&&`・小数が書き換わらないようにしました。
- 実測: 見本 `fstrings.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の `sprintf`・`strcpy`・`strcat`・`strlen`・`strcmp`、文字列の引数と戻り値。

**English**
- `c2f` now converts `char *` variables initialised with string literals: declarations, assignment and `printf` `%s` (as allocatable strings, so no padding appears when the length changes).
- Bug fixed: `c2go` treated text such as `(int)x` inside a string literal as a cast and rewrote it, silently printing something different from gcc. `c2f` also no longer rewrites `!`, `&&` or decimals inside literals.
- Verified: for the sample `fstrings.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported in `c2f`: `sprintf`, `strcpy`, `strcat`, `strlen`, `strcmp`, and string parameters and return values.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `strlen` と `strcmp`、その後に `strcpy`・`strcat`・`sprintf` です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strlen` and `strcmp` in `c2f`, then `strcpy`, `strcat` and `sprintf`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の strlen と strcmp / strlen and strcmp in c2f

**日本語**
- `c2f` が、文字列変数・文字列定数の `strlen` と、`strcmp` の一致・不一致を変換します。Fortran の `==` は末尾の空白を無視するため、専用の補助関数で C と同じく区別します。
- 実測: 見本 `fstrlen.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 確認(未対応): `c2py`・`c2go` は、文字列変数どうしの `strcmp` を使うとその変数が TODO になります(レポートに出ます)。
- 未対応: `c2f` の `sprintf`・`strcpy`・`strcat`、`strcmp` の大小の比較、文字列の引数と戻り値。

**English**
- `c2f` now converts `strlen` of string variables and literals, and equality tests with `strcmp`. Fortran `==` ignores trailing blanks, so a helper compares them as C does.
- Verified: for the sample `fstrlen.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Checked (unsupported): in `c2py` and `c2go`, comparing two string variables with `strcmp` leaves those variables as TODO (reported).
- Unsupported: `sprintf`, `strcpy` and `strcat` in `c2f`, ordering comparisons with `strcmp`, and string parameters and return values.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2py`・`c2go` で文字列変数どうしの `strcmp` を変換することです。その後に `c2f` の `strcpy`・`strcat`・`sprintf`。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: convert `strcmp` between two string variables in `c2py` and `c2go`, then `strcpy`, `strcat` and `sprintf` in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 文字列変数どうしの strcmp / strcmp between two string variables

**日本語**
- `c2py`・`c2go`・`c2f` が、文字列変数どうしの `strcmp` の一致・不一致を変換します(これまで `c2py`・`c2go` は TODO でした)。
- 不具合を修正: 文字列定数の中に `a==b` のような文字があると、その名前の文字列変数が TODO になっていました。
- 実測: 見本 `strvv.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `strcmp` の大小の比較、`c2f` の `strcpy`・`strcat`・`sprintf`、文字列の引数と戻り値(`c2f`)。

**English**
- `c2py`, `c2go` and `c2f` now convert `strcmp` equality and inequality between two string variables (`c2py` and `c2go` previously left them as TODO).
- Bug fixed: text such as `a==b` inside a string literal made the string variables with those names become TODO.
- Verified: for the sample `strvv.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: ordering comparisons with `strcmp`, `strcpy`, `strcat` and `sprintf` in `c2f`, and string parameters and return values (`c2f`).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `strcpy`・`strcat`、その後に `sprintf` です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strcpy` and `strcat` in `c2f`, then `sprintf`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の strcpy と strcat / strcpy and strcat in c2f

**日本語**
- `c2f` が、初期値のないローカルの文字配列(`char s[64];`)へ `strcpy`・`strcat` だけで書き込む形を、文字列の代入と連結にします。同じ配列に `sprintf`・`snprintf`・`strncpy`・`strncat` を使う場合は変換せず、TODO とレポートになります。
- 注意: C では配列の大きさを超えると壊れますが、変換後は切り詰めも停止もしません。
- 実測: 見本 `fstrcpy.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の `sprintf`・`snprintf`・`strncpy`・`strncat`、文字列の引数と戻り値。

**English**
- `c2f` now turns writes to uninitialised local character arrays (`char s[64];`) made only with `strcpy` and `strcat` into string assignment and concatenation. If the same array is also written with `sprintf`, `snprintf`, `strncpy` or `strncat`, it is left as TODO and reported.
- Note: overflowing the array corrupts memory in C; the converted code neither truncates nor stops.
- Verified: for the sample `fstrcpy.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported in `c2f`: `sprintf`, `snprintf`, `strncpy`, `strncat`, and string parameters and return values.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `strncpy`・`strncat` と、`%s`・`%d` だけの `sprintf`・`snprintf` です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `strncpy` and `strncat` in `c2f`, and `sprintf` / `snprintf` with `%s` and `%d`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の sprintf・snprintf・strncpy・strncat / sprintf family in c2f

**日本語**
- `c2f` が、ローカルの文字配列への `sprintf`・`snprintf`(書式は `%s`・`%d`・`%%`、幅は `%s` だけ)と、`strncpy`・`strncat` を変換します。`strncpy` は、次の行が長さの位置を終端している場合だけです(`c2py` などと同じ条件)。
- 不具合を修正: `c2f` の長い代入や式が gfortran の132桁を超えてビルドできない場合があったので、`&` で行を継続します。
- 実測: 見本 `fsprintf.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 注意: `sprintf`・`strcpy`・`strcat` は配列の大きさを超えても切り詰めません。
- 未対応: `c2f` の `sprintf` の `%ld`・`%f`・`%d` の幅など(TODO とレポート)、文字列の引数と戻り値。

**English**
- `c2f` now converts `sprintf` and `snprintf` into local character arrays (`%s`, `%d` and `%%`; widths only on `%s`), and `strncpy` and `strncat`. `strncpy` requires the next line to terminate at that length (the same rule as `c2py`).
- Bug fixed: long assignments in `c2f` output could exceed gfortran's 132-column limit and fail to build; lines are now continued with `&`.
- Verified: for the sample `fsprintf.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Note: `sprintf`, `strcpy` and `strcat` never truncate on overflow.
- Unsupported in `c2f`: `%ld`, `%f` and `%d` widths in `sprintf` (TODO and report), and string parameters and return values.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `sprintf` の `%d` の幅・フラグと `%ld`、その後に文字列を受け取る関数です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%d` widths, flags and `%ld` in `c2f` `sprintf`, then functions taking strings. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の sprintf の整数の幅と %ld / Integer widths and %ld in c2f sprintf

**日本語**
- `c2f` の `sprintf`・`snprintf` が、`%d`・`%ld` の幅とフラグ(`-` `0` `+` 空白)を扱えるようになりました。
- 不具合を修正: C の `1000L`・`5LL` のような接尾辞の付いた整数は、`c2f` の出力に残ってビルドできませんでした。
- 実測: 見本 `fsprintfd.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の `sprintf` の `%f`・`%x` など(TODO とレポート)、文字列の引数と戻り値。

**English**
- `sprintf` and `snprintf` in `c2f` now handle widths and flags (`-` `0` `+` space) on `%d` and `%ld`.
- Bug fixed: integers with C suffixes such as `1000L` or `5LL` were left in `c2f` output and did not build.
- Verified: for the sample `fsprintfd.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported in `c2f`: `%f`, `%x` and others in `sprintf` (TODO and report), and string parameters and return values.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` で文字列を受け取る関数(`const char *` の引数)です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions taking strings (`const char *` parameters) in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の文字列を受け取る関数 / Functions taking strings in c2f

**日本語**
- `c2f` が、`const char *` / `char *` の引数を受け取る関数と、文字列定数を引数にした呼び出し文を変換します。Fortran では渡された長さのまま受けます(`character(len=*)`)。以前は256文字の固定長にしていました。
- 実測: 見本 `fstrparam.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の文字列の戻り値、`sprintf` の `%f`・`%x` など。

**English**
- `c2f` now converts functions with `const char *` / `char *` parameters and call statements with string literal arguments. Fortran receives them with the passed length (`character(len=*)`) instead of the previous fixed 256 characters.
- Verified: for the sample `fstrparam.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported in `c2f`: string return values, and `%f`, `%x` and others in `sprintf`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の文字列を返す関数です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions returning strings in `c2f`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の文字列を返す関数 / Functions returning strings in c2f

**日本語**
- `c2f` が、`const char *` / `char *` を返す関数と、その戻り値の代入・`printf` の `%s`・文としての呼び出しを変換します(戻り値は可変長の文字列)。
- 改善: 書き換えられず Fortran に残った C の文字列関数(`strcmp(w(), "a")` など)は、ビルドできない出力のままレポートに出ていなかったので、レポートに出すようにしました。
- 実測: 見本 `fstrret.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 関数呼び出しの結果を直接 `strcmp` に渡す形(3つの変換とも)、`c2f` の `sprintf` の `%f`・`%x` など。

**English**
- `c2f` now converts functions returning `char *` / `const char *`, including assigning the result, passing it to `printf` `%s` and calling them as statements (results are allocatable strings).
- Improved: C string functions left in the Fortran (such as `strcmp(w(), "a")`) produced output that did not build with nothing reported; they are now reported.
- Verified: for the sample `fstrret.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: passing a function call result directly to `strcmp` (all three converters), and `%f`, `%x` and others in `c2f` `sprintf`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、文字列を返す関数の呼び出しを直接 `strcmp`・`strlen` に渡す形の対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: pass string-returning calls directly to `strcmp` and `strlen`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 文字列を返す関数の呼び出しを strcmp・strlen に直接渡す / String-returning calls inside strcmp and strlen

**日本語**
- `c2py`・`c2go`・`c2f` が、`strcmp(parity(i), "even")` や `strlen(pick("a", 1))` のように、文字列を返す関数の呼び出しを直接渡す形を変換します。
- 実測: 見本 `strcalls.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 呼び出しの引数に括弧が入れ子になる形(`strlen(pick(a, f(1)))`)、`strcmp` の大小の比較、`c2f` の `sprintf` の `%f`・`%x` など。

**English**
- `c2py`, `c2go` and `c2f` now convert calls to string-returning functions passed directly to `strcmp` and `strlen`, such as `strcmp(parity(i), "even")`.
- Verified: for the sample `strcalls.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: calls with nested parentheses in their arguments (`strlen(pick(a, f(1)))`), ordering comparisons with `strcmp`, and `%f`, `%x` and others in `c2f` `sprintf`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `sprintf` の `%x`・`%X`・`%c` です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%x`, `%X` and `%c` in `c2f` `sprintf`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の sprintf の %x・%X・%o・%c / Hex, octal and %c in c2f sprintf

**日本語**
- `c2f` の `sprintf`・`snprintf` が、`%x`・`%X`・`%o`(`l` 付き、幅、`-`・`0` のフラグ)と `%c` を扱えるようになりました。負の値は C と同じ 2 の補数の桁になります。
- 実測: 見本 `fsprintfx.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `c2f` の `printf` に直接書く `%x`・`%c`、`sprintf` の `%f`・`%e`・`%g`・`%u`(TODO とレポート)。

**English**
- `sprintf` and `snprintf` in `c2f` now handle `%x`, `%X` and `%o` (with `l`, widths and the `-` and `0` flags) and `%c`. Negative values print as two's complement as in C.
- Verified: for the sample `fsprintfx.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported in `c2f`: `%x` and `%c` written directly in `printf`, and `%f`, `%e`, `%g` and `%u` in `sprintf` (TODO and report).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `printf` に直接書く `%x`・`%X`・`%o`・`%c` です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%x`, `%X`, `%o` and `%c` written directly in `c2f` `printf`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の printf の %x・%X・%o・%c / Hex, octal and %c in c2f printf

**日本語**
- `c2f` が、`printf` に直接書く `%x`・`%X`・`%o`・`%c`(整数の幅・フラグや `%s` との混在を含む)を変換します。
- 実測: 見本 `fprintx.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `%x`・`%c` と `%f` などを同じ `printf` に混ぜた形、`%e`・`%g` の一部、`%u`(TODO とレポート)。

**English**
- `c2f` now converts `%x`, `%X`, `%o` and `%c` written directly in `printf`, including mixes with integer widths and flags and with `%s`.
- Verified: for the sample `fprintx.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: one `printf` mixing `%x` or `%c` with `%f` and similar, some `%e` and `%g` forms, and `%u` (TODO and report).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `c2f` の `%f` と `%x`・`%c` の混在(小数の書式の補助関数)です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: mixes of `%f` with `%x` or `%c` in `c2f` (a helper for floating formats). Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の %f の補助関数と %x・%c の混在 / A %f helper in c2f, mixed with %x and %c

**日本語**
- `c2f` が、`sprintf`・`snprintf` の `%f`(幅・桁・`-`・`0`・`+`・空白のフラグ)と、`printf` のフラグ付き `%f`、`%x`・`%c` との混在を補助関数 `rs_fmtf` で変換します。
- 実測: 見本 `ffmtf.c` で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未確認・未対応: 無限大や非数、380 桁を超えるような巨大な値は確認していません。`c2f` の `sprintf` の `%e`・`%g`・`%u` は未対応(TODO とレポート)。

**English**
- `c2f` now converts `%f` in `sprintf` and `snprintf` (width, precision and the `-`, `0`, `+` and space flags), flagged `%f` in `printf`, and mixes with `%x` and `%c`, through a helper `rs_fmtf`.
- Verified: for the sample `ffmtf.c`, gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unverified or unsupported: infinity, NaN and huge values (hundreds of digits) were not checked. `%e`, `%g` and `%u` in `c2f` `sprintf` remain unsupported (TODO and report).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `%u`(符号なし整数の表示)です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `%u` (printing unsigned integers). Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 c2f の %u・%lu / %u and %lu in c2f

**日本語**
- `c2f` が `printf`・`sprintf`・`snprintf` の `%u`・`%lu`(幅と `-`・`0` のフラグも)を符号なしで書きます。以前の `sprintf` の `%u` は、コード上、負の値が符号付きのまま出る形でした。これを直しました。
- 実測: 見本 `funsigned.c`(負の値を含む)で gcc と `c2py`・`c2go`・`c2f` の出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `unsigned` 型の変数そのものの変換、`c2f` の `sprintf` の `%e`・`%g`。

**English**
- `c2f` now prints `%u` and `%lu` in `printf`, `sprintf` and `snprintf` (with widths and the `-` and `0` flags) as unsigned values. Judging from the code, `%u` in `sprintf` previously printed negative values as signed; this is fixed.
- Verified: for the sample `funsigned.c` (including negative values), gcc output matches `c2py`, `c2go` and `c2f` on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: converting variables declared `unsigned`, and `%e` and `%g` in `c2f` `sprintf`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` 型の変数の扱いの確認です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: checking how variables declared `unsigned` are handled. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned の局所変数 / Local unsigned variables

**日本語**
- `c2py`・`c2go`・`c2f` が、関数の中の `unsigned`(`unsigned int`)の変数を変換します。64 ビットの整数にして、書き込みのたびに下位 32 ビットを取ります(ハッシュのような桁あふれも C と同じ値)。
- 対象は、書き込み(`=`・`+=` などと `++`・`--`)と、`printf` の `%u`・`%x`・`%X`・`%o` だけで使う変数です。比較・条件・`return`・関数への受け渡しなどに使う変数は変えず、TODO とレポートのままにします(黙って違う値を出さないため)。
- 実測: 見本 `uvars.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `unsigned` の引数・戻り値・配列・大域変数、`unsigned long`、`<<` と `<<=`、式の中の `/`・`%`・`>>`(変数と正の定数の形は対応)。

**English**
- `c2py`, `c2go` and `c2f` now convert `unsigned` (`unsigned int`) local variables. They become 64-bit integers masked to the low 32 bits on every write, so wrap-around (as in hashes) matches C.
- Only variables used in writes (`=`, `+=` and so on, `++`, `--`) and in `printf` with `%u`, `%x`, `%X` or `%o` are converted. Variables used in comparisons, conditions, `return`, calls and the like are left as TODO with a report, to avoid silently different values.
- Verified: for the sample `uvars.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: `unsigned` parameters, return types, arrays and globals, `unsigned long`, `<<` and `<<=`, and `/`, `%` or `>>` inside larger expressions (a variable with a positive constant is supported).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` の変数を比較や条件で使う形への対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: using `unsigned` variables in comparisons and conditions. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned の比較と条件 / unsigned in comparisons and conditions

**日本語**
- `c2py`・`c2go`・`c2f` が、`if`・`while`・`else if` の条件で使う `unsigned` の局所変数を変換します。比較の相手が `int` の変数なら、C と同じく符号なしにして比べます(`-1` は大きな値になります)。
- 対象の形: 変数(と `/`・`%`・`>>` 正の定数)、負でない定数、`int` の変数を、`==`・`!=`・`<`・`>` などで比べる項と、値だけの項を、`&&`・`||` でつないだ条件。
- 実測: 見本 `ucond.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: 条件の中の括弧や式(`(u + 1) > 3` など)、`long`・小数との比較、`for` の条件、`return` や関数への受け渡し(TODO とレポート)。

**English**
- `c2py`, `c2go` and `c2f` now convert `unsigned` local variables used in `if`, `while` and `else if` conditions. When compared with an `int` variable, it is converted to unsigned as in C (`-1` becomes a large value).
- Supported forms: terms comparing a variable (optionally `/`, `%` or `>>` a positive constant), a non-negative constant or an `int` variable with `==`, `!=`, `<`, `>` and so on, or a lone value, joined by `&&` and `||`.
- Verified: for the sample `ucond.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported (TODO and report): parentheses or expressions inside conditions (such as `(u + 1) > 3`), comparisons with `long` or floating values, `for` conditions, and `return` or function arguments.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` を引数・戻り値にする関数への対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions with `unsigned` parameters and return values. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned の引数と、書き換える引数 / unsigned parameters, and modified parameters

**日本語**
- `c2py`・`c2go`・`c2f` が、`void`・`int` を返す関数の `unsigned` の引数を変換します。関数の先頭で下位 32 ビットを取るので、`-1` を渡すと C と同じ値になります。`unsigned` の変数を、`unsigned` の引数へそのまま渡す呼び出しの文も変換します。
- `c2f` で、関数の中で書き換える引数(`n--` など)を `value` 属性にしました。以前は `intent(in)` のままで、コード上コンパイルできない形でした。
- 実測: 見本 `uparam.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `unsigned` の戻り値、値を返す呼び出しの引数に `unsigned` の変数を渡す形(`x = f(u);` など)、`unsigned` の配列・大域変数、`unsigned long`。

**English**
- `c2py`, `c2go` and `c2f` now convert `unsigned` parameters of functions returning `void` or `int`. The value is masked to 32 bits at function entry, so passing `-1` matches C. Call statements passing an `unsigned` variable straight to an `unsigned` parameter are converted too.
- In `c2f`, parameters modified inside a function (such as `n--`) now get the `value` attribute. Previously they stayed `intent(in)`, which from the code would not compile.
- Verified: for the sample `uparam.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: `unsigned` return values, passing `unsigned` variables in value-returning calls (such as `x = f(u);`), `unsigned` arrays and globals, and `unsigned long`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` を返す関数への対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: functions returning `unsigned`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned を返す関数 / Functions returning unsigned

**日本語**
- `c2py`・`c2go`・`c2f` が、`unsigned`(`unsigned int`)を返す関数を変換します。対象は、ソース内のすべての呼び出しが「`unsigned` の変数への代入」(`x = f(..);` と宣言時の初期値)で、すべての `return` が読める形の場合だけです。ほかの使い方があれば型を変えず、違う値を黙って出さないようにします。
- 実測: 見本 `ureturn.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `printf` の引数・条件・式の中で直接呼ぶ形、引数の中に括弧がある呼び出し、プロトタイプ宣言のある `unsigned` 関数、`unsigned` の配列・大域変数、`unsigned long`。

**English**
- `c2py`, `c2go` and `c2f` now convert functions returning `unsigned` (`unsigned int`), only when every call in the source assigns to an `unsigned` variable (`x = f(..);` or a declaration initialiser) and every `return` is readable. Otherwise the type is left alone to avoid silently different values.
- Verified: for the sample `ureturn.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: calls directly inside `printf` arguments, conditions or expressions, calls with parentheses in their arguments, `unsigned` functions with prototypes, `unsigned` arrays and globals, and `unsigned long`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `printf` の引数で `unsigned` の関数を直接呼ぶ形です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: calling an `unsigned` function directly in a `printf` argument. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 printf で unsigned の関数を直接呼ぶ / Calling unsigned functions inside printf

**日本語**
- `c2py`・`c2go`・`c2f` が、`printf` の引数で `unsigned` を返す関数を直接呼ぶ形(書式は `%u`・`%x`・`%X`・`%o`)を変換します。同じ `printf` に括弧を含むほかの引数(`k * (k + 1)` など)があってもかまいません。
- 実測: 見本 `uprint.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 注意: 大きな定数との掛け算は、途中で 64 ビットを超えることがあります。下位 32 ビットは変わりませんが、`c2f` の出力は gfortran の整数の回り込み(桁あふれの検査なし)を前提にします。
- 未対応: `%d` で表示する形、引数の中に括弧がある呼び出し、条件・式の中の呼び出し、`unsigned` の配列・大域変数、`unsigned long`。

**English**
- `c2py`, `c2go` and `c2f` now convert calls to `unsigned` functions placed directly in `printf` arguments (with `%u`, `%x`, `%X` or `%o`), even when other arguments in the same `printf` contain parentheses (such as `k * (k + 1)`).
- Verified: for the sample `uprint.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Note: multiplying by large constants can exceed 64 bits midway. The low 32 bits are unaffected, but the `c2f` output relies on gfortran integer wrap-around (no overflow checking).
- Unsupported: printing with `%d`, calls with parentheses inside their arguments, calls in conditions or expressions, `unsigned` arrays and globals, and `unsigned long`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` の大域変数か `for` の条件への対応です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `unsigned` globals or `for` conditions. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned の for と、c2go の long の繰り返し変数 / unsigned in for loops, and long loop counters in c2go

**日本語**
- `c2py`・`c2go`・`c2f` が、`for (v = A; v < B; v++)` の形の `unsigned` の繰り返しを変換します(`A`・`B` は負でない定数か `unsigned` の変数。`<=` は定数だけ)。`int` の変数と `unsigned` の上限の形も同じです。本体で繰り返し変数を書き換える場合は、回り込みが起きないと言えないので変えません。
- `c2go` で、先に `long` で宣言した変数を `for` で数えると、上限が `int32` に変換されてビルドできなかったのを直しました。
- 実測: 見本 `ufor.c`(上限が 0 の場合と、繰り返しの後で変数を使う場合を含む)で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 未対応: `for (unsigned j = ..)` のように中で宣言する形、`--` や `+=` の増分、`<` と `<=` 以外の条件、`unsigned` の配列・大域変数、`unsigned long`。

**English**
- `c2py`, `c2go` and `c2f` now convert `unsigned` loops of the form `for (v = A; v < B; v++)` (`A` and `B` are non-negative constants or `unsigned` variables; `<=` only with a constant), including an `int` counter with an `unsigned` bound. If the body writes the counter, the loop is left alone because wrap-around cannot be ruled out.
- Fixed `c2go`: counting a variable previously declared `long` in a `for` converted the bound to `int32` and failed to build.
- Verified: for the sample `ufor.c` (including a zero bound and using the counter after the loop), gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Unsupported: declarations inside the header such as `for (unsigned j = ..)`, `--` or `+=` steps, conditions other than `<` and `<=`, `unsigned` arrays and globals, and `unsigned long`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `for (unsigned j = ..)` のように中で宣言する繰り返しです。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: loops declaring the counter in the header, such as `for (unsigned j = ..)`. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 for の中で宣言する unsigned / unsigned counters declared in for headers

**日本語**
- `c2py`・`c2go`・`c2f` が、`for (unsigned j = A; j < B; j++)` のように `for` の中で宣言する形を変換します。宣言を関数の先頭へ移すので、同じ名前を使う場所がその繰り返しの中だけの場合に限ります(入れ子と、同じ名前の繰り返しが2つある形も確認)。
- 実測: 見本 `ufor.c` で gcc と3つの出力が WSL で一致。全試験が WSL と Windows で成功(Windows は gcc などが無い比較を飛ばします)。
- 注意: 扱えない使い方が1つあると、同じ行に出る `unsigned` の変数もまとめて変えないため、TODO が多く出ることがあります。
- 未対応: `--` や `+=` の増分、波括弧の無い `for`、`unsigned` の配列・大域変数、`unsigned long`。

**English**
- `c2py`, `c2go` and `c2f` now convert counters declared in the header, such as `for (unsigned j = A; j < B; j++)`. The declaration moves to the top of the function, so this applies only when the name is used nowhere outside those loops (nested loops and two loops with the same name were checked).
- Verified: for the sample `ufor.c`, gcc output matches all three converters on WSL. All tests pass on WSL and Windows (comparisons needing gcc and others are skipped on Windows).
- Note: one unsupported use also leaves other `unsigned` variables on the same line unconverted, so many TODOs can appear.
- Unsupported: `--` or `+=` steps, `for` without braces, `unsigned` arrays and globals, and `unsigned long`.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` の繰り返しの `--` と `+=` の増分です。2026-12-04 17:00 まで1分間隔で自動で進めます。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: `--` and `+=` steps in `unsigned` loops. Keep going automatically at one-minute intervals until 2026-12-04 17:00. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese.


## 2026-12-04 unsigned の繰り返しの -- と += と、17:00 の停止 / -- and += steps in unsigned loops, and the 17:00 stop

**日本語**
- `c2py`・`c2go`・`c2f` が、`unsigned` の数え下げ(`v--`)と、定数の増分・減分(`+= k`・`-= k`)の繰り返しを変換します。回り込みが起きないと言える場合だけです(定数の増減は上限・下限も定数)。
- 実測: 見本 `ufor.c` で gcc と3つの出力が WSL で一致。全試験(単体115件と通し試験)が WSL で成功し、Windows の `cargo test` も成功(Windows は gcc などが無い比較を飛ばします)。
- 時間の都合で、2026-12-04 17:00 を期限とする自動の繰り返しはこの回で止めました。
- 未対応: 回り込みが起こりうる繰り返し(`i >= 0; i--` など)、`unsigned` の配列・大域変数、`unsigned long`、波括弧の無い `for`。PHP の実行確認は php-cli の導入許可が無いため行っていません。

**English**
- `c2py`, `c2go` and `c2f` now convert `unsigned` countdown loops (`v--`) and loops with constant steps (`+= k`, `-= k`), only when wrap-around cannot occur (constant steps need a constant bound).
- Verified: for the sample `ufor.c`, gcc output matches all three converters on WSL. All tests (115 unit tests and the end-to-end tests) pass on WSL and `cargo test` passes on Windows (comparisons needing gcc and others are skipped on Windows).
- For lack of time before the 2026-12-04 17:00 deadline, the automatic loop stopped with this iteration.
- Unsupported: loops that can wrap (such as `i >= 0; i--`), `unsigned` arrays and globals, `unsigned long`, and `for` without braces. PHP was not run because installing php-cli has not been permitted.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は `unsigned` の大域変数と配列の確認です。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、毎回引っ越し可能な再開メッセージを書く、返答は日本語のみ。PHP の実行確認は php-cli の導入許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: checking `unsigned` globals and arrays. pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, write a portable resume message each time, reply in Japanese. Do not run PHP until installing php-cli is permitted.


## 2026-12-04 言語・フレームワークの網羅の拡大と、画面の部品の選択 / Wider language and framework coverage, and front-end choices

**日本語**

追加したもの:
- `pl2pl ir` がルート(メソッドとパス)を取り出せる対象を増やしました。Ruby(Rails・Sinatra)、Perl(Mojolicious::Lite・Dancer2)、Node.js(Express・Fastify・Koa・Hono の書き方、NestJS)、React Router、Next.js、Go(Gin・Echo・Fiber・chi・net/http)、Rust(axum・Actix・Rocket・Poem)、Reaxt のページ、C#(ASP.NET Core)、F#(Giraffe・Saturn・Falco)、C++ / VC++ の書き方(Crow・Drogon・Oat++・cpp-httplib)、Mojo / RMojo(デコレーター形式)、Django の `urls.py`、Connect / gRPC の `.proto`(RPoem / RPoRea の呼び出し)。
- `pl2pl web` で画面の部品を選べます: `--html html5|rhtml`、`--css css3|rcss`、`--script typescript|rtypescript|javascript`、`--ui bootstrap|rbootstrap`(`--frontend bootstrap-ts` のとき)。`rjavascript` は実装がまだ無いので選べません。
- RCSS の `serialize` の公開漏れを直しました(RCSS `d15a7d5`)。

現在の対応表:

| 言語 | ルート抽出(`ir`) | コードの変換 | そのまま呼ぶ橋渡し(`web`) |
|---|---|---|---|
| C | なし(決まった書き方が無い) | Rust・Go・Python・Fortran・C++(単純なもの) | あり |
| C++ / VC++ | Crow・Drogon・Oat++・cpp-httplib | C(単純なもの)。`.vcxproj` は未対応 | あり(g++。MSVC は未確認) |
| C# / F# | ASP.NET Core / Giraffe・Saturn・Falco | 未対応 | 未対応 |
| COBOL | なし | COBOL_to で Rust・Python | あり |
| Fortran | なし | C・Rust(単純なもの) | あり |
| Rust | axum・Actix・Rocket・Poem・Reaxt | C・Fortran・Go・Python(単純なもの) | 出力先(axum・Poem・RPoem・RPoRea) |
| Python | Flask・FastAPI・RFastAPI・Django | 2FastAPI・2Poem へ振り分け | あり。出力先は FastAPI・RFastAPI |
| Java | Spring・JAX-RS・Servlet・Spark | Java_to へ振り分け | 未対応 |
| PHP | Laravel・Symfony | FastAPI の骨組み | あり(実行は未確認) |
| Ruby / Perl | Rails・Sinatra / Mojolicious::Lite・Dancer2 | 未対応 | 未対応 |
| JavaScript / TypeScript | Express 形式・NestJS・React Router・Next.js | 2RPoRea(別ツール、骨組みと静的な画面) | 未対応 |
| Go | Gin・Echo・Fiber・chi・net/http | 未対応(出力先にはできる) | あり |
| Mojo / RMojo | デコレーター形式 | 未対応 | 未対応 |

実測:
- 単体121件と通し試験が WSL で成功、Windows の `cargo test` も成功。
- `tests/samples/routes` の見本から18件のルートを取り出し、生成した FastAPI の `main.py` は `py_compile` を通りました。
- 4つの R 版をすべて選んで生成したアプリを WSL でビルドし、呼び出しと画面(200)、`app.js` の配信を確認。`app.js` は `node --check` を通りました。

正直な制限:
- ルート抽出は行単位の正規表現です。取り出すのはメソッドとパスだけで、本体は TODO。実際の大きなプロジェクトでは未確認です。生成した FastAPI を FastAPI 上で起動する確認もしていません(その環境が無いため)。
- RBootStrap に無いクラス(`form-control`・`input-group`・`h3`・`my-3`・`py-4`)は見た目が付きません(実行時に表示します)。ブラウザでの見た目は目視していません。
- 「すべての言語とフレームワークの相互変換」はできていません。上の表の「未対応」が残りです。

調査: GitHub のスター数(2026-12-04、`gh api`)の例は Next.js 14.4万、Django 9.2万、Gin 9.0万、Laravel 8.6万、Spring Boot 8.2万、NestJS 7.7万、Flask 7.5万、Express 7.0万、Rails 5.9万。利用状況は [Stack Overflow Developer Survey 2025](https://survey.stackoverflow.co/2025/technology/) の検索結果も参考にしました。書き方の確認: [Giraffe の endpoint routing](https://hamy.xyz/blog/2023-01-fsharp-giraffe-endpoint-routing)・[Falco](https://github.com/FalcoFramework/Falco)・[Drogon](https://raw.githubusercontent.com/drogonframework/drogon/master/README.md)・[lightbug_http](https://builds.modular.com/packages/lightbug_http)。Crow・Oat++ の書き方は今回の検索では確認できていません。

**English**

Added:
- `pl2pl ir` now extracts routes (method and path) from many more sources: Ruby (Rails, Sinatra), Perl (Mojolicious::Lite, Dancer2), Node.js (Express, Fastify, Koa and Hono styles, NestJS), React Router, Next.js, Go (Gin, Echo, Fiber, chi, net/http), Rust (axum, Actix, Rocket, Poem), Reaxt pages, C# (ASP.NET Core), F# (Giraffe, Saturn, Falco), C++ / VC++ styles (Crow, Drogon, Oat++, cpp-httplib), Mojo / RMojo (decorator style), Django `urls.py`, and Connect / gRPC `.proto` files (RPoem / RPoRea calls).
- `pl2pl web` lets you choose front-end parts: `--html html5|rhtml`, `--css css3|rcss`, `--script typescript|rtypescript|javascript`, `--ui bootstrap|rbootstrap` (with `--frontend bootstrap-ts`). `rjavascript` cannot be selected because it has no implementation yet.
- Fixed RCSS not exporting its `serialize` module (RCSS `d15a7d5`).

Current support:

| Language | Route extraction (`ir`) | Code conversion | Run-as-is bridge (`web`) |
|---|---|---|---|
| C | none (no standard style) | Rust, Go, Python, Fortran, C++ (simple code) | yes |
| C++ / VC++ | Crow, Drogon, Oat++, cpp-httplib | C (simple code); `.vcxproj` unsupported | yes (g++; MSVC unverified) |
| C# / F# | ASP.NET Core / Giraffe, Saturn, Falco | no | no |
| COBOL | none | Rust and Python via COBOL_to | yes |
| Fortran | none | C, Rust (simple code) | yes |
| Rust | axum, Actix, Rocket, Poem, Reaxt | C, Fortran, Go, Python (simple code) | output target (axum, Poem, RPoem, RPoRea) |
| Python | Flask, FastAPI, RFastAPI, Django | delegated to 2FastAPI / 2Poem | yes; FastAPI and RFastAPI are output targets |
| Java | Spring, JAX-RS, Servlet, Spark | delegated to Java_to | no |
| PHP | Laravel, Symfony | FastAPI skeleton | yes (running it unverified) |
| Ruby / Perl | Rails, Sinatra / Mojolicious::Lite, Dancer2 | no | no |
| JavaScript / TypeScript | Express style, NestJS, React Router, Next.js | 2RPoRea (separate tool: skeleton and static UI) | no |
| Go | Gin, Echo, Fiber, chi, net/http | no (it is an output target) | yes |
| Mojo / RMojo | decorator style | no | no |

Verified:
- 121 unit tests and the end-to-end tests pass on WSL; `cargo test` also passes on Windows.
- 18 routes were extracted from `tests/samples/routes`; the generated FastAPI `main.py` passes `py_compile`.
- An app generated with all four R implementations selected was built on WSL; the call, the page (200) and `app.js` were served, and `app.js` passes `node --check`.

Honest limits:
- Route extraction uses line-based regular expressions. Only method and path are taken; bodies are TODO. Not tried on real large projects, and the generated FastAPI app was not started under FastAPI (not installed there).
- Classes RBootStrap lacks (`form-control`, `input-group`, `h3`, `my-3`, `py-4`) get no styling (reported at run time). The look was not checked by eye in a browser.
- Cross-conversion between every language and framework does not exist; the "no" cells above remain.

Research: example GitHub stars (2026-12-04, `gh api`): Next.js 144k, Django 92k, Gin 90k, Laravel 86k, Spring Boot 82k, NestJS 77k, Flask 75k, Express 70k, Rails 59k. Usage was also informed by search results for the [Stack Overflow Developer Survey 2025](https://survey.stackoverflow.co/2025/technology/). Syntax references: [Giraffe endpoint routing](https://hamy.xyz/blog/2023-01-fsharp-giraffe-endpoint-routing), [Falco](https://github.com/FalcoFramework/Falco), [Drogon](https://raw.githubusercontent.com/drogonframework/drogon/master/README.md), [lightbug_http](https://builds.modular.com/packages/lightbug_http). Crow and Oat++ syntax were not confirmed by this search.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は対応表の「未対応」を順に埋めます(まず Ruby / C# / F# の出力骨組み、実プロジェクトでのルート抽出の確認、RBootStrap の不足クラス)。pl2pl 最優先、確認不要、実測してから完了、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。PHP の実行確認は php-cli の導入許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: fill the "no" cells in the support table (first output skeletons for Ruby / C# / F#, checking route extraction on real projects, missing RBootStrap classes). pl2pl first, no confirmation needed, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not run PHP until installing php-cli is permitted.


## 2026-12-04 Ruby・C#・F# の出力の骨組みと、CI の失敗の修正 / Ruby, C# and F# output skeletons, and CI fixes

**日本語**
- `pl2pl ir <dir> --format sinatra|aspnet|fsharp --out <dir>` を追加。抽出したルートから、Sinatra(Ruby)、ASP.NET Core(C#)、ASP.NET Core(F#)の骨組みを出します。各ルートは 501 と元の場所を返すだけで、**本体は移植していません**。待ち受けは 127.0.0.1、本文は 64KiB まで、`nosniff`。
- 実測: C# と F# は Windows(.NET SDK 10.0.301)でビルド(警告0)して起動し、501 と元の場所・`nosniff`・無いパスの 404・大きい本文の 413 を確認。Ruby は `ruby -c` の構文確認のみで、Sinatra を導入していないため**起動は未確認**。単体122件と通し試験が WSL で成功、Windows の `cargo test` も成功。
- **訂正**: GitHub の CI(`test`)は 2026-12-04 の push で失敗し続けていました。これまでの「全試験が成功」は手元の WSL と Windows の結果で、CI は確認していませんでした。
  - ARM の Linux: C の `char` は ARM の gcc では符号なしが既定で、通し試験の期待値が違いました。変換器は x86 と同じ**符号つき `char`** を前提にします。試験の gcc に `-fsigned-char` を付けました。
  - macOS: ファイルの並びが決まっておらず、同じ名前のプログラムの付け方が変わりました。ファイル一覧を並べ替えるようにしました(出力が OS によらず同じになります)。
- 未対応: Perl・Mojo の出力、処理の中身の移植。

**English**
- Added `pl2pl ir <dir> --format sinatra|aspnet|fsharp --out <dir>`: from the extracted routes it writes skeletons for Sinatra (Ruby), ASP.NET Core (C#) and ASP.NET Core (F#). Every route only answers 501 with the original location; **bodies are not ported**. Binds to 127.0.0.1, 64 KiB body limit, `nosniff`.
- Verified: the C# and F# outputs build with no warnings on Windows (.NET SDK 10.0.301), start, and return 501 with the location, `nosniff`, 404 for unknown paths and 413 for a large body. The Ruby output only passed a `ruby -c` syntax check; it **was not started** because Sinatra is not installed. 122 unit tests and the end-to-end tests pass on WSL; `cargo test` passes on Windows.
- **Correction**: the GitHub CI (`test`) had been failing on pushes made on 2026-12-04. The earlier "all tests pass" referred to local WSL and Windows runs; CI had not been checked.
  - ARM Linux: plain `char` is unsigned by default in gcc on ARM, so the end-to-end expectation differed. The converters assume **signed `char`** as on x86; tests now pass `-fsigned-char` to gcc.
  - macOS: file order was unspecified, which changed how same-named programs were labelled. File lists are now sorted, so output no longer depends on the OS.
- Unsupported: Perl and Mojo output, and porting handler bodies.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。最初に `gh run list` で pl2pl の CI を確認してください。次は実プロジェクトでのルート抽出の確認、RBootStrap の不足クラス、Perl の出力の骨組みです。pl2pl 最優先、実測してから完了、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli と Sinatra の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. First check the pl2pl CI with `gh run list`. Next: route extraction on real projects, missing RBootStrap classes, and a Perl output skeleton. pl2pl first, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli or Sinatra until permitted.


## 2026-12-04 CI が3つの OS で成功 / CI green on all three systems

**日本語**
- 試験の見本の C に未定義動作が2つありました(`strncpy.c` の配列あふれ、`fstrcpy.c` の同じ領域への `strcat`)。手元の x86 では偶然通り、ARM の Linux と macOS の CI では異常終了していました。見本を直しました(`5e5e243`)。
- 実測: CI(`test`)の `ubuntu-latest`・`ubuntu-24.04-arm`・`macos-latest` がすべて成功。
- 今後は push のあと CI の結果も確認してから「成功」と書きます。

**English**
- Two C test samples had undefined behaviour (an array overflow in `strncpy.c` and a self-overlapping `strcat` in `fstrcpy.c`). They passed by luck on local x86 and aborted in CI on ARM Linux and macOS. The samples are fixed (`5e5e243`).
- Verified: the CI (`test`) succeeded on `ubuntu-latest`, `ubuntu-24.04-arm` and `macos-latest`.
- From now on, CI results are checked after a push before reporting success.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は実プロジェクトでのルート抽出の確認、RBootStrap の不足クラス、Perl の出力の骨組みです。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli と Sinatra の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: route extraction on real projects, missing RBootStrap classes, and a Perl output skeleton. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli or Sinatra until permitted.


## 2026-12-04 Perl(Mojolicious)の出力の骨組み / Perl (Mojolicious) output skeleton

**日本語**
- `pl2pl ir <フォルダー> --format mojolicious --out <出力先>` で、Mojolicious::Lite の `app.pl` と `cpanfile` を出力します。各ルートは 501 と元の場所を返すだけで、本体は移植していません。待ち受けは 127.0.0.1:8080、本文は 64KiB まで、`nosniff`。
- 実測: 見本から18ルートを生成。代用モジュールで `perl -c` の構文確認とルート登録を確認。単体122件と通し試験(WSL)、Windows の `cargo test` が成功。
- **未確認**: 本物の Mojolicious での起動と応答(この PC に未導入。導入は許可がある場合のみ)。

**English**
- `pl2pl ir <dir> --format mojolicious --out <out>` emits a Mojolicious::Lite `app.pl` and `cpanfile`. Every route answers 501 with the source location; bodies are not ported. Binds 127.0.0.1:8080, 64 KiB body limit, `nosniff`.
- Verified: 18 routes generated from the samples; `perl -c` syntax and route registration checked with a stand-in module. 122 unit tests and end-to-end tests on WSL and `cargo test` on Windows pass.
- **Unverified**: running under real Mojolicious (not installed here; installed only with permission).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は RBootStrap の不足クラス(form-control・input-group・h3・my-3・py-4)、実プロジェクトでのルート抽出の確認、Mojo の出力の骨組みです。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: missing RBootStrap classes (form-control, input-group, h3, my-3, py-4), route extraction on real projects, and a Mojo output skeleton. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 RBootStrap の不足クラスと横はみ出しを修正 / RBootStrap missing classes and overflow fixed

**日本語**
- RBootStrap にフォーム(`form-control`・`input-group` など)・余白(`py-4`・`my-3` など)・見出し(`h1`〜`h6`)を追加し、pl2pl の依存を更新(`--ui rbootstrap` の画面で使うクラスはすべて解決)。
- ブラウザで確認して横はみ出しを見つけ、`box-sizing` を指定して修正。実測: RBootStrap の試験29件成功。生成アプリ(WSL)は呼び出しと画面が成功し、幅1024と375で横はみ出しなし。
- 未対応: 余白のブレークポイント付き(`mt-md-3`)、入力欄のフォーカスの見た目。

**English**
- Added form (`form-control`, `input-group`, ...), spacing (`py-4`, `my-3`, ...) and heading (`h1`-`h6`) classes to RBootStrap and updated pl2pl's dependency; every class on the `--ui rbootstrap` page now resolves.
- A browser check found horizontal overflow, fixed with `box-sizing`. Verified: 29 RBootStrap tests pass; the generated app (WSL) answers calls and serves the page with no horizontal overflow at widths 1024 and 375.
- Not yet: breakpoint spacing (`mt-md-3`) and focus styles.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Mojo の出力の骨組み、余白のブレークポイント付きクラス、ルート抽出の確認(手元の大きめの見本)です。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: a Mojo output skeleton, breakpoint spacing classes, and checking route extraction on a larger local sample. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 Mojo の出力の骨組み / Mojo output skeleton

**日本語**
- `pl2pl ir <フォルダー> --format mojo --out <出力先>` で `server.mojo` と `pl2pl_host.py` を出力します。ルートの判定は Mojo、HTTP の受け口は Python の標準ライブラリ(Mojo から呼び出し)。各ルートは 501 と元の場所を返すだけで、本体は移植していません。
- 実測(WSL、Mojo 1.2.0): 見本18ルートを生成してビルド(警告なし)し起動。501・404・413(大きい本文)・411(分割送信)・400(壊れた要求)・`nosniff` を確認。何も送らない接続の後も次の要求に応答。単体122件と通し試験(WSL)、Windows の `cargo test` が成功。
- 制限: 1度に1要求ずつの処理。起動は出力フォルダーで `mojo server.mojo`。Mac での起動は未確認。

**English**
- `pl2pl ir <dir> --format mojo --out <out>` emits `server.mojo` and `pl2pl_host.py`. Routing is in Mojo; HTTP intake uses the Python standard library called from Mojo. Every route answers 501 with the source location; bodies are not ported.
- Verified (WSL, Mojo 1.2.0): 18 sample routes generated, built without warnings and started; 501, 404, 413 (large body), 411 (chunked), 400 (malformed) and `nosniff` checked; it still answers after an idle connection. 122 unit tests and end-to-end tests on WSL and `cargo test` on Windows pass.
- Limits: one request at a time; run `mojo server.mojo` inside the output folder. Not tried on a Mac.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は余白のブレークポイント付きクラス、ルート抽出の確認(手元の大きめの見本)、生成した FastAPI の実行確認です。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: breakpoint spacing classes, checking route extraction on a larger local sample, and running the generated FastAPI. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 FastAPI の骨組み出力を修正して実行確認 / FastAPI skeleton output fixed and run

**日本語**
- `pl2pl ir --format fastapi` の出力を直しました。以前は呼ぶと 500 になり(`NotImplementedError`)、本文の上限がなく、自動の説明ページが公開され、`class` のようなパス引数があると構文エラーになる形でした。今は 501 と元の場所を返し、本文は 64KiB まで(超過は413、分割送信は411)、`nosniff`、説明ページは無効、固定のパスを引数つきより先に登録します。
- 実測(WSL、FastAPI 0.165.0・uvicorn 0.55.0): 見本18ルートと、予約語の引数を含む20ルートを起動して上記の応答を確認。単体122件と通し試験(WSL)、Windows の `cargo test` が成功。Mojo の出力を入れた前回の CI(`15651c7`)も成功。
- 未確認: PHP・Python から本体まで訳した場合の出力の実行(今回の見本は本体なし)。

**English**
- Fixed the output of `pl2pl ir --format fastapi`. Before, routes answered 500 (`NotImplementedError`), had no body limit, exposed the automatic docs pages, and a path parameter such as `class` produced a syntax error. Now they answer 501 with the source location, bodies are limited to 64 KiB (413; chunked 411), `nosniff` is set, docs are disabled and fixed paths are registered before parameterised ones.
- Verified (WSL, FastAPI 0.165.0, uvicorn 0.55.0): ran the 18 sample routes and a 20-route set with reserved-word parameters and checked these responses. 122 unit tests and end-to-end tests on WSL and `cargo test` on Windows pass. CI for the previous Mojo change (`15651c7`) succeeded.
- Unverified: running output where bodies were translated from PHP or Python (these samples have none).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は本体まで訳す経路(PHP・Python → FastAPI)の実行確認、OpenAPI 出力の検査、余白のブレークポイント付きクラスです。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: run the paths that translate bodies (PHP/Python to FastAPI), validate the OpenAPI output, and add breakpoint spacing classes. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 PHP→FastAPI の出力を安全側に / Safer PHP-to-FastAPI output

**日本語**
- `pl2pl php` の出力に `safety.py` を追加しました: 本文は 64KiB まで(分割送信でも 413)、`nosniff`、自動の説明ページ(`/docs`・`/openapi.json`)は非公開、未移植のルート(`NotImplementedError`)は内容を漏らさず 501。以前はどれもなく、未移植は 500 でした。
- 説明ページが必要な場合は、生成された `main.py` の `docs_url=None` などを消してください。本文の上限は `safety.py` の `MAX_BODY` です。
- 実測: PHP の通し試験(`tests/run-php.sh`、WSL、本体を訳した見本、ルートの確認を含む)が上の安全の確認を加えて成功。単体122件と通し試験(WSL)、Windows の `cargo test` が成功。前回の「本体を訳した出力の実行は未確認」はこれで確認できました。
- 注意: `tests/run-php.sh` は FastAPI などが入った環境が必要で、CI では実行していません。

**English**
- `pl2pl php` output now includes `safety.py`: 64 KiB body limit (413 even when chunked), `nosniff`, the automatic docs pages (`/docs`, `/openapi.json`) are not exposed, and unported routes (`NotImplementedError`) answer 501 without leaking details. None of this existed before, and unported routes answered 500.
- To expose the docs, remove `docs_url=None` and friends in the generated `main.py`. The limit is `MAX_BODY` in `safety.py`.
- Verified: the PHP end-to-end test (`tests/run-php.sh`, WSL, samples with translated bodies) passes with these safety checks added. 122 unit tests and end-to-end tests on WSL and `cargo test` on Windows pass. This covers the earlier "running translated output is unverified".
- Note: `tests/run-php.sh` needs an environment with FastAPI and friends and is not run in CI.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は PHP の通し試験を CI に入れること、OpenAPI 出力の検査、余白のブレークポイント付きクラスです。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: run the PHP end-to-end test in CI, validate the OpenAPI output, and add breakpoint spacing classes. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 OpenAPI 出力の重複パスを修正 / Duplicate paths in the OpenAPI output fixed

**日本語**
- `pl2pl ir --format openapi` は、引数の型や名前の書き方だけが違うパス(`/u/<int:id>` と `/u/<id>` など)で同じキーを2回出力し、片方の操作が読み捨てられていました。同じパスは1つにまとめ(引数名は最初のもの)、同じ操作が複数あれば全部の場所を `description` に残します。パスの先頭は必ず `/` にします。
- 実測: 重複キー・同じ形のパス・パス引数の不一致を調べる自作の検査で問題なし(18ルートの見本と重複の見本)。公式の OpenAPI 検査ツールでは未確認。単体123件と通し試験(WSL)、Windows の `cargo test` が成功。
- **訂正**: 直前の節の「`tests/run-php.sh` は CI では実行していない」は誤りでした。CI で実行されており、`4d6fb04` では3つの OS すべてで成功(`php e2e OK 51`)。

**English**
- `pl2pl ir --format openapi` emitted the same key twice for paths that differ only in parameter type or name (such as `/u/<int:id>` and `/u/<id>`), so one operation was silently lost. Such paths are now merged (the first parameter names win), duplicate operations list every source location in `description`, and paths always start with `/`.
- Verified: our own checker for duplicate keys, same-shape paths and mismatched path parameters reports nothing (18-route sample and a duplicate sample). Not checked with an official OpenAPI validator. 123 unit tests and end-to-end tests on WSL and `cargo test` on Windows pass.
- **Correction**: the previous section said `tests/run-php.sh` is not run in CI. That was wrong: CI runs it, and for `4d6fb04` it passed on all three systems (`php e2e OK 51`).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は余白のブレークポイント付きクラス(RBootStrap)、`pl2pl java`・`py` の出力の安全対策の確認、ルート抽出の確認です。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: breakpoint spacing classes (RBootStrap), checking the safety of the `pl2pl java` and `py` outputs, and checking route extraction. Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 Java 変換の出力を安全側に / Safer output from the Java converter

**日本語**
- 同梱の Java_to が出力するサーバーは `0.0.0.0`(全アドレス)で待ち受け、本文の上限もありませんでした。`127.0.0.1` だけで待ち受けるようにし、FastAPI / RFastAPI の出力には `safety.py`(本文 64KiB、`nosniff`、未移植は 501)、rust-poem の出力には同じ上限と `nosniff` を付けました。外へ公開する場合は待ち受けアドレスを自分で変えてください。大きい本文を受ける場合、FastAPI は環境変数 `MAX_BODY`、rust-poem は `guard` の数値を変えます。
- 実測(WSL): Python の通し試験8件(安全の確認を追加)成功。rust-poem の4見本と rpoem の2見本が `cargo check` を通過。rust-poem の1見本は起動して 127.0.0.1 のみの待ち受け、200、413(分割送信も)、`nosniff` を確認。java_to の単体41件(Windows)成功。
- 未対応: rpoem の出力は待ち受けアドレスの変更のみ。本文の上限はまだ付けていません。FastAPI の出力の説明ページ(`/docs`)は残しています。元の `Java_to` リポジトリへの反映は未実施。

**English**
- Servers generated by the bundled Java_to listened on `0.0.0.0` (all addresses) with no body limit. They now bind `127.0.0.1` only; FastAPI / RFastAPI output gets `safety.py` (64 KiB body limit, `nosniff`, 501 for unported) and rust-poem output the same limit and `nosniff`. Change the bind address yourself to expose a server. For larger bodies set `MAX_BODY` (FastAPI) or edit the number in `guard` (rust-poem).
- Verified (WSL): 8 Python end-to-end tests (with a new safety test) pass; 4 rust-poem and 2 rpoem samples pass `cargo check`; one rust-poem sample was started and showed local-only listening, 200, 413 (chunked too) and `nosniff`. 41 java_to unit tests pass on Windows.
- Not yet: rpoem output only changed the bind address and has no body limit yet; the FastAPI docs page (`/docs`) is kept; the original `Java_to` repository is not updated yet.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は rpoem 出力の本文の上限、同じ安全対策を元の `Java_to` にも反映、`pl2pl web --target` の他の出力(2FastAPI・2Poem・cobol_to)の待ち受けアドレス確認です。期限は 2026-12-05 00:00。pl2pl 最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: a body limit for rpoem output, the same fix in the original `Java_to`, and checking bind addresses of the other `pl2pl web --target` outputs (2FastAPI, 2Poem, cobol_to). Deadline 2026-12-05 00:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 RPoem 出力の経路を修正し本文上限を追加、元の Java_to へ反映 / RPoem output routes fixed and limited; original Java_to updated

**日本語**
- pl2pl に同梱の Java_to は元の `Java_to` より古く、RPoem 向け出力のパスが `{id}` のままでした(RPoem の経路は `:id` 形式だけを解釈)。元の修正(`:id` への変換、PATCH、パス引数名、未移植は 501)を取り込みました。
- RPoem 出力にも本文 64KiB の上限(長さの無い分割送信は 411)と `nosniff` を追加。
- 同じ安全対策を元の `Java_to` にも反映して push(`c6d5830`)。
- 実測(WSL): `/api/users/7` が 501、413、411、`nosniff`、127.0.0.1 のみの待ち受けを確認。Python の通し試験8件(両リポジトリ)、rust-poem 4見本と rpoem 2見本の `cargo check`、java_to の単体43件が成功。VPS には `Java_to` 単体のクローンはなく、pl2pl 内の同梱分が反映先です。

**English**
- The Java_to bundled in pl2pl was older than the original `Java_to`: RPoem output kept `{id}` paths, which the RPoem router does not interpret (only `:id`). The original fixes (`:id` conversion, PATCH, path parameter names, 501 for unported) are now merged in.
- RPoem output also gets the 64 KiB body limit (411 for chunked bodies) and `nosniff`.
- The same safety changes were applied to the original `Java_to` and pushed (`c6d5830`).
- Verified (WSL): `/api/users/7` answers 501; 413, 411, `nosniff` and local-only listening checked. 8 Python end-to-end tests (both repositories), `cargo check` of 4 rust-poem and 2 rpoem samples and 43 java_to unit tests pass. The VPS has no standalone `Java_to` clone; the copy inside pl2pl is what is deployed.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は pl2pl の同梱 `cobol_to` と元の `COBOL_to` の差の確認、RFastAPI・RMojo・RPoRea・Reaxt・RPoem の CI と生成物の安全確認です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: compare the bundled `cobol_to` with the original `COBOL_to`, and check CI and output safety for RFastAPI, RMojo, RPoRea, Reaxt and RPoem. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 同梱の cobol_to を元の COBOL_to にそろえる / Bundled cobol_to synced with COBOL_to

**日本語**
- 同梱の `converters/cobol_to` は元の `COBOL_to` より古く、`AT END … NOT AT END` の不具合修正と Java 出力が入っていませんでした。ソースを取り込みました(依存の版は pl2pl 側のまま)。
- 実測: cobol_to の試験27件成功。WSL で COBOL の見本を rust-axum・rust-poem・rpoem・rporea・fastapi・rfastapi・go の7通りに生成して起動し、呼び出し200・無い名前404・画面200・大きい本文413。Windows の `cargo test` 成功。
- 関連: RPoem(`d7dd42e`)と open-cosmo(`6bbd209`)の CI は以前から整形チェックで失敗していたので直しました(手元の Rust 1.100 で clippy と全試験が成功)。2FastAPI の CI は成功しました。

**English**
- The bundled `converters/cobol_to` was older than `COBOL_to` and lacked the `AT END … NOT AT END` fix and the Java target. The sources are now merged (dependency versions stay as in pl2pl).
- Verified: 27 cobol_to tests pass. On WSL a COBOL sample was generated and run for rust-axum, rust-poem, rpoem, rporea, fastapi, rfastapi and go: call 200, unknown name 404, page 200, large body 413. `cargo test` passes on Windows.
- Related: the CI of RPoem (`d7dd42e`) and open-cosmo (`6bbd209`) had long been failing at the format check; fixed (clippy and all tests pass locally with Rust 1.100). The 2FastAPI CI succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。最初に pl2pl・RPoem・open-cosmo・2RFastAPI の CI を確認。次は RFastAPI・RMojo・RPoRea・Reaxt の生成物の安全確認と、COBOL の Java 出力の通し確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. First check CI of pl2pl, RPoem, open-cosmo and 2RFastAPI. Next: output safety of RFastAPI, RMojo, RPoRea and Reaxt, and an end-to-end check of COBOL's Java output. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done, no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious until permitted.


## 2026-12-04 CI の確認: pl2pl・RPoem・open-cosmo・2RFastAPI が成功 / CI green: pl2pl, RPoem, open-cosmo, 2RFastAPI

**日本語**
- 直近の push の CI がすべて成功: pl2pl(`83b85d3`)、RPoem(`d7dd42e`)、open-cosmo(`6bbd209`)、2RFastAPI(`9229495`)。
- 2RFastAPI の CI は、公開ホイールが旧名のままで失敗していたので、ソースから RFastAPI を作るようにしました。3つの Python の版で Rust の高速部を使った試験33件が成功。
- RFastAPI の新しい版(旧名のホイールを直す)の公開は、本人の許可があるまで行いません。

**English**
- CI for the latest pushes all succeeded: pl2pl (`83b85d3`), RPoem (`d7dd42e`), open-cosmo (`6bbd209`) and 2RFastAPI (`9229495`).
- 2RFastAPI's CI failed because the published wheels still carry the old name, so it now builds RFastAPI from source. 33 tests pass with the Rust backend on three Python versions.
- A new RFastAPI release (to fix the wheel names) is not published without the owner's permission.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は RMojo・RPoRea・Reaxt の生成物の安全確認と、COBOL の Java 出力の通し確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入と RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: output safety of RMojo, RPoRea and Reaxt, and an end-to-end check of COBOL's Java output. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, or publish an RFastAPI release, until permitted.


## 2026-12-04 COBOL の Java 出力サーバーが固まらない・例外に応答する / COBOL Java output server: no hang, errors answered

**日本語**
- 直した内容(COBOL_to と pl2pl 同梱版): プログラムが例外を出すと応答なしで切断していたのを 500 に、30秒で終わらないと 504 に、64KiB 超の本文は 400 から 413 に、応答に nosniff を追加。変換先の説明文の古い「ファイル入出力などは未対応」も直した。
- 実測(Windows・Java 17): 見本20本と無限ループ1本を Java に変換・コンパイルして呼び出し。19本が200、`misc`(CALL の呼び先が未登録)は500、無限ループは504。無い名前404、壊れた本文400、大きい本文413、GET 405、その後も応答。Rust の試験は両方27件成功。
- 注意: 504 の後もそのスレッドは動き続ける。SQL の見本はハンドラ未登録のため SQLCODE=-1。出力内容と Python 版との一致は今回は比べていない。
- 姉妹の確認: 2RPoRea・Reaxt・RMojo・2RFastAPI のコードに 0.0.0.0 の指定は見つからない。RPoRea の 0.0.0.0 は接続元が不明なときの値で待ち受けではない。Reaxt を RPoRea で動かすと本文は 1MiB が上限(コードで確認、今回は実行していない)。

**English**
- Fixed (COBOL_to and the copy bundled in pl2pl): a program exception dropped the connection and now answers 500; a run over 30 s answers 504; a body over 64 KiB answers 413 instead of 400; responses send nosniff. The outdated target description saying file I/O was unsupported is corrected.
- Verified (Windows, Java 17): 20 samples plus one endless loop converted, compiled and called. 19 answer 200, `misc` (unregistered CALL target) 500, the loop 504. Unknown name 404, broken body 400, large body 413, GET 405, and the server keeps answering. 27 Rust tests pass in both copies.
- Note: the thread keeps running after a 504. SQL samples report SQLCODE=-1 without a handler. Output text was not compared with the Python target this time.
- Sister repositories: no 0.0.0.0 setting found in 2RPoRea, Reaxt, RMojo or 2RFastAPI code. The 0.0.0.0 in RPoRea is the unknown-peer value, not a listen address. A Reaxt app on RPoRea limits bodies to 1 MiB (read in code, not run this time).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL の Java 出力と Python 出力の内容の一致確認、COBOL の Rust・Python 出力のサーバーの例外と時間切れの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入と RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: compare COBOL Java output with Python output, and check error and timeout handling of the COBOL Rust and Python servers. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, or publish RFastAPI, until permitted.


## 2026-12-04 COBOL の出力3種の内容比較と RPoem サーバーの例外・時間切れ / COBOL outputs compared; RPoem server errors and timeouts

**日本語**
- 直した内容(COBOL_to と pl2pl 同梱版): COBOL_to が単独で出す RPoem サーバーに、例外は 500、30秒超は 504、全応答に nosniff を追加。変換プログラムは別の実行場所で動かします。
- 実測(Windows): 見本20本の Java 出力と RPoem 出力を Python 出力と比べ、どちらも12本が一致。一致しない8本は、`misc`(CALL の呼び先が未登録で3種とも失敗)と SQL の7本(Java・Rust は DB の実行先が未登録のため SQLCODE=-1 などになり、Python と結果が違う)。無限ループは 504、無い名前404、壊れた本文400、大きい本文413。
- 実測(WSL): `pl2pl web` の COBOL × rpoem・rporea・rust-axum・go は、呼び出し200・無い名前404・画面200・大きい本文413。Rust の試験は両方27件成功。
- 未対応: Java・Rust 出力の SQL を、登録なしで Python 出力と同じ結果にすること。504 の後も処理は止まりません。

**English**
- Fixed (COBOL_to and the copy bundled in pl2pl): the stand-alone RPoem server from COBOL_to now answers 500 on a program panic and 504 after 30 s, and sends nosniff on every response. Converted programs run off the async threads.
- Verified (Windows): Java and RPoem outputs of 20 samples compared with the Python output; 12 match in each. The 8 others are `misc` (unregistered CALL target, fails in all three) and the 7 SQL samples (Java and Rust have no database handler registered, so they report SQLCODE=-1 and differ from Python). Endless loop 504, unknown name 404, broken body 400, large body 413.
- Verified (WSL): `pl2pl web` COBOL with rpoem, rporea, rust-axum and go gives call 200, unknown name 404, page 200, large body 413. 27 Rust tests pass in both copies.
- Unsupported: making SQL in the Java and Rust outputs match Python without registering a handler. Work keeps running after a 504.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Java・Rust 出力の SQL にハンドラを登録した場合の Python との一致確認、open-web-server-wire の非推奨警告(rustls の default_provider)の調査。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入と RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: compare SQL results of the Java and Rust outputs with Python once a handler is registered, and look into the deprecation warning in open-web-server-wire (rustls default_provider). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, or publish RFastAPI, until permitted.


## 2026-12-04 COBOL の Rust 出力の SQL はハンドラ登録で Python と一致 / COBOL SQL in the Rust output matches Python with a handler

**日本語**
- 実測(Windows): Rust 出力に SQLite の実行先を登録すると、SQL の見本7本(sql1〜sql7)の出力がすべて Python 出力と一致。直前の記録の差は、実行先が未登録だったためでした。
- 登録の例を `docs/SQL-HANDLER.md`(pl2pl では `converters/cobol_to/docs/`)に置きました。生成コード自体は変えていません。
- 未確認: Java 出力への実行先の登録(SQLite 用の JDBC ドライバーのダウンロードが必要なため行っていません)。
- 記録: RPoem 版のビルドで、open-web-server-wire に rustls の `ring::default_provider` が非推奨(耐量子の方式に未対応)という警告が出ます。暗号の部品の入れ替えはビルド条件が変わるため、今回は変えていません。
- 前回 push の CI(pl2pl の test)は成功。

**English**
- Verified (Windows): with a SQLite handler registered, the Rust output of all seven SQL samples (sql1 to sql7) matches the Python output. The earlier differences came from the missing handler.
- An example is in `docs/SQL-HANDLER.md` (`converters/cobol_to/docs/` in pl2pl). The generated code is unchanged.
- Unverified: registering a handler in the Java output (it needs downloading a SQLite JDBC driver, which was not done).
- Note: building the RPoem output shows a warning in open-web-server-wire that rustls `ring::default_provider` is deprecated (no post-quantum support). Swapping the crypto provider changes build requirements, so it was left unchanged.
- The CI of the previous push (pl2pl test) succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL 以外の言語の出力の内容比較(Java→各出力、Fortran・C の web 出力)の抜けの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: look for gaps in output comparisons for other languages (Java conversions, Fortran and C web outputs). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡し: 異常終了を成功にしない・大きい出力で落とさない / Bridge: crashes are errors; large output no longer breaks

**日本語**
- 不具合: `pl2pl web` の橋渡しで、元のプログラムがシグナルで落ちても、Rust 系の出力は 200 の成功応答を返していました。また Rust 系は 1MiB を超えて出力するプログラムとの接続を途中で閉じていました。
- 直した内容: シグナルで落ちた場合は、Rust・Go・Python のどの出力も 500 を返します。Rust 系は 1MiB を超えた分を読み捨てます。
- 実測(WSL): C の見本4本(正常・異常終了・終了コード3・約3.6MB出力)を rust-axum・rust-poem・rpoem・rporea・fastapi・go で生成して呼び出し。異常終了はすべて500、他はすべて200で、大きい出力は約1MiBで切れて返ります。pl2pl の試験は成功(単体123件ほか)。
- 残る違い: 終了コードが0以外の場合、Python は `exit`、Go は `error` を応答に入れますが、Rust 系の4つは出力だけを返し、サーバーのログに残します。
- 前回 push の CI は成功。

**English**
- Bug: in the `pl2pl web` bridge, the Rust outputs answered 200 success even when the original program was killed by a signal, and they closed the pipe on programs printing more than 1 MiB.
- Fix: a program killed by a signal now answers 500 in the Rust, Go and Python outputs. The Rust outputs drain whatever exceeds 1 MiB.
- Verified (WSL): four C samples (normal, abort, exit code 3, about 3.6 MB of output) generated and called with rust-axum, rust-poem, rpoem, rporea, fastapi and go. Aborts answer 500, all others 200, and large output is returned cut at about 1 MiB. pl2pl tests pass (123 unit tests and the end-to-end tests).
- Remaining difference: for a non-zero exit code, Python includes `exit` and Go includes `error`, while the four Rust outputs return only the output and log it on the server.
- The CI of the previous push succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust 系4つの橋渡しの応答に、0以外の終了コードを入れること。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: include non-zero exit codes in the responses of the four Rust bridge outputs. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 Rust 系の橋渡しの応答に終了コードを追加 / Exit codes in the Rust bridge responses

**日本語**
- `pl2pl web` の橋渡しで、元のプログラムの終了コードが0以外のとき、rust-axum・rust-poem・rpoem・rporea の応答に `exit` を入れるようにしました(0のときは入れません)。直前の記録の「Rust 系は出力だけを返す」はこれで解消です。
- RPoem 版は応答の定義に番号2の `exit`(int32)を足しています。足すだけなので、既存の呼び出し側はそのまま使えます。
- 実測(WSL): C の見本(正常・異常終了・終了コード3・大きい出力)を4つの backend で呼び出し、正常は `exit` なし、終了コード3は `exit: 3`、異常終了は500、大きい出力は200。COBOL × rpoem・rporea・rust-axum・rust-poem・go も呼び出し200・404・画面200・413。pl2pl の試験は Windows と WSL で成功。
- 残る違い: Python は常に `exit`、Go は `error` の文章で返します。
- 前回 push の CI は成功。

**English**
- In the `pl2pl web` bridge, rust-axum, rust-poem, rpoem and rporea now include `exit` in the response when the original program ends with a non-zero code (omitted for 0). This resolves "the Rust outputs return only the output" from the previous note.
- The RPoem output adds `exit` (int32) as field 2 of the reply. It is an addition only, so existing callers keep working.
- Verified (WSL): C samples (normal, abort, exit code 3, large output) on the four backends give no `exit` for success, `exit: 3` for code 3, 500 for the abort and 200 for large output. COBOL with rpoem, rporea, rust-axum, rust-poem and go gives call 200, 404, page 200 and 413. pl2pl tests pass on Windows and WSL.
- Remaining difference: Python always returns `exit`; Go returns an `error` string.
- The CI of the previous push succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Go の出力の終了コードを他とそろえる(`exit` を足す)ことと、RPoem 版の gRPC での `exit` の確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: add `exit` to the Go output to match the others, and check `exit` over gRPC in the RPoem output. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 RPoem の出力で素の gRPC が通るように修正・Go に exit を追加 / Native gRPC now works in the RPoem output; Go adds exit

**日本語**
- 不具合: `pl2pl web --backend rpoem` の出力は「gRPC / gRPC-web / Connect を1つの口で受ける」と書いていましたが、HTTP/1.1 しか受けておらず、素の gRPC(HTTP/2)はつながりませんでした。HTTP/1.1 と h2c の両方を受けるように直しました。
- Go の出力は、終了コードが0以外のとき `exit` も返します(今までの `error` も残します)。
- 実測(WSL): rpoem の出力で、Connect(JSON)、gRPC-web、素の gRPC(h2c、`grpc-status: 0`)の呼び出しが成功し、終了コード3が `exit` で返ることを確認。64KiB 超の gRPC 要求は HTTP 413。COBOL × rpoem は呼び出し200・404・画面200・413。Go は `exit: 3` と `error` を返し、`go vet` と `gofmt` で指摘なし。pl2pl の試験は Windows と WSL で成功。
- 前回の push の CI: docs-latest は成功、test は確認時点で実行中でした。

**English**
- Bug: the output of `pl2pl web --backend rpoem` claimed to serve gRPC, gRPC-web and Connect on one port, but it only spoke HTTP/1.1, so native gRPC (HTTP/2) could not connect. It now accepts both HTTP/1.1 and h2c.
- The Go output now also returns `exit` for a non-zero exit code (the existing `error` stays).
- Verified (WSL): on the rpoem output, Connect (JSON), gRPC-web and native gRPC (h2c, `grpc-status: 0`) calls succeed and exit code 3 comes back as `exit`. A gRPC request over 64 KiB gets HTTP 413. COBOL with rpoem gives call 200, 404, page 200 and 413. Go returns `exit: 3` and `error`, with no `go vet` or `gofmt` findings. pl2pl tests pass on Windows and WSL.
- CI of the previous push: docs-latest succeeded; test was still running when checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は rust-axum・rust-poem・rporea の出力の説明と実際に受ける通信の食い違いがないかの確認と、試験スクリプト(matrix.sh)への異常終了の項目の追加。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check that the descriptions of the rust-axum, rust-poem and rporea outputs match what they actually serve, and add crash cases to the test script (matrix.sh). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 総当たり試験に異常終了と終了コードの項目を追加 / Matrix test now covers crashes and exit codes

**日本語**
- `scripts/matrix.sh` に、C・C++・Python(と PHP)の異常終了と終了コード3の見本を追加し、500 と `exit: 3` を合格の条件にしました。
- 実測(WSL): C・C++・Python × rust-axum・rust-poem・rpoem・rporea・fastapi・go の18通りがすべて合格。COBOL・Fortran × 同じ6つは従来の項目で合格。
- 説明の確認: 生成コードで gRPC を受けると書いているのは rpoem の出力だけで、直前の修正で実際に通ります。
- 未確認: PHP の項目(試験環境に PHP がありません)、rfastapi の今回の再実行。Python は `print` などの出力が無いファイルは橋渡しの対象になりません。
- 前回 push の CI(test・docs-latest)は成功。

**English**
- `scripts/matrix.sh` now includes crash and exit-code-3 samples for C, C++, Python (and PHP) and requires 500 and `exit: 3`.
- Verified (WSL): all 18 combinations of C, C++ and Python with rust-axum, rust-poem, rpoem, rporea, fastapi and go pass. COBOL and Fortran with the same six pass the existing checks.
- Description check: only the rpoem output states that it serves gRPC, and it does after the previous fix.
- Unverified: the PHP cases (no PHP in the test environment) and rfastapi in this rerun. A Python file with no output statement such as `print` is not bridged.
- The CI of the previous push (test, docs-latest) succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、橋渡しの対象外になったファイルを利用者に知らせる表示の確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check whether users are told about files the bridge skips. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しの対象外ファイルを表示 / The bridge now lists the files it skips

**日本語**
- `pl2pl web` は、橋渡しの対象にできないソース(main の無い C / C++、PROGRAM 文の無い Fortran、単独で終わらない Go、出力の文が無い Python / PHP)を黙って飛ばしていました。件数・ファイル名・理由を表示するようにしました(多い場合は先頭20本)。
- 実測: main の無い C と出力の無い Python を含む例で表示を確認(Windows)。pl2pl の試験は Windows(単体124件ほか)と WSL で成功。
- 注意: main を持たないライブラリ用のソースは、ここに出ても正常な場合があります。Web フレームワークの変換に回る Python / PHP は表示しません。
- 前回 push の CI: docs-latest は成功、test は確認時点で待ち行列でした。

**English**
- `pl2pl web` silently skipped sources it could not bridge (C / C++ without main, Fortran without a PROGRAM statement, Go without a terminating main, Python / PHP with no output statement). It now prints the count, file names and reasons (the first 20 when there are many).
- Verified: the message was checked on a sample with a C file without main and a Python file without output (Windows). pl2pl tests pass on Windows (124 unit tests and the others) and WSL.
- Note: library sources without main may be listed and still be fine. Python / PHP handled by a web framework converter are not listed.
- CI of the previous push: docs-latest succeeded; test was still queued when checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は main の無いライブラリ用 C を橋渡しで一緒にビルドできるか(複数ファイルの C プログラム)の確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check whether multi-file C programs (main plus library sources) build through the bridge. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しで分割された C / C++ がビルドできるように / Split C and C++ programs now build through the bridge

**日本語**
- 不具合: `pl2pl web` の橋渡しは、main のあるファイル1本だけをコンパイルしていたため、関数を別ファイルに分けた C / C++ はリンクに失敗しました。ヘッダーも写していませんでした。
- 直した内容: ヘッダーを写し、main の無いソースを先にコンパイルします。まず main のファイルだけでリンクし、足りないときだけ同じフォルダーのオブジェクトを足します。`-lm` も付けます。
- 実測(WSL): main・分割した関数・別フォルダーのヘッダー・C の関数を呼ぶ C++・コンパイルできないファイルを含む例で、ビルドと実行結果が正しいことを確認。同じ名前の関数を持つファイルがあると `multiple definition` のエラーで止まります(黙って片方を使うことはしません)。C・C++ × 6つの backend の総当たりは合格、pl2pl の試験は Windows(単体125件ほか)と WSL で成功。
- 制限: 別のフォルダーに置いた分割ソース(src/ と lib/ など)はリンクしません。外部ライブラリの指定(`-l`)や Makefile は読みません。重複がある場合は build.sh 全体が止まります。

**English**
- Bug: the `pl2pl web` bridge compiled only the file with main, so C / C++ programs split across files failed to link, and headers were not copied.
- Fix: headers are copied and sources without main are compiled first. The main file is linked alone; only if that fails are the objects from the same folder added. `-lm` is added.
- Verified (WSL): a sample with main, a split function, a header in another folder, a C++ program calling a C function and a file that does not compile builds and prints correct results. A file defining the same function stops the build with `multiple definition` (one copy is never picked silently). The C and C++ matrix over six backends passes; pl2pl tests pass on Windows (125 unit tests and the others) and WSL.
- Limits: split sources in other folders (such as src/ and lib/) are not linked; external libraries (`-l`) and Makefiles are not read; a duplicate stops the whole build.sh.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、分割された Fortran(module)と複数ファイルの Go が橋渡しでビルドできるかの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check whether split Fortran (modules) and multi-file Go build through the bridge. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しで分割された Fortran と Go もビルドできるように / Split Fortran and Go programs build through the bridge

**日本語**
- Fortran: PROGRAM 文の無いファイル(モジュール・副プログラム)を先にコンパイルします。モジュールの依存順は調べず、成功するまで繰り返します。INCLUDE されるファイルも写します。まず本体だけでリンクし、足りないときだけ同じフォルダーのオブジェクトを足します。
- Go: 同じフォルダーの、main を持たない `package main` のファイルを `go build` に一緒に渡します(`_test.go` は除く)。
- 実測(WSL): 依存順がファイル名の順と逆のモジュール2つ・副プログラム・INCLUDE を使う Fortran と、2ファイルの Go が、ビルドでき、結果が正しいことを確認。`build.sh` の2回目も成功。C・Fortran・Go × 6つの backend の総当たり18通りが合格。pl2pl の試験は Windows と WSL で成功(単体126件ほか)。
- 制限: 別のフォルダーに分けたソース、go.mod の下位パッケージ、外部ライブラリは扱いません。
- 前回 push の CI(test)は成功。

**English**
- Fortran: files without a PROGRAM statement (modules, subprograms) are compiled first, repeating until they succeed instead of analysing module order. INCLUDEd files are copied. The main file is linked alone; only if that fails are the objects from the same folder added.
- Go: `package main` files without a main in the same folder are passed to `go build` together (`_test.go` excluded).
- Verified (WSL): a Fortran sample with two modules whose dependency order is the reverse of the file names, a subroutine and an INCLUDE, and a two-file Go program, build and print correct results; running `build.sh` twice works. All 18 matrix combinations of C, Fortran and Go over six backends pass. pl2pl tests pass on Windows and WSL (126 unit tests and the others).
- Limits: sources split across folders, sub-packages under go.mod and external libraries are not handled.
- The CI (test) of the previous push succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、橋渡しの Python / PHP スクリプトが同じフォルダーの別ファイルを読み込む場合の確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check bridged Python / PHP scripts that load other files from the same folder. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しのスクリプトが読み込む別ファイルも写す / Files imported by bridged scripts are copied too

**日本語**
- 不具合: `pl2pl web` の橋渡しは、実行するスクリプトだけを写していたため、同じプロジェクトの別ファイルを `import` する Python は動きませんでした。
- 直した内容: Python の橋渡しがあるときはすべての `.py` を、PHP のときは `.php` と `.inc` を、同じ相対位置に写します。ソース探索から `venv`・`.venv`・`site-packages` を除きます。
- 実測(WSL): 別ファイルと下位パッケージを `import` する Python がビルドでき、正しい出力を返すことを確認。`venv` の中は写りません。Python × 6つの backend の総当たりは合格。pl2pl の試験は Windows(単体127件ほか)と WSL で成功。
- 未確認: PHP の実行(試験環境に PHP が無いため、PHP の総当たりは `build.sh` で失敗します)。スクリプトが読むデータファイルは写しません。
- 前回 push の CI(test)は、確認時点でまだ終わっていませんでした。

**English**
- Bug: the `pl2pl web` bridge copied only the runnable scripts, so Python importing other files of the project failed.
- Fix: when Python is bridged every `.py` is copied, and for PHP every `.php` and `.inc`, keeping relative paths. `venv`, `.venv` and `site-packages` are excluded from source scanning.
- Verified (WSL): a Python script importing a sibling file and a sub-package builds and prints the right output; the `venv` contents are not copied. The Python matrix over six backends passes. pl2pl tests pass on Windows (127 unit tests and the others) and WSL.
- Unverified: running PHP (there is no PHP in the test environment, so the PHP matrix fails at `build.sh`). Data files read by scripts are not copied.
- The CI (test) of the previous push had not finished when checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、橋渡しのスクリプトが相対パスで読むデータファイルの扱いの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check how data files read by relative path in bridged scripts are handled. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しのプログラムが相対パスのデータファイルを読めるように / Bridged programs can read data files by relative path

**日本語**
- 不具合: `pl2pl web` の橋渡しでは、元のプログラムがサーバーのフォルダーを作業場所にして動くため、ソースの隣に置いたデータファイルを開けませんでした。
- 直した内容: `bin/名前` を小さな起動スクリプトにし、元のソースがある場所(`legacy/…`)を作業場所にして実行します(コンパイル結果は `bin/名前.bin`)。`txt`・`csv`・`tsv`・`dat`(1MiB 以下)は自動で写し、個数を表示します。
- 注意: 秘密が入りやすい `json`・`.env` などは写しません。必要なら `legacy/` の同じ場所へ手で置いてください。プログラムが相対パスで書き出すファイルも `legacy/` の下にできます。
- 実測(WSL): 空白を含むフォルダーの C・Python と、Go がデータファイルを読めること、別の場所から起動しても同じ結果になること、`.env` が写らないことを確認。C・C++・Fortran・Go・Python × 6つの backend の総当たり30通りが合格。pl2pl の試験は Windows と WSL で成功。
- 未確認: PHP の実行(試験環境に PHP が無い)、今回の push の CI。

**English**
- Bug: in the `pl2pl web` bridge the original program ran with the server folder as its working directory, so it could not open data files kept next to its source.
- Fix: `bin/name` is now a small launcher that runs from the folder of the original source (`legacy/…`); compiled output is `bin/name.bin`. `txt`, `csv`, `tsv` and `dat` files up to 1 MiB are copied automatically and counted in the output.
- Note: files likely to hold secrets such as `json` and `.env` are not copied; place them by hand at the same path under `legacy/` if needed. Files a program writes by relative path also end up under `legacy/`.
- Verified (WSL): C and Python in a folder with a space in its name, and Go, read their data files; the result is the same when started from another directory; `.env` is not copied. All 30 matrix combinations of C, C++, Fortran, Go and Python over six backends pass. pl2pl tests pass on Windows and WSL.
- Unverified: running PHP (no PHP in the test environment) and the CI of this push.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は、橋渡しの出力の README に使い方(build.sh、作業場所、写るファイル)を書き出すこと。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: write usage notes (build.sh, working directory, copied files) into a README in the bridge output. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 橋渡しの出力に README を追加・標準入力を引き継がない / Bridge output gets a README; stdin is no longer inherited

**日本語**
- 追加: `pl2pl web` の橋渡しの出力に `legacy/README.md` を書き出します(起動の手順、呼び方、応答、プログラムの一覧、作業場所と写るファイル)。
- 直した不具合: Rust と Python の橋渡しは、サーバーの標準入力を呼び出すプログラムに引き継いでいました。空の入力にしました(Go はもともと空)。
- 実測(WSL): rust-axum・rporea・fastapi・go の4つで、README に書いた起動と `curl` の手順どおりに呼び出しが成功し、標準入力が空であることを確認。C・Python × 6つの backend の総当たりは合格、pl2pl の試験は Windows と WSL で成功。
- 未確認: rust-poem・rpoem・rfastapi の README の手順そのもの、PHP の実行。

**English**
- Added: the `pl2pl web` bridge output now writes `legacy/README.md` (how to start and call it, replies, the program list, working directory and copied files).
- Fixed: the Rust and Python bridges passed the server's stdin to the called programs. They now get empty input (Go already did).
- Verified (WSL): on rust-axum, rporea, fastapi and go, following the README's start command and `curl` call works, and stdin is empty. The C and Python matrix over six backends passes; pl2pl tests pass on Windows and WSL.
- Unverified: following the README steps on rust-poem, rpoem and rfastapi, and running PHP.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL の web 出力にも同じような使い方の説明があるかの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check that the COBOL web output has similar usage notes. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-04 COBOL の web 出力の README を実際の手順に / COBOL web output README now matches the real steps

**日本語**
- 不具合: `pl2pl web` の COBOL 出力の README は変換器のままで、起動手順が無く、rust-axum を選んでも「rust-poem」と書かれていました。
- 直した内容: 選んだ backend の起動手順、呼び方、応答、プログラムの一覧(EXEC SQL を使う場合はその注意)に書き直します。
- 実測(WSL): rust-axum・rust-poem・rpoem・rporea・fastapi・rfastapi・go の7つで、README の起動と `curl` の手順どおりに呼び出しが成功。pl2pl の試験は Windows と WSL で成功。
- 未確認: SQL の注意文が出る例での表示、今回の push の CI。

**English**
- Bug: the README of the `pl2pl web` COBOL output was the converter's own, with no start steps, and said "rust-poem" even for rust-axum.
- Fix: it is rewritten with the start steps of the chosen backend, how to call it, replies and the program list (plus a note when programs use EXEC SQL).
- Verified (WSL): on rust-axum, rust-poem, rpoem, rporea, fastapi, rfastapi and go, following the README's start command and `curl` call works. pl2pl tests pass on Windows and WSL.
- Unverified: the SQL note on a sample that uses it, and the CI of this push.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Java の web 出力(java_to)の README が実際の手順と合っているかの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check that the README of the Java web output (java_to) matches the real steps. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 Java の変換: 出力に README・未移植の Poem ルートは 501 / Java conversion: output README; unported Poem routes answer 501

**日本語**
- 不具合: `--target rust-poem` の出力は、本体を移植できなかったルートでも 200 の成功応答(`todo`)を返していました。501 を返すように直しました(rpoem はもともと 501)。
- 追加: 出力に `README.md`(起動手順、待ち受け、手作業が要る箇所の数、ルート一覧)を書き出します。java_to と pl2pl 同梱版の両方です。
- 実測(WSL): Spring の見本で、fastapi・rfastapi は README の手順どおりに起動して 200、rust-poem・rpoem は起動して未移植の一覧ルートが 501。見本4種(JAX-RS・Servlet・Spark・Spring)の rust-poem・rpoem 出力はすべて `cargo check` が成功。java_to の試験は両方44件成功。
- 注意: Rust 向けの出力は骨組みで、単純な return 以外の本体は手で移植が必要です。
- CI: 1回、macOS の実行機が割り当てられず `test` が失敗扱いになりました(コードの失敗ではありません)。その次の push は3つの OS で成功しています。

**English**
- Bug: the `--target rust-poem` output answered 200 success (with `todo`) even for routes whose bodies were not ported. It now answers 501 (rpoem already did).
- Added: the output now includes `README.md` (start steps, listen address, number of places needing manual work, route list), in both java_to and the copy bundled in pl2pl.
- Verified (WSL): on the Spring sample, fastapi and rfastapi start by following the README and answer 200; rust-poem and rpoem start and the unported list route answers 501. The rust-poem and rpoem outputs of all four samples (JAX-RS, Servlet, Spark, Spring) pass `cargo check`. 44 java_to tests pass in both copies.
- Note: Rust outputs are skeletons; bodies beyond simple returns need manual porting.
- CI: one `test` run was marked failed because a macOS runner was never assigned (not a code failure). The next push succeeded on all three systems.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は 2Poem など他の変換経路で、未移植の処理が成功応答になっていないかの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check that other conversion paths such as 2Poem do not answer success for unported code. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 2Poem の出力を安全側に: 未移植は 501・ローカル待ち受け・本文の上限 / Safer 2Poem output: 501 when unported, local bind, body limit

**日本語**(`pl2pl web` の Python → Poem / RPoem 経路は 2Poem を使います)
- 不具合: 2Poem の出力は、移植できていないルートにも 200 の成功応答を返し、`0.0.0.0` で待ち受け、本文の上限がありませんでした。DB エラーの中身も応答に出ていました。
- 直した内容: 未移植のルート(画面の骨組みを含む)は 501、待ち受けは `127.0.0.1`、本文は 64KiB まで(超過 413)、`nosniff` を付け、DB エラーの詳細はサーバーのログだけに出します。
- 実測(WSL): 見本4つ × poem・rpoem の8通りがビルド・起動し、`127.0.0.1` で待ち受け。未移植の `/hello` は 501、大きい本文は一致するルートで 413。2Poem の試験は35件成功(Windows)。
- 注意: rpoem の出力では、存在しないパスやメソッドは上限の確認の前に 404 / 405 になります。DB を使う見本の実行は確認していません。

**English** (the Python to Poem / RPoem path of `pl2pl web` uses 2Poem)
- Bug: 2Poem outputs answered 200 success for unported routes, listened on `0.0.0.0`, had no body limit and put database error details into responses.
- Fix: unported routes (view skeletons included) answer 501, the server listens on `127.0.0.1`, bodies are limited to 64 KiB (413), `nosniff` is sent, and database error details go only to the server log.
- Verified (WSL): all eight combinations of the four examples with poem and rpoem build, start and listen on `127.0.0.1`. The unported `/hello` answers 501 and a large body gets 413 on a matching route. 35 2Poem tests pass (Windows).
- Note: in the rpoem output, unknown paths or methods answer 404 / 405 before the size check. Running the database examples was not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`2Poem`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は 2Poem と Java_to の CI の確認と、2FastAPI の出力の未移植の応答の確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `2Poem` and `runo` and read the end of `runo/PORTING.md`. Next: check the CI of 2Poem and Java_to, and how 2FastAPI outputs answer unported code. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 CI の結果と 2FastAPI の未変換部分の確認 / CI results; how 2FastAPI treats unconverted code

**日本語**
- CI: pl2pl の `test`(`6ee0c45`)は成功。2Poem(`81762a5`)は、生成した Rust(Poem・RPoem)のビルドの検査と、Linux・Windows・macOS の試験が成功し、macOS の1件だけ確認時点で待ち行列でした。Java_to には試験の CI がありません(文書の同期だけ)。
- 2FastAPI の確認(WSL): 変換できない呼び出し(例 `render_template_string`)がある Flask の見本では、行番号つきの警告が出て、その呼び出しは出力にそのまま残ります。偽の成功応答に置き換えることはしません。`app.run()` は `uvicorn.run(app)`(既定は `127.0.0.1`)になります。コードは変えていません。
- 未確認: 残った呼び出しが実行時に実際どの応答になるかは、今回は起動して確かめていません。

**English**
- CI: the pl2pl `test` run (`6ee0c45`) succeeded. For 2Poem (`81762a5`) the compile checks of the generated Rust (Poem and RPoem) and the Linux, Windows and macOS tests succeeded; one macOS job was still queued when checked. Java_to has no test workflow (documentation sync only).
- 2FastAPI check (WSL): for a Flask sample with a call it cannot convert (such as `render_template_string`), warnings with line numbers are printed and the call stays in the output as written; it is not replaced with a fake success. `app.run()` becomes `uvicorn.run(app)` (listening on `127.0.0.1` by default). No code was changed.
- Unverified: the actual response of the leftover call at run time (the app was not started this time).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`2Poem`、`2FastAPI`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Java_to に試験の CI を追加すること。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `2Poem`, `2FastAPI` and `runo` and read the end of `runo/PORTING.md`. Next: add a test workflow to Java_to. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 Java_to に試験の CI を追加 / Added a test workflow to Java_to

**日本語**
- 追加: Java_to(`.github/workflows/test.yml`)に、push・PR・毎日の試験を入れました。単体試験(Linux・Windows・macOS)、変換した FastAPI アプリの通し試験、見本4種の rust-poem・rpoem 出力のビルド検査です。
- 実測: 初回の実行(`34a4d65` の次の `3e57eff`)で5つのジョブがすべて成功。手元(WSL)でも通し試験8件と8通りのビルド検査が成功。
- 整理: Java_to と pl2pl で誤って管理されていた Python のキャッシュファイルを、管理から外しました。
- 2Poem の前回の CI は、残っていた macOS の分も含めて成功。

**English**
- Added a test workflow to Java_to (`.github/workflows/test.yml`) on push, PR and daily: unit tests (Linux, Windows, macOS), end-to-end tests of the converted FastAPI apps, and compile checks of the rust-poem and rpoem outputs of the four samples.
- Verified: all five jobs of the first run (`3e57eff`) succeeded. Locally (WSL) the 8 end-to-end tests and 8 compile checks also pass.
- Cleanup: Python cache files that were tracked by mistake in Java_to and pl2pl are no longer tracked.
- The previous 2Poem CI succeeded, including the remaining macOS job.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`Java_to`、`2Poem`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to にも同じ試験の CI があるかの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `Java_to`, `2Poem` and `runo` and read the end of `runo/PORTING.md`. Next: check whether COBOL_to has a similar test workflow. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 COBOL_to に出力の通し比較と試験の CI / COBOL_to gets an output comparison and a test workflow

**日本語**
- COBOL_to(`cb99513`)に `tests/run-e2e.sh` と試験の CI を追加。見本を Python・Rust・Java へ変換して実行し、Python の出力と比べる(SQL の見本と misc は比較しない)。
- 結果: 手元(Windows)で単体27件と比較24件がすべて成功。CI は通し比較・RPoem 出力のビルド検査・Linux と Windows の単体試験が成功。macOS の単体試験は実行待ちで未確認。
- 前回の pl2pl の CI(`f4c60e1`)は成功。

**English**
- COBOL_to (`cb99513`) gained `tests/run-e2e.sh` and a test workflow: samples are converted to Python, Rust and Java, run, and compared with the Python output (SQL samples and misc are not compared).
- Results: 27 unit tests and 24 comparisons pass locally (Windows). In CI the comparison, the RPoem build check and the Linux and Windows unit tests pass; the macOS unit job is still queued and unverified.
- The previous pl2pl CI run (`f4c60e1`) succeeded.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`COBOL_to`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to の macOS の CI の確認と、Fortran・C の web 出力の抜けの確認。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: check the COBOL_to macOS CI job and look for gaps in the Fortran and C web outputs. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 web 出力の総当たりを CI に追加し PHP を確認 / Web output matrix in CI; PHP verified

**日本語**
- `.github/workflows/web-matrix.yml` を追加(`25ff85d`)。C・C++・Fortran・COBOL・Go・PHP・Python × rust-axum・rust-poem・rpoem・rporea・fastapi・rfastapi・go の生成物をビルド・起動して応答を確かめる(関連するソースの push と毎日)。
- 初回の結果: 49通りすべて成功、失敗0・省略0。
- PHP の橋渡しは、これまで手元に PHP が無く未確認でした。GitHub の実行環境に最初から入っている PHP 8.3.6 で確認できました(手元には何も導入していません)。異常終了は 500、終了コード3は `"exit":3` を含む 200 です。
- 確かめた内容は小さな見本での起動と応答です。大きな実プログラムの動作は保証しません。

**English**
- Added `.github/workflows/web-matrix.yml` (`25ff85d`): builds and starts the output for C, C++, Fortran, COBOL, Go, PHP and Python with rust-axum, rust-poem, rpoem, rporea, fastapi, rfastapi and go, and checks the responses (on relevant pushes and daily).
- First run: all 49 combinations pass, no failures or skips.
- The PHP bridge was unverified because PHP was not installed locally. It is now verified with PHP 8.3.6, preinstalled on the GitHub runner (nothing was installed locally). A crash gives 500 and exit code 3 gives 200 with `"exit":3`.
- This checks start-up and responses with small samples; it does not guarantee large real programs.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`COBOL_to`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to の macOS の CI の確認(実行機の割り当て待ちで再実行中)と、総当たりに Java と Web フレームワークの変換出力を加えること。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: check the COBOL_to macOS CI job (rerun waiting for a runner) and add Java and web-framework conversions to the matrix. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 Java の変換で RPOEM_DIR を反映し、総当たりに追加 / RPOEM_DIR honoured for Java; Java added to the matrix

**日本語**
- 修正(`8494bf0`): `pl2pl web --backend rpoem` で Java を変換すると `RPOEM_DIR` が無視され、`../RPoem` が書かれていました。java_to と 2poem へ `--rpoem-path` として渡すようにしました(2poem の出力は今回未実行)。
- Java / Python は rust-axum を選ぶと Poem、rporea を選ぶと RPoem で出力されます。実行時にその注意を表示するようにしました。
- `scripts/matrix-java.sh` を追加。Java の見本4種(spring・jaxrs・servlet・spark)× 6出力先を起動し、無い URL が 404、実在するルートへの 100KB の本文が 413 になることを確認します。
- 結果: 手元(WSL)で24通りすべて成功、単体128件成功。CI の web-matrix(言語の総当たりと Java)も成功。
- 補足: RPoem の出力は、無い URL への大きい本文には本文を調べず 404 を返します。確認していないこと: 各ルートの応答の中身。

**English**
- Fixed (`8494bf0`): converting Java with `pl2pl web --backend rpoem` ignored `RPOEM_DIR` and wrote `../RPoem`. It is now passed to java_to and 2poem as `--rpoem-path` (the 2poem output was not run this time).
- For Java and Python, rust-axum emits Poem and rporea emits RPoem; pl2pl now says so when run.
- Added `scripts/matrix-java.sh`: starts the four Java samples (spring, jaxrs, servlet, spark) with six backends and checks 404 for an unknown URL and 413 for a 100 KB body on a real route.
- Results: all 24 combinations and 128 unit tests pass locally (WSL); the web-matrix CI (languages and Java) succeeds.
- Note: the RPoem output answers 404 without checking the body size for unknown URLs. Not checked: the response content of each route.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`2Poem`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Python(Flask・Django)の web 出力を起動まで確かめる総当たり。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `2Poem` and `runo` and read the end of `runo/PORTING.md`. Next: a matrix that starts the Python (Flask, Django) web outputs. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 Python の変換出力に本文の上限と nosniff、総当たりを追加 / Safety defaults for Python outputs and a Python matrix

**日本語**
- 確認で見つかった不足: 2FastAPI が出す FastAPI / RFastAPI のアプリに、本文の上限と `nosniff` がありませんでした(100KB の本文が 200)。
- 2FastAPI(`2460f6e`)で修正。本文は 64KiB まで(超過は 413、分割送信も同じ)、`nosniff` を付ける。大きいアップロードは環境変数 `MAX_BODY` で変えられます。入口の最上位に `app = FastAPI(...)` が無い場合は追加せず警告します。試験は WSL で73件成功。
- pl2pl(`10349ae`)に `scripts/matrix-python.sh` を追加。Flask と Django の小さな見本 × 6出力先で、`/hello`・`/add/4` の応答と 100KB の本文の 413 を確認します。手元で12通り、CI(web-matrix)は全ステップ成功。
- 未確認: 2FastAPI の CI の macOS の一部は実行待ち。RFastAPI の出力は拡張を使わず FastAPI として起動して確認。Flask の POST の例は Poem / RPoem では未移植の 501 です。

**English**
- Gap found: the FastAPI / RFastAPI apps emitted by 2FastAPI had no body limit and no `nosniff` (a 100 KB body returned 200).
- Fixed in 2FastAPI (`2460f6e`): bodies up to 64 KiB (413, chunked too) and `nosniff`; set `MAX_BODY` for larger uploads. Without a top-level `app = FastAPI(...)` nothing is added and a warning is reported. 73 tests pass on WSL.
- Added `scripts/matrix-python.sh` to pl2pl (`10349ae`): small Flask and Django samples with six backends, checking `/hello`, `/add/4` and 413 for a 100 KB body. All 12 pass locally and every step of the web-matrix CI succeeds.
- Unverified: some macOS jobs of the 2FastAPI CI are still queued. The RFastAPI output was started as plain FastAPI, without the extension. The Flask POST example is unported (501) with Poem / RPoem.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`2FastAPI`、`2Poem`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は 2FastAPI の残りの CI の確認と、Python の web 出力の使い方の README を pl2pl が書くようにすること。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `2FastAPI`, `2Poem` and `runo` and read the end of `runo/PORTING.md`. Next: check the remaining 2FastAPI CI jobs and make pl2pl write a README for Python web outputs. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 FastAPI の最新版の不具合を回避、Python 出力に README / Work around the latest FastAPI breakage; README for Python outputs

**日本語**
- CI が突然失敗。原因は上流の `opentelemetry-api` 1.46.0 で、最新の FastAPI のアプリが全リクエストで 500 になっていました(WSL で再現。1.45.0 では 200)。
- 生成する `requirements.txt` と CI に `opentelemetry-api!=1.46.0` を追加(pl2pl `b3f46e9`、Java_to・COBOL_to・2FastAPI も同じ修正)。生成した `requirements.txt` から新しい環境に入れて起動し、200 を確認。**すでに生成したアプリはこの1行を手で足してください。**
- `pl2pl web` の Python 出力に、起動手順の README.md を書くようにした(`dbd9a1a`)。2FastAPI が保護を足せなかった場合は「上限なし」と明記します。
- 結果: pl2pl の試験と web-matrix の CI は成功。手元の単体試験は pl2pl 129件、COBOL_to 27件、Java_to 44件、2FastAPI 73件が成功。Java_to の CI は成功。
- 未確認: COBOL_to と 2FastAPI の CI は実行待ち。RFastAPI 本体の CI への影響と、PyPI の rfastapi を入れた状態の起動。

**English**
- CI suddenly failed. Cause: upstream `opentelemetry-api` 1.46.0 made every request to a recent FastAPI app return 500 (reproduced on WSL; 200 with 1.45.0).
- Added `opentelemetry-api!=1.46.0` to generated `requirements.txt` files and CI (pl2pl `b3f46e9`; same fix in Java_to, COBOL_to and 2FastAPI). A fresh environment installed from a generated `requirements.txt` starts and returns 200. **Add that line by hand to apps generated earlier.**
- `pl2pl web` now writes a README.md with start steps for Python outputs (`dbd9a1a`), stating "no limit" when 2FastAPI could not add the protection.
- Results: the pl2pl test and web-matrix CI succeed. Local unit tests: pl2pl 129, COBOL_to 27, Java_to 44, 2FastAPI 73 pass. Java_to CI succeeds.
- Unverified: COBOL_to and 2FastAPI CI runs are queued; the effect on RFastAPI's own CI; starting with rfastapi installed from PyPI.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`COBOL_to`、`2FastAPI`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to・2FastAPI の CI の確認と、RFastAPI の CI への影響の確認(公開はしない)。opentelemetry-api が直ったら除外の指定は残しても無害です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to`, `2FastAPI` and `runo` and read the end of `runo/PORTING.md`. Next: check the COBOL_to and 2FastAPI CI runs and the effect on RFastAPI's CI (do not publish). The exclusion is harmless to keep after opentelemetry-api is fixed. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 FastAPI 不具合の回避を RFastAPI・2RFastAPI にも反映 / The FastAPI workaround applied to RFastAPI and 2RFastAPI

**日本語**
- RFastAPI(`6cfc565`)と 2RFastAPI(`c668bcb`)の依存指定と CI にも `opentelemetry-api!=1.46.0` を追加(RFastAPI の公開はしていないので、公開済みの版は変わりません)。
- 2RFastAPI の試験は、RFastAPI をソースから入れた新しい環境で33件成功。
- CI: pl2pl・COBOL_to・Java_to・2FastAPI・2RFastAPI と RFastAPI の compat が成功。COBOL_to と 2FastAPI の前回の失敗は macOS の実行機が割り当てられなかったためで、再実行で成功しました。
- 未確認: RFastAPI の mojo の CI は実行待ち。

**English**
- Added `opentelemetry-api!=1.46.0` to the dependencies and CI of RFastAPI (`6cfc565`) and 2RFastAPI (`c668bcb`). RFastAPI was not released, so published versions are unchanged.
- 2RFastAPI's 33 tests pass in a fresh environment with RFastAPI built from source.
- CI: pl2pl, COBOL_to, Java_to, 2FastAPI, 2RFastAPI and RFastAPI's compat succeed. The earlier COBOL_to and 2FastAPI failures were macOS runners never being acquired; reruns succeeded.
- Unverified: RFastAPI's mojo CI is still queued.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`RFastAPI`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は RFastAPI の mojo の CI の確認と、pl2pl の次の未確認項目(Java COBOL の SQL は JDBC の取得が必要なので除く)。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RFastAPI` and `runo` and read the end of `runo/PORTING.md`. Next: check RFastAPI's mojo CI and pick the next unverified pl2pl item (Java COBOL SQL needs a JDBC download, so skip it). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 画面なし出力の不具合を修正、DB と画面の指定を総当たり / Fixed no-frontend outputs; database and frontend options tested

**日本語**
- 修正(`b3fa1dd`): `--frontend none` の出力で、ページの取得が FastAPI / RFastAPI は 500、RPoem は 400 でした。404 になるようにしました。
- `scripts/matrix.sh` に `-x`(追加の指定)を追加し、web-matrix の CI に C と COBOL の「`--db postgres --frontend none`」と「`--db sqlite`」を追加。手元では `--db mysql` も確認しました。
- 結果: CI は113通りすべて成功(失敗0)。単体試験129件と pl2pl の試験の CI も成功。RFastAPI の mojo の CI も成功しました。
- 確認していないこと: DB の指定は骨組み(スキーマ例と依存の追加)までで、実際の DB への接続は試していません。

**English**
- Fixed (`b3fa1dd`): with `--frontend none`, fetching a page returned 500 on FastAPI / RFastAPI and 400 on RPoem; both now return 404.
- Added `-x` (extra options) to `scripts/matrix.sh` and added `--db postgres --frontend none` and `--db sqlite` runs for C and COBOL to the web-matrix CI. `--db mysql` was also checked locally.
- Results: all 113 combinations pass in CI (no failures); 129 unit tests and the pl2pl test CI succeed. RFastAPI's mojo CI also succeeded.
- Not checked: the database option only adds scaffolding (example schema and dependencies); no real database connection was made.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は pl2pl の未確認項目の洗い出し(go 出力の Java・Web フレームワーク未対応、Ruby・Perl は検出のみ)。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: review pl2pl's unverified items (no go output for converted Java and web frameworks; Ruby and Perl are detected only). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 依存と Actions の版を更新、リリース用ビルドを確認 / Dependencies and action versions updated; release build checked

**日本語**
- 依存更新の PR(open-cpu、まとめ更新)が失敗していたのは、PR の土台が古く、ファイルの並び順をそろえる修正より前だったためと判断。main で `cargo update` し直して反映(`dc112b5`)。Actions も checkout v7・setup-python v7・upload-artifact v7・download-artifact v8 に更新。
- リリース用の通し(手動実行。公開はしない)が、更新前も更新後も成功。Windows(x64・arm64)・Linux(amd64・arm64)・macOS(arm64・x64)でインストーラーの作成と導入・実行の確認を含みます。
- 結果: pl2pl の試験・audit・web-matrix(113通り)も成功。単体試験は 129・27・44件。
- 残り: 古い「url を 2.5.9 に更新」の PR が8件開いたままです。main の Cargo.lock に url は含まれていないので不要と思われますが、閉じていません。

**English**
- The failing dependency PRs (open-cpu and the grouped update) were most likely stale: their base predates the fix that sorts file order. Re-ran `cargo update` on main (`dc112b5`) and bumped actions to checkout v7, setup-python v7, upload-artifact v7 and download-artifact v8.
- The release workflow (manual run, nothing published) succeeds both before and after the update, including building and installing/running the installers on Windows (x64, arm64), Linux (amd64, arm64) and macOS (arm64, x64).
- Results: the pl2pl test, audit and web-matrix (113 combinations) succeed; unit tests 129, 27 and 44.
- Remaining: eight old "bump url to 2.5.9" PRs are still open. main's Cargo.lock files do not contain url, so they appear unnecessary, but they were not closed.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to・Java_to・2FastAPI に溜まった依存更新の確認。pl2pl の古い url の PR(1〜8番)を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check pending dependency updates in COBOL_to, Java_to and 2FastAPI. Whether to close pl2pl's old url PRs (1-8) is the owner's decision. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 変換器の各リポジトリの依存と Actions を更新 / Dependencies and actions updated in the converter repositories

**日本語**
- COBOL_to(`828e70b`)・Java_to(`04e9277`)・2Poem(`fdf2879`)・2FastAPI(`39091f1`)の Actions の版を更新し、COBOL_to と Java_to は `cargo update` も反映。単体試験は 27・44件成功。4リポジトリに未対応の Dependabot 警告はありません(確認時点)。
- Java_to のリリース用の通し(手動実行、公開しない)は全 OS 成功。COBOL_to の試験の CI も成功。
- 未確認: macOS の実行機の順番待ち(COBOL_to のリリース用ビルドの macOS、Java_to の試験・2Poem・2FastAPI の CI の macOS の一部)。それ以外の OS で失敗は出ていません。
- COBOL_to にも古い「url を 2.5.9 に更新」の PR が開いたままです(閉じていません)。

**English**
- Updated action versions in COBOL_to (`828e70b`), Java_to (`04e9277`), 2Poem (`fdf2879`) and 2FastAPI (`39091f1`), plus `cargo update` in COBOL_to and Java_to. Unit tests: 27 and 44 pass. None of the four repositories had open Dependabot alerts at the time of checking.
- Java_to's release workflow (manual run, nothing published) succeeds on all OSes. The COBOL_to test CI succeeds.
- Unverified: jobs waiting for macOS runners (the macOS part of the COBOL_to release build and some macOS jobs of the Java_to, 2Poem and 2FastAPI CI). No failures on other OSes.
- COBOL_to also still has old "bump url to 2.5.9" PRs open (not closed).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`COBOL_to`、`Java_to`、`2Poem`、`2FastAPI`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は macOS の実行待ちだった CI の結果確認(実行機が割り当てられず失敗していれば失敗ジョブを再実行)。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to`, `Java_to`, `2Poem`, `2FastAPI` and `runo` and read the end of `runo/PORTING.md`. Next: check the CI jobs that were waiting for macOS runners (rerun failed jobs if a runner was never acquired). Whether to close the old url PRs is the owner's decision. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 macOS 待ちだった CI の結果 / Results of the macOS-queued CI runs

**日本語**
- 成功: COBOL_to のリリース用ビルド(公開しない手動実行)、Java_to の試験、2FastAPI の CI。依存と Actions の更新後、macOS を含めて通りました。
- 2Poem の CI は macOS の Python 3.12 の1ジョブだけ、実行機が割り当てられず失敗扱い。再実行して順番待ち(未確認)。ほかの全ジョブは成功。
- コードの変更はありません。

**English**
- Succeeded: the COBOL_to release build (manual run, nothing published), the Java_to tests and the 2FastAPI CI, including macOS, after the dependency and action updates.
- In the 2Poem CI only the macOS Python 3.12 job failed because no runner was acquired. It was rerun and is still queued (unverified); all other jobs succeeded.
- No code changes.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`、`2Poem`、`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は 2Poem の CI(実行 47409007605)の macOS の再実行結果の確認。pl2pl と COBOL_to の古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `2Poem` and `runo` and read the end of `runo/PORTING.md`. Next: check the rerun of the macOS job in the 2Poem CI (run 47409007605). Whether to close the old url PRs in pl2pl and COBOL_to is the owner's decision. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 Ruby と Perl のスクリプトを呼べるように / Plain Ruby and Perl scripts can now be called

**日本語**
- `pl2pl web` の橋渡しに Ruby と Perl を追加(`ca975eb`・`14e1fcc`)。**書き換えずに** `ruby` / `perl` でそのまま実行し、標準出力と終了コードを返します。Rust などへの変換ではありません。これまでの「Ruby・Perl は検出のみ」はこの範囲で変わりました。
- 対象: 字下げ無しの出力(`puts`・`print`・`say` など)があるファイル。同じフォルダーの `.rb`・`.pm` は読み込み用に写し、Perl には `-I.` を付けます。実行する環境に ruby / perl が必要です。
- 対象外: Web フレームワーク(Sinatra・Rails・Rack・Mojolicious・Dancer・Catalyst・Plack・CGI)を使うファイル。理由を表示します。出力の形が Perl でない `.pl`(Prolog など)も呼び出し先にしません。
- 結果: 単体試験130件成功。web-matrix の CI は127通りすべて成功(Ruby 3.2.3・Perl 5.38.2 を含む各7出力先)。手元の Ruby の総当たりは WSL に ruby が無いため未実施で、CI で確認しました。
- 判定は簡単な目印によるもので、すべての書き方を正しく振り分けるとは限りません。

**English**
- Added Ruby and Perl to the `pl2pl web` bridge (`ca975eb`, `14e1fcc`). They run **unchanged** with `ruby` / `perl`, returning stdout and the exit code; nothing is converted to Rust. This changes the earlier "Ruby and Perl are detected only" within this scope.
- Included: files with unindented output (`puts`, `print`, `say` and so on). Neighbouring `.rb` and `.pm` files are copied for loading, and Perl gets `-I.`. ruby / perl must be installed where the app runs.
- Excluded: files using web frameworks (Sinatra, Rails, Rack, Mojolicious, Dancer, Catalyst, Plack, CGI), with the reason shown. `.pl` files without Perl-style output (such as Prolog) are not made callable.
- Results: 130 unit tests pass; all 127 combinations of the web-matrix CI pass, including Ruby 3.2.3 and Perl 5.38.2 with seven backends each. The Ruby matrix was not run locally (no ruby in WSL); it was verified in CI.
- Detection relies on simple markers and may not classify every style correctly.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は pl2pl の試験の CI(`14e1fcc`)の確認と、他の未対応(Java・Web フレームワークの go 出力)の検討。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the pl2pl test CI (`14e1fcc`) and consider other gaps (go output for converted Java and web frameworks). Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 ヘルプに go と橋渡しの対象を追記 / Help now lists the go backend and the bridge

**日本語**
- `pl2pl --help` の web の説明に、`go` の出力先と、書き換えずに呼ぶ橋渡しの対象(C/C++/Fortran/Go/Python/PHP/Ruby/Perl)を追記(`27bee50`)。Java・Web フレームワークの go 出力は未実装のままです。
- 単体試験130件と試験の CI は成功。説明文だけの変更です。web-matrix はこの記録の時点では実行中(未確認)。

**English**
- The `web` section of `pl2pl --help` now lists the `go` backend and the languages called unchanged by the bridge (C/C++/Fortran/Go/Python/PHP/Ruby/Perl) (`27bee50`). Go output for converted Java and web frameworks is still not implemented.
- 130 unit tests and the test CI pass; this is a text-only change. The web-matrix run was still in progress (unverified) when this was written.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は web-matrix(`27bee50`)の結果確認と、残る未対応(Java・Web フレームワークの go 出力)の検討。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the web-matrix run for `27bee50` and consider the remaining gap (go output for converted Java and web frameworks). Whether to close the old url PRs is the owner's decision. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 追加の通し試験の確認と COBOL+JCL の CI / Extra end-to-end checks and COBOL + JCL in CI

**日本語**
- WSL(Ubuntu-24.04)で確認: OpenMP 変換の結果一致、COBOL+JCL の実行(`RECORDS=0003`)、cport の実行、kokkos・gpu の出力生成、doctor。前回の web-matrix(`27bee50`)も成功。
- これまで COBOL+JCL の実行は PR とリリース時だけだったので、push のたびの試験の CI(ubuntu-latest)に追加(`40c5187`)。最初の版は改行の誤りで失敗し、`7ee1be1` で直して成功を確認。
- 未確認: Numba で同じ結果になるかの確認(numba の導入が必要なので今回は行っていない)、Kokkos の実ビルド(取得とビルドが必要)。kokkos と gpu は出力の生成だけを確認。

**English**
- Verified on WSL (Ubuntu-24.04): identical results for the OpenMP conversion, COBOL + JCL execution (`RECORDS=0003`), running the cport output, generating kokkos and gpu outputs, and doctor. The previous web-matrix run (`27bee50`) succeeded.
- COBOL + JCL execution ran only on pull requests and releases, so it was added to the per-push test CI (ubuntu-latest) (`40c5187`). The first version failed because of broken line breaks; `7ee1be1` fixes it and the step succeeds.
- Unverified: the Numba same-result check (needs installing numba, not done) and a real Kokkos build (needs downloading and building it). For kokkos and gpu only output generation was checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は残る未対応(Java・Web フレームワークの go 出力)の検討。Numba と Kokkos の実確認は導入の許可が必要です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: consider the remaining gap (go output for converted Java and web frameworks). Real Numba and Kokkos checks need permission to install. Whether to close the old url PRs is the owner's decision. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. Do not install php-cli, Sinatra or Mojolicious locally, download a JDBC driver, or publish RFastAPI until permitted.


## 2026-12-05 `pl2pl ir` に Go の骨組みを追加 / Go skeleton output for `pl2pl ir`

**日本語**
- `pl2pl ir <dir> --format go` で `main.go` と `go.mod` を出力する。各ルートは 501 と元の場所を返すだけで、本体は移植していない。127.0.0.1:8080、本文 64KiB まで(413)、`nosniff`、未登録は 404。
- 重なるパス(`/q/{x}/b` と `/q/b/{y}` など)で起動が止まらないよう、`ServeMux` のパターンではなく自前の一致を使う。固定のパスが先、重なる場合は上の行が優先。
- 実測: 見本の Flask 5 ルートで、WSL の `gofmt -l`・`go vet`・`go build` が通り、501・404・413(分割送信も)・`nosniff` を curl で確認。Windows の `cargo test` は成功。
- これは骨組みで、直前の「Java・Web フレームワークの変換結果の go 出力は未対応」のうち `pl2pl web` の本体変換は未対応のまま。

**English**
- `pl2pl ir <dir> --format go` writes `main.go` and `go.mod`. Every route answers 501 with the original location; bodies are not ported. Binds 127.0.0.1:8080, 64 KiB body limit (413), `nosniff`, 404 for unknown paths.
- It uses its own matcher instead of `ServeMux` patterns, so overlapping paths (`/q/{x}/b` and `/q/b/{y}`) cannot panic at startup. Fixed paths come first; for overlaps the earlier row wins.
- Verified: for a five-route Flask sample, `gofmt -l`, `go vet` and `go build` pass on WSL, and curl shows 501, 404, 413 (chunked too) and `nosniff`. `cargo test` passes on Windows.
- This is only a skeleton: converting route bodies of Java or web frameworks to Go with `pl2pl web` is still unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は `pl2pl web` の Java・Web フレームワークの go 出力(本体変換)、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: Go output of Java and web-framework route bodies in `pl2pl web`, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 go で未対応の時に骨組みの出し方を案内 / Point to the Go skeleton when the go backend declines

**日本語**
- `pl2pl web --backend go` が Java・Web フレームワークの入力を断る時、`pl2pl ir <dir> --format go --out <out>` でルートの骨組みを出せることも表示する。終了コード 2 は変わらない。
- 実測(Windows): Flask の見本で案内の表示と終了コード 2、案内のコマンドで `main.go` と `go.mod` が出ること、`cargo test` の成功を確認。
- 未対応: ルート本体の Go への変換。

**English**
- When `pl2pl web --backend go` declines Java or web-framework input, it now also says that `pl2pl ir <dir> --format go --out <out>` produces a route skeleton. Exit code 2 is unchanged.
- Verified (Windows): with the Flask sample the hint appears with exit code 2, the suggested command writes `main.go` and `go.mod`, and `cargo test` passes.
- Unsupported: converting route bodies to Go.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組みを CI で確認 / The Go skeleton is now checked in CI

**日本語**
- `scripts/matrix-ir.sh` を追加。Flask・Django の見本を `pl2pl ir --format go` で出力し、`gofmt`・`go vet`・`go build`・起動のあと、501・404・413(分割送信)・`nosniff` を確かめる。web-matrix の CI に追加した。
- 実測(WSL): 2見本とも成功。
- 未対応: ルート本体の Go への変換。Java・PHP の見本の骨組みはこのスクリプトでは確認していない。

**English**
- Added `scripts/matrix-ir.sh`: it writes the Flask and Django samples with `pl2pl ir --format go`, runs `gofmt`, `go vet` and `go build`, starts the server and checks 501, 404, 413 (chunked) and `nosniff`. Added to the web-matrix CI.
- Verified on WSL: both samples pass.
- Unsupported: converting route bodies to Go. Skeletons from Java or PHP samples are not checked by this script.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 PHP とルート見本でも Go の骨組みを確認 / Go skeletons also checked for PHP and route samples

**日本語**
- `scripts/matrix-ir.sh` の対象に `tests/samples/php`(58 ルート)と `tests/samples/routes`(18 ルート)を追加した。
- 実測(WSL): Flask・Django と合わせた4見本すべてで、`gofmt`・`go vet`・`go build`・起動と、先頭ルートの 501・404・413・`nosniff` を確認。直前の「PHP の見本は未確認」はこれで解消。
- 確認していないこと: 全ルートの呼び出し(先頭の1件だけ)。ルート本体の Go への変換は未対応。

**English**
- `scripts/matrix-ir.sh` now also covers `tests/samples/php` (58 routes) and `tests/samples/routes` (18 routes).
- Verified on WSL: all four samples including Flask and Django pass `gofmt`, `go vet`, `go build`, startup, and 501 on the first route, 404, 413 and `nosniff`. This resolves the earlier "PHP samples unchecked".
- Not checked: calling every route (only the first). Converting route bodies to Go is unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組みの全ルートを確認 / Every route of the Go skeletons is checked

**日本語**
- `scripts/matrix-ir.sh` が、出力した表のすべてのルートを呼び、501 を確かめるようにした(引数は 1 に置き換える)。
- 実測(WSL): 4見本の計81ルート(3・2・58・18)すべてが 501。404・413・`nosniff` も成功。直前の「先頭の1件だけ」はこれで解消。
- 確認していないこと: 引数に特殊な文字を入れた呼び出し。ルート本体の Go への変換は未対応。

**English**
- `scripts/matrix-ir.sh` now calls every route in the generated table and expects 501 (parameters are replaced with 1).
- Verified on WSL: all 81 routes of the four samples (3, 2, 58, 18) return 501; 404, 413 and `nosniff` pass too. This resolves the earlier "only the first route".
- Not checked: calls with special characters in parameters. Converting route bodies to Go is unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組み: 引数に %2F があると 404 になる不具合を修正 / Go skeleton: %2F in a parameter no longer gives 404

**日本語**
- 不具合: 復号後のパスを区切っていたため、引数の中の `%2F` が区切りになり、引数つきのルートが 404 になった。符号化されたままのパスを区切ってから、区切りごとに復号するように直した。
- `scripts/matrix-ir.sh` に、引数つきの全ルートを `a%2Fb%20%E3%81%82`(`/`・空白・日本語)で呼ぶ確認を追加した。
- 実測(WSL): 修正前は4見本で計33件が 404。修正後は4見本の全呼び出し(114件)が 501。404・413・`nosniff` と `cargo test`(Windows)も成功。直前の「特殊な文字は未確認」はこれで解消(上の文字の範囲)。
- 注意: 複数の区切りをまたぐ引数(Flask の `<path:..>` など)に一致するかは確認していない。

**English**
- Bug: the decoded path was split, so `%2F` inside a parameter became a separator and parameterised routes returned 404. The encoded path is now split first and each segment decoded.
- `scripts/matrix-ir.sh` now also calls every parameterised route with `a%2Fb%20%E3%81%82` (slash, space, Japanese).
- Verified on WSL: before the fix 33 calls across the four samples returned 404; after it all 114 calls return 501. 404, 413, `nosniff` and `cargo test` (Windows) pass. This resolves the earlier "special characters unchecked" for those characters.
- Note: parameters spanning several segments (such as Flask `<path:..>`) were not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は複数の区切りをまたぐ引数(`<path:..>`)の扱いの確認。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check parameters spanning several segments (`<path:..>`). Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組み: 複数の区切りをまたぐ path 型の引数に対応 / Go skeleton: multi-segment path parameters

**日本語**
- Flask・Django の `<path:p>` と FastAPI の `{p:path}` を `{p...}` として出力し、1区切り以上に一致させる。単独の区切りの引数とは別のルートとして残し、後ろに並べる。
- 実測(WSL): 見本 `tests/samples/ir-path` で `/files/7` は int のルート、`/files/a/b/c` と `/docs/a/b/raw` は path のルートが 501、`/docs/raw`・`/files/`・`/docs/a` は 404。`scripts/matrix-ir.sh` の5見本と `cargo test`(Windows)が成功。直前の「複数の区切りは未確認」はこれで解消。
- 制限: 1つのパスに path 型の引数は1つまで。Express の `*`、Spring の `**`、Laravel の `where` で広げた引数は対応していない(確認もしていない)。int の型の条件は確かめない。

**English**
- Flask and Django `<path:p>` and FastAPI `{p:path}` are written as `{p...}` and match one or more segments. They stay separate from single-segment parameters and are listed after them.
- Verified on WSL with `tests/samples/ir-path`: `/files/7` hits the int route; `/files/a/b/c` and `/docs/a/b/raw` hit the path routes with 501; `/docs/raw`, `/files/` and `/docs/a` give 404. The five samples of `scripts/matrix-ir.sh` and `cargo test` (Windows) pass. This resolves the earlier "multi-segment parameters unchecked".
- Limits: one path parameter per route. Express `*`, Spring `**` and Laravel parameters widened with `where` are not supported (nor checked). Integer type constraints are not enforced.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Express の `*` や Spring の `**` の扱い、Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: Express `*` and Spring `**`, converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組み: ワイルドカードの引数に対応 / Go skeleton: wildcard parameters

**日本語**
- Express の `*`・`*name`、Spring の `**`・`{*name}` を、1区切り以上に一致する `{..}` にする。Java の `*` は1区切りだけ。Rails・Gin などの `*name` も、IR では `{path:name}` として残すようにした(FastAPI・OpenAPI 出力のパスは従来どおり `{name}`)。
- 実測(WSL): 見本 `tests/samples/ir-path`(Flask・Express・Spring)で `/static/a/b`・`/v/a/b`・`/spring/x/y`・`/one/a/info`・`/cap/p/q` が 501、`/one/a/b/info` は 404。`scripts/matrix-ir.sh` の5見本と `cargo test`(Windows)が成功。
- 制限: 本物の Spring・Express は区切りが0個(`/spring`)にも一致することがあるが、骨組みは 404。`*.png` のような一部だけのワイルドカードは文字どおりの扱い。1つのパスに複数区切りの引数は1つまで。Rails・Gin などの見本では個別に確認していない。

**English**
- Express `*` and `*name` and Spring `**` and `{*name}` become parameters matching one or more segments; a Java `*` matches one segment. `*name` from Rails, Gin and others is now kept as `{path:name}` in the IR (FastAPI and OpenAPI paths stay `{name}`).
- Verified on WSL with `tests/samples/ir-path` (Flask, Express, Spring): `/static/a/b`, `/v/a/b`, `/spring/x/y`, `/one/a/info` and `/cap/p/q` give 501; `/one/a/b/info` gives 404. The five samples of `scripts/matrix-ir.sh` and `cargo test` (Windows) pass.
- Limits: real Spring and Express may also match zero segments (`/spring`), the skeleton gives 404. Partial wildcards such as `*.png` are literal. One multi-segment parameter per route. Rails, Gin and others were not checked with their own samples.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組み: Spring の ** は区切り0個にも一致 / Go skeleton: Spring ** also matches zero segments

**日本語**
- Java・Kotlin の `**` と `{*name}` を `{name*...}` にし、区切りが0個の URL にも一致させる。
- 実測(WSL): `/spring`・`/spring/`・`/spring/x/y`・`/cap`・`/cap/p/q` は 501、`/springx`・`/static`・`/v`・`/one/info` は 404。`scripts/matrix-ir.sh` の5見本と `cargo test`(Windows)が成功。直前の「区切り0個は404」は Spring について解消(Express の `*` は従来どおり区切りが必要)。
- 確認していないこと: 本物の Spring との突き合わせ。区切り0個の一致は CI のスクリプトでは確かめていない(手元の確認のみ)。

**English**
- Java and Kotlin `**` and `{*name}` become `{name*...}` and also match URLs with zero extra segments.
- Verified on WSL: `/spring`, `/spring/`, `/spring/x/y`, `/cap` and `/cap/p/q` give 501; `/springx`, `/static`, `/v` and `/one/info` give 404. The five samples of `scripts/matrix-ir.sh` and `cargo test` (Windows) pass. This resolves the earlier zero-segment 404 for Spring (Express `*` still requires the segment).
- Not checked: comparison against a real Spring server. Zero-segment matching is only checked locally, not by the CI script.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 Go の骨組みのワイルドカードの期待値を CI で確認 / Wildcard expectations of the Go skeleton checked in CI

**日本語**
- 見本の `expect.txt`(URL と期待する状態コード)を `scripts/matrix-ir.sh` が確かめるようにし、`tests/samples/ir-path` に16件を追加した。区切り0個の一致や、一致してはいけない URL も含む。
- 実測(WSL): 全件成功。期待値を1件わざと誤らせると失敗することも確認。直前の「区切り0個の一致は CI で未確認」はこれで解消(CI の結果は push 後に確認)。
- 確認していないこと: 本物の Spring・Express との突き合わせ。

**English**
- `scripts/matrix-ir.sh` now checks a sample's `expect.txt` (URL and expected status); 16 cases were added to `tests/samples/ir-path`, including zero-segment matches and URLs that must not match.
- Verified on WSL: all pass, and a deliberately wrong expectation makes the check fail. This resolves the earlier "zero-segment matching not checked in CI" (the CI result is checked after pushing).
- Not checked: comparison against real Spring or Express servers.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 `pl2pl ir` の FastAPI 出力で複数区切りの引数を保つ / FastAPI output of `pl2pl ir` keeps multi-segment parameters

**日本語**
- 不具合: `<path:p>`・`{p:path}` が `{p}` になって複数区切りの URL に一致せず、`*`・`**`・`{*p}` は文字どおりのパスになっていた。`{p:path}` として出力し、そのルートは後ろに登録する。名前の無いワイルドカードが複数あるときは番号を付ける。
- 実測(WSL、実 FastAPI): `scripts/matrix-ir-fastapi.sh`(CI にも追加)の12件が成功。Go の骨組みの5見本と `cargo test`(Windows)も成功。
- FastAPI の動き: `/static` は `/static/` への転送(307)になる(Go の骨組みは 404)。区切り0個の扱いは出力先で異なる。int の引数のルートと path のルートが重なると、数でない値は int のルートで 422 になる可能性がある(未確認)。

**English**
- Bug: `<path:p>` and `{p:path}` became `{p}` and did not match multi-segment URLs, and `*`, `**` and `{*p}` were literal paths. They are now written as `{p:path}` and registered last; multiple unnamed wildcards are numbered.
- Verified on WSL with real FastAPI: the 12 cases of `scripts/matrix-ir-fastapi.sh` (added to CI) pass. The five Go skeleton samples and `cargo test` (Windows) pass.
- FastAPI behaviour: `/static` redirects (307) to `/static/` (the Go skeleton gives 404), so zero-segment handling differs between outputs. Where an int route overlaps a path route, a non-number may get 422 from the int route (not checked).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は int の引数と path の引数が重なるルートの確認。残る未対応は Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check routes where int and path parameters overlap. Still open: converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 `pl2pl ir`: int の引数と path の引数が重なるルートを修正 / `pl2pl ir`: overlapping int and path routes fixed

**日本語**
- 不具合: `/files/<int:n>` と `/files/<path:p>` があると、`/files/abc` が FastAPI 出力では 422 になり、Go の骨組みでは int のルートに一致していた。
- 修正: `.py` の入力の int の条件を保つ。FastAPI は `{n:int}`、Go は数字だけに一致する `{n#}`。数字の条件があるルートを、同じ形の条件なしより先に並べる。
- 実測(WSL、実 FastAPI と Go): `/files/7` は int、`/files/abc` と `/files/-1` は path のルート。`scripts/matrix-ir-fastapi.sh`(13件)、`scripts/matrix-ir.sh`、`cargo test`(Windows)が成功。直前の「int と path の重なりは未確認」はこれで解消。
- 制限: `float`・`uuid` の条件は保たない。Python 以外の入力の int の条件(ASP.NET など)も保たない。

**English**
- Bug: with `/files/<int:n>` and `/files/<path:p>`, `/files/abc` gave 422 in the FastAPI output and matched the int route in the Go skeleton.
- Fix: int constraints from `.py` input are kept: `{n:int}` for FastAPI, and `{n#}` (digits only) for Go. Routes with the constraint come before same-shaped unconstrained ones.
- Verified on WSL with real FastAPI and Go: `/files/7` hits the int route, `/files/abc` and `/files/-1` the path route. `scripts/matrix-ir-fastapi.sh` (13 cases), `scripts/matrix-ir.sh` and `cargo test` (Windows) pass. This resolves the earlier "int and path overlap unchecked".
- Limits: `float` and `uuid` constraints are not kept, nor int constraints from non-Python input (ASP.NET and others).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残る未対応は float・uuid の条件、Java・Web フレームワークのルート本体の Go への変換、Numba と Kokkos の実確認(導入の許可が必要)です。古い url の PR を閉じるかは利用者の判断です。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。手元への php-cli・Sinatra・Mojolicious の導入、JDBC ドライバーの取得、RFastAPI の公開は許可があるまで行わない。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Still open: float and uuid constraints, converting Java and web-framework route bodies to Go, and real Numba and Kokkos checks (installs need permission). Closing the old url PRs is the owner's call. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese. No local php-cli, Sinatra or Mojolicious installs, JDBC driver download or RFastAPI release without permission.


## 2026-12-05 COBOL → Java / Servlet+JSP+React の出力と、DB の選択肢の拡大 / COBOL to Java and Servlet+JSP+React; many more databases

**日本語**(利用者の要望の第1段)
- `pl2pl web <dir> --backend java`(JDK だけのアプリ)と `--backend java-servlet --frontend jsp|react-ts`(Servlet + JSP + HTML5/CSS3 + Bootstrap、`react-ts` は React + TypeScript)を追加。COBOL だけのフォルダーが対象。呼び出しは Connect(REST なし)、本文 64KiB、30秒、`nosniff`、127.0.0.1。
- `--db` を拡大: mysql, mariadb, tidb, postgres, cockroachdb, yugabytedb, aruaru-db, redshift, sqlite, oracle, sqlserver, db2, snowflake。Java は JDBC(EXEC SQL を実行する `Db.java`)、Python は SQLAlchemy の依存と接続先の例、Rust は sqlx のコメント行(対応しない DB はその旨)とスキーマの例。JDBC の版は Maven Central の公開情報で確認。
- 実測(Windows): 単体132件。見本20本を `java` に変換し JDK 17 で `javac`・起動して `hello` の呼び出しが 200。Servlet 版は Servlet 以外のクラスの `javac` まで。Servlet・JSP・React のビルドと起動は CI の `scripts/matrix-java-web.sh`(結果は push 後に確認)。
- 未確認: 実データベースへの接続(どの DB も)、追加した Python パッケージの導入。DB 接続は文ごとの自動コミット。
- 未実装(次): FastAPI・Rust 系への React / Reaxt 画面の選択、COBOL → PHP(Laravel)、COBOL 以外から Java への変換。

**English** (first stage of the user's request)
- Added `pl2pl web <dir> --backend java` (JDK-only app) and `--backend java-servlet --frontend jsp|react-ts` (Servlet + JSP + HTML5/CSS3 + Bootstrap; `react-ts` adds React with TypeScript). COBOL-only folders. Connect calls (no REST), 64 KiB bodies, 30 s limit, `nosniff`, 127.0.0.1.
- `--db` now takes mysql, mariadb, tidb, postgres, cockroachdb, yugabytedb, aruaru-db, redshift, sqlite, oracle, sqlserver, db2 and snowflake. Java gets JDBC (`Db.java` runs EXEC SQL), Python gets SQLAlchemy requirements and an example URL, Rust gets a commented sqlx line (or a note when unsupported) and an example schema. JDBC versions were read from Maven Central metadata.
- Verified (Windows): 132 unit tests. The 20 samples converted to `java` compile with JDK 17, start and answer the `hello` call with 200. For the servlet app only the non-servlet classes were compiled locally; building and running Servlet, JSP and React happens in CI via `scripts/matrix-java-web.sh` (checked after pushing).
- Unverified: real connections to any database, and installing the added Python packages. Database calls auto-commit per statement.
- Not implemented yet: choosing React / Reaxt pages for FastAPI and the Rust backends, COBOL to PHP (Laravel), and converting non-COBOL input to Java.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。利用者の要望: COBOL(ほかの言語も)から PHP+Laravel / Python+FastAPI / Rust(Poem・RPoem・RPoRea+RHTML・RCSS・RTypeScript・RBootstrap+aruaru-db) / Java+JSP+Servlet を選べ、画面は React か Reaxt、DB は幅広く。次は FastAPI・Rust 系の画面の選択、その次に COBOL → PHP(Laravel)。実 DB の確認(ドライバーの取得を伴う)は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. The user wants COBOL (and other languages) convertible to a chosen stack: PHP+Laravel, Python+FastAPI, Rust (Poem, RPoem, RPoRea with RHTML, RCSS, RTypeScript, RBootstrap and aruaru-db) or Java+JSP+Servlet, with React or Reaxt pages and a wide choice of databases. Next: page choices for FastAPI and Rust, then COBOL to PHP (Laravel). Real database checks (which download drivers) need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 axum・Poem・FastAPI でも React(TypeScript)の画面を選べる / React (TypeScript) pages for axum, Poem and FastAPI

**日本語**
- `--frontend react-ts` を `rust-axum`・`rust-poem`・`fastapi`・`rfastapi` でも選べるようにした。`frontend/` に React + TypeScript + Bootstrap + Vite を出力し、`npm run build` で `web/` に組み立てる。組み立てる前は案内を表示する。
- `rpoem`・`rporea` は方針どおり `rust-wasm` か `none`(RHTML・RCSS・RTypeScript・RBootstrap は従来の `--html` などの指定)。
- 実測: 単体133件(Windows)、rust-poem の生成物の中身を確認。React のビルドと起動は CI の `scripts/matrix-react.sh`(4つの出力先、結果は push 後に確認)。
- 未実装: Reaxt の画面を FastAPI・PHP と組み合わせる形、COBOL → PHP(Laravel)。

**English**
- `--frontend react-ts` is now available for `rust-axum`, `rust-poem`, `fastapi` and `rfastapi`. It writes React + TypeScript + Bootstrap + Vite under `frontend/`; `npm run build` builds into `web/`. Until built, a short notice page is served.
- `rpoem` and `rporea` keep `rust-wasm` or `none` by design (RHTML, RCSS, RTypeScript and RBootstrap use the existing `--html` and related options).
- Verified: 133 unit tests (Windows) and the generated rust-poem files. Building and running the React pages happens in CI via `scripts/matrix-react.sh` (four backends; checked after pushing).
- Not implemented yet: Reaxt pages combined with FastAPI or PHP, and COBOL to PHP (Laravel).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。要望: COBOL(ほかの言語も)から PHP+Laravel / Python+FastAPI / Rust(Poem・RPoem・RPoRea+RHTML・RCSS・RTypeScript・RBootstrap+aruaru-db)/ Java+JSP+Servlet を選べ、画面は React か Reaxt、DB は幅広く。次は COBOL → PHP(Laravel)の変換。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. The user wants COBOL (and other languages) convertible to PHP+Laravel, Python+FastAPI, Rust (Poem, RPoem, RPoRea with RHTML, RCSS, RTypeScript, RBootstrap and aruaru-db) or Java+JSP+Servlet, with React or Reaxt pages and many databases. Next: COBOL to PHP (Laravel). Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 COBOL → PHP の変換を追加 / COBOL to PHP conversion added

**日本語**
- 変換器 `cobol_to` に `--target php`、`pl2pl web` に `--backend php` を追加(`converters/cobol_to/src/phpgen.rs`)。PHP の標準機能だけで動き、入口は `php -S 127.0.0.1:8080 server.php`(Connect、本文 64KiB、`nosniff`)。意味は Python 版と同じ。
- 実測(WSL の PHP 8.5): SQL を使わない12本の見本で、PHP と Python の出力が一致。入口の `hello` は 200、404・405・413。`misc` は Python 版も失敗するため比較していない。変換器の試験と `pl2pl` の単体試験(Windows)が成功。
- SQL の7本は手元の PHP に SQLite の PDO が無く確認できないため、CI の `scripts/matrix-php.sh` で比べる(結果は push 後に確認)。
- 未実装: Laravel の形での出力、PHP の画面と DB の指定、30秒超過の 504(PHP では 500)。文字の幅は一部の処理でバイト単位。
- 取り込み元の `COBOL_to` リポジトリへの反映はまだ。

**English**
- Added `--target php` to the `cobol_to` converter and `--backend php` to `pl2pl web` (`converters/cobol_to/src/phpgen.rs`). Plain PHP; start with `php -S 127.0.0.1:8080 server.php` (Connect, 64 KiB bodies, `nosniff`). Semantics follow the Python output.
- Verified with PHP 8.5 on WSL: for the 12 samples without SQL, PHP and Python outputs match; the entry point gives 200 for `hello`, plus 404, 405 and 413. `misc` is not compared because the Python output itself fails. Converter tests and pl2pl unit tests pass on Windows.
- The 7 SQL samples could not be checked locally (no SQLite PDO driver); CI compares them via `scripts/matrix-php.sh` (checked after pushing).
- Not implemented: Laravel-shaped output, page and database options for PHP, a 504 on timeout (PHP answers 500). Some string handling counts bytes.
- Not yet ported back to the upstream `COBOL_to` repository.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。要望: COBOL(ほかの言語も)から PHP+Laravel / Python+FastAPI / Rust(Poem・RPoem・RPoRea+RHTML・RCSS・RTypeScript・RBootstrap+aruaru-db)/ Java+JSP+Servlet を選べ、画面は React か Reaxt、DB は幅広く。次は PHP の出力を Laravel の形にし、React と DB の指定を足す。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. The user wants COBOL (and other languages) convertible to PHP+Laravel, Python+FastAPI, Rust (Poem, RPoem, RPoRea with RHTML, RCSS, RTypeScript, RBootstrap and aruaru-db) or Java+JSP+Servlet, with React or Reaxt pages and many databases. Next: shape the PHP output as Laravel and add React and database options. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 COBOL → PHP の CI 確認 / CI result for COBOL to PHP

**日本語**
- `7e5c478` の CI(test・web-matrix)が成功。Ubuntu の PHP 8.3.6(pdo_sqlite あり)で、見本は PHP と Python の出力が19本一致・不一致0(SQL の7本を含む)。`misc` は Python 版も失敗するため対象外。入口は 200・404・405・413。直前の記録の「SQL は未確認」はこれで解消(SQLite のみ。ほかの DB は未確認)。

**English**
- CI (test and web-matrix) passed for `7e5c478`. With PHP 8.3.6 and pdo_sqlite on Ubuntu, 19 samples give identical PHP and Python output with no differences, including the 7 SQL samples. `misc` is excluded because the Python output itself fails. The entry point gave 200, 404, 405 and 413. This resolves "SQL unverified" in the previous note (SQLite only; other databases are unverified).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。要望: COBOL(ほかの言語も)から PHP+Laravel / Python+FastAPI / Rust(Poem・RPoem・RPoRea+RHTML・RCSS・RTypeScript・RBootstrap+aruaru-db)/ Java+JSP+Servlet を選べ、画面は React か Reaxt、DB は幅広く。次は PHP の出力を Laravel の形にし、React と DB の指定を足す。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. The user wants COBOL (and other languages) convertible to PHP+Laravel, Python+FastAPI, Rust (Poem, RPoem, RPoRea with RHTML, RCSS, RTypeScript, RBootstrap and aruaru-db) or Java+JSP+Servlet, with React or Reaxt pages and many databases. Next: shape the PHP output as Laravel and add React and database options. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 COBOL → Laravel の出力を追加 / COBOL to Laravel output added

**日本語**
- `pl2pl web <dir> --backend laravel [--db ...]`(変換器は `cobol_to --target laravel`)。Laravel 13 のアプリの形で出力し、`composer install` のあと `php -S 127.0.0.1:8080 -t public public/index.php` で起動する。入口は Connect の1本(`POST /cobol_to.Program/Run`)、本文 64KiB、`nosniff`。
- `--db` は mysql・mariadb・tidb・postgres・cockroachdb・yugabytedb・aruaru-db・redshift・sqlite・sqlserver。`.env.example` と表の例を書き、`.env` を設定すると EXEC SQL は Laravel の接続を使う。秘密は書かない。
- 確認: 単体試験134件と変換器の試験が成功。生成した PHP は構文検査を通過。Laravel の起動と Python 版との比較は手元に composer が無いため未確認で、CI の `scripts/matrix-laravel.sh` で確かめる(結果は push 後)。実データベース(SQLite 以外)は未確認。
- 未実装: Laravel の画面(React など)、30秒超過の 504。

**English**
- `pl2pl web <dir> --backend laravel [--db ...]` (converter: `cobol_to --target laravel`) emits a Laravel 13 application; run `composer install`, then `php -S 127.0.0.1:8080 -t public public/index.php`. One Connect entry (`POST /cobol_to.Program/Run`), 64 KiB bodies, `nosniff`.
- `--db` accepts mysql, mariadb, tidb, postgres, cockroachdb, yugabytedb, aruaru-db, redshift, sqlite and sqlserver. It writes `.env.example` and an example table; once `.env` is set, EXEC SQL uses Laravel's connection. No secrets are written.
- Verified: 134 unit tests and the converter tests pass; the generated PHP passes a syntax check. Starting Laravel and comparing with the Python output is unverified locally (no composer); CI runs `scripts/matrix-laravel.sh` (checked after pushing). Real databases other than SQLite are unverified.
- Not implemented: Laravel pages (React and so on) and a 504 on timeout.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Laravel の CI 結果の確認、PHP・Laravel の React 画面、Python+FastAPI の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the Laravel CI result, React pages for PHP and Laravel, and wiring EXEC SQL in the Python FastAPI output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Laravel の出力の CI 確認 / CI result for the Laravel output

**日本語**
- `c312e45` の CI(test・web-matrix)が成功。PHP 8.3.6 と Laravel 13.45.0 で起動し、見本19本の応答が Python 版の出力と一致(SQL の7本は Laravel の SQLite 接続を使用)。`misc` は対象外。404・405・413・`nosniff` を確認。`composer audit` の指摘なし。直前の記録の「Laravel の起動は未確認」はこれで解消。
- 未確認: SQLite 以外の実データベース。

**English**
- CI (test and web-matrix) passed for `c312e45`. With PHP 8.3.6 and Laravel 13.45.0 the app starts and 19 samples answer with the same output as Python (the 7 SQL samples go through Laravel's SQLite connection). `misc` is excluded. 404, 405, 413 and `nosniff` were checked; `composer audit` reported no advisories. This resolves "Laravel start unverified" in the previous note.
- Unverified: real databases other than SQLite.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は PHP・Laravel の React 画面、Python+FastAPI の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: React pages for PHP and Laravel, and wiring EXEC SQL in the Python FastAPI output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Python の出力の EXEC SQL を --db の接続につないだ / EXEC SQL in Python output now uses the --db connection

**日本語**
- `pl2pl web <dir> --backend fastapi|rfastapi --db ...` の出力に `sqldb.py` を追加。環境変数 `DATABASE_URL` を設定して起動すると、COBOL の EXEC SQL は SQLAlchemy でその接続を使う。未設定なら従来どおり SQLite のメモリ。
- 1回の呼び出しが1つのまとまり(正常終了で COMMIT、例外で ROLLBACK)。プログラム中の COMMIT / ROLLBACK も効く。失敗の記録に値は出さない。
- 確認: 単体試験134件が成功。SQLite での実行比較と COMMIT / ROLLBACK の確認は手元に SQLAlchemy が無いため未確認で、CI の `scripts/matrix-python-db.sh` で確かめる(結果は push 後)。SQLite 以外の実データベースは未確認。
- 未対応: Rust の出力の EXEC SQL の接続(`set_sql_handler` の自分での登録が必要)。

**English**
- `pl2pl web <dir> --backend fastapi|rfastapi --db ...` now writes `sqldb.py`. When `DATABASE_URL` is set, COBOL EXEC SQL runs on that connection through SQLAlchemy; otherwise in-memory SQLite as before.
- One call is one transaction (COMMIT on success, ROLLBACK on exceptions); COMMIT / ROLLBACK inside programs also work. Values are not written to failure logs.
- Verified: 134 unit tests pass. The SQLite run comparison and the COMMIT / ROLLBACK check could not run locally (no SQLAlchemy); CI runs `scripts/matrix-python-db.sh` (checked after pushing). Real databases other than SQLite are unverified.
- Not done: connecting EXEC SQL in Rust output (you still register `set_sql_handler` yourself).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Python の DB の CI 結果の確認、PHP・Laravel の React 画面、Rust 出力の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the Python database CI result, React pages for PHP and Laravel, and wiring EXEC SQL in Rust output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Python の DB の CI 結果と修正 / CI result for the Python database path, and a fix

**日本語**
- `4def582` の web-matrix は失敗。原因は確認スクリプトの期待値の誤り(件数の表示は `1` なのに `001` を期待)。結果は SQL の見本7本が SQLite の `DATABASE_URL` 接続で既定の実行と一致、不一致0、COMMIT した行だけが残った(`kept=1`)。
- 期待値を直し、生成 README に DB の使い方を追記して push(単体試験134件成功)。直した後の CI の結果は push 後に確認する。

**English**
- The web-matrix run for `4def582` failed because the check script expected `001` where the program prints `1`. The measurements: the 7 SQL samples match the default run through a SQLite `DATABASE_URL` connection with no differences, and only the committed row survived (`kept=1`).
- Fixed the expectation and added database usage to the generated README (134 unit tests pass). The CI result of the fix is checked after pushing.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は修正後の CI の確認、PHP・Laravel の React 画面、Rust 出力の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check CI after the fix, React pages for PHP and Laravel, and wiring EXEC SQL in Rust output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Python の DB の CI 確認 / Python database path verified in CI

**日本語**
- `257648e` の web-matrix が全手順成功。FastAPI の出力で SQL の見本7本が SQLite の `DATABASE_URL` 接続で既定の実行と一致(不一致0)、COMMIT した行だけが残った。直前の記録の「未確認」は SQLite について解消。ほかの実データベースは未確認。

**English**
- All web-matrix steps passed for `257648e`. In FastAPI output the 7 SQL samples match the default run through a SQLite `DATABASE_URL` connection (no differences) and only the committed row survives. This resolves the earlier "unverified" for SQLite; other real databases remain unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は PHP・Laravel の React 画面と、Rust 出力の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: React pages for PHP and Laravel, and wiring EXEC SQL in Rust output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 PHP・Laravel に React の画面を追加 / React pages for PHP and Laravel

**日本語**
- `pl2pl web <dir> --backend php|laravel --frontend react-ts`。`frontend/` で組み立てると `web/` に出力され、同じサーバーが `/` と `/assets/` で配る。画面は Connect の入口を呼ぶ(REST なし)。画面以外のファイルは配らない。
- 確認(手元、WSL の PHP): `server.php` が画面と assets を配り、ソースの取得の試み(`..%2f`、`/server.php`)は 404、`hello` の呼び出しは成功。単体試験134件が成功。React の組み立てと Laravel 側は CI の `scripts/matrix-react.sh` で確かめる(結果は push 後)。
- 未実装: 画面を Reaxt にする指定(PHP・Laravel)。

**English**
- `pl2pl web <dir> --backend php|laravel --frontend react-ts`. Building in `frontend/` writes to `web/`, which the same server serves at `/` and `/assets/`. The page calls the Connect entry (no REST); no other files are served.
- Verified locally (PHP on WSL): `server.php` serves the page and assets, attempts to fetch sources (`..%2f`, `/server.php`) return 404, and calling `hello` works. 134 unit tests pass. The React build and the Laravel side are checked by `scripts/matrix-react.sh` in CI (after pushing).
- Not implemented: Reaxt as the page for PHP and Laravel.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は PHP・Laravel の React の CI 確認と、Rust 出力の EXEC SQL を `--db` の接続につなぐ作業です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the React CI for PHP and Laravel, and wire EXEC SQL in Rust output to the `--db` connection. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 PHP・Laravel の React の CI 確認 / React pages for PHP and Laravel verified in CI

**日本語**
- `f4ecf32` の CI(test・web-matrix)が全手順成功。PHP と Laravel で React を組み立てて起動し、画面 200、組み立てた JavaScript 200、`hello` の呼び出し 200、画面以外のファイルの取得の試みは 404。axum・Poem・FastAPI・RFastAPI も成功。
- 未確認: ブラウザでの手操作。

**English**
- All CI steps (test and web-matrix) passed for `f4ecf32`. PHP and Laravel build the React page and serve it: page 200, built JavaScript 200, `hello` 200, and an attempt to fetch other files 404. axum, Poem, FastAPI and RFastAPI also pass.
- Unverified: manual use in a browser.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust 出力(axum・Poem など)の EXEC SQL を `--db` の接続につなぐ作業と、Reaxt の画面の対応範囲の確認です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: wire EXEC SQL in Rust output (axum, Poem and others) to the `--db` connection, and check how far Reaxt pages are supported. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 表付きの日本語版を追加 / Added a Japanese version with tables

**日本語**
- 表のある英語版 `docs/i18n/en/README.md` をもとに `docs/i18n/ja/README.md` を作り、README の一番上と英語版からリンクした。内容は英語版と同じ範囲で、それより新しい機能は一番上の階層の README にある。

**English**
- Created `docs/i18n/ja/README.md` from the English version with tables (`docs/i18n/en/README.md`) and linked it from the top of the README and from the English page. It covers the same range as the English page; newer features are in the root README.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust 出力の EXEC SQL を `--db` の接続につなぐ作業と、表付きの日本語版・英語版への新しい機能の反映です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: wire EXEC SQL in Rust output to the `--db` connection, and bring newer features into the Japanese and English pages with tables. Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done, no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Rust の出力の EXEC SQL を SQLite につないだ / EXEC SQL in Rust output now runs on SQLite

**日本語**
- `pl2pl web <dir> --backend rust-axum|rust-poem|rpoem|rporea --db sqlite` の出力に `src/sqldb.rs`(rusqlite)を追加し、EXEC SQL を使うプログラムを自動でつなぐ。ファイルは環境変数 `COBOL_SQL_DB`、無ければ呼び出しごとのメモリ上。1回の呼び出しが1つのまとまり(正常終了で COMMIT、異常終了で取り消し)。ビルドには C コンパイラが必要。
- 実測(WSL Ubuntu-24.04): 4つの backend すべてで SQL の見本7本と `hello` が Python 版の出力と一致し、COMMIT した行だけが残った。単体試験135件が成功。CI の確認は push 後。
- 未対応: SQLite 以外の DB(Rust の出力は `set_sql_handler` を自分で登録)、Go の出力の SQL。

**English**
- `pl2pl web <dir> --backend rust-axum|rust-poem|rpoem|rporea --db sqlite` now writes `src/sqldb.rs` (rusqlite) and wires every program that uses EXEC SQL. The file comes from `COBOL_SQL_DB`, otherwise memory per call. One call is one transaction (commit on success, discarded on failure). Building needs a C compiler.
- Measured on WSL Ubuntu-24.04: on all four backends the 7 SQL samples and `hello` match the Python output, and only the committed row survives. 135 unit tests pass. CI is checked after pushing.
- Not done: databases other than SQLite (register `set_sql_handler` yourself in Rust output) and SQL in Go output.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust の SQLite の CI 確認と、表付きの日本語版・英語版(`docs/i18n/ja`・`en`)への今日の機能の反映です。実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Next: check the Rust SQLite CI step and bring today's features into the Japanese and English pages with tables (`docs/i18n/ja` and `en`). Real database checks need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Rust の SQLite の CI 確認と、表の追加 / Rust SQLite verified in CI; table added

**日本語**
- `72fbb72` の CI(test・web-matrix)が全手順成功。rust-axum・rust-poem・rpoem・rporea で SQL の見本7本と `hello` が Python 版と一致し、COMMIT した行だけが残った。
- 表付きの日本語版・英語版(`docs/i18n/ja`・`en`)に、COBOL の変換先・画面・データベースの表を追加した。実際に確かめたデータベースは SQLite だけ。

**English**
- All CI steps (test and web-matrix) passed for `72fbb72`. On rust-axum, rust-poem, rpoem and rporea the 7 SQL samples and `hello` match the Python output and only the committed row survives.
- Added a table of COBOL targets, pages and databases to the Japanese and English pages (`docs/i18n/ja` and `en`). SQLite is the only database actually run.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl` と `runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、Go の出力の EXEC SQL の接続、COBOL_to 本体リポジトリへの PHP・Laravel の反映です。実 DB(SQLite 以外)の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl` and `runo` and read the end of `runo/PORTING.md`. Candidates next: connecting EXEC SQL in Go output, and porting the PHP and Laravel targets back to the upstream COBOL_to repository. Checks on real databases other than SQLite need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 PHP・Laravel への変換を COBOL_to 本体にも反映 / PHP and Laravel targets ported to upstream COBOL_to

**日本語**
- pl2pl 同梱の `cobol_to` の PHP・Laravel の変換先を、元の `aon-co-jp/COBOL_to` にも反映して push(単体試験27件成功)。CI の PHP・Laravel の比較手順も追加した。結果は push 後に確認する。VPS には COBOL_to の写しが見当たらないため、VPS の更新は pl2pl と runo だけ。

**English**
- Ported the PHP and Laravel targets of the bundled `cobol_to` back to `aon-co-jp/COBOL_to` and pushed (27 unit tests pass), with PHP and Laravel comparison steps in CI; the result is checked after pushing. No COBOL_to clone was found on the VPS, so only pl2pl and runo were updated there.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は COBOL_to の test の CI 確認、そのあと Go の出力の EXEC SQL の接続。SQLite 以外の実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: check the COBOL_to test workflow, then connect EXEC SQL in Go output. Checks on real databases other than SQLite need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 COBOL_to 本体の PHP・Laravel の CI 確認 / Upstream COBOL_to CI verified

**日本語**
- `COBOL_to` の `1841ec9` の CI が全ジョブ成功。PHP と Laravel の出力はどちらも見本19本が Python 版と一致(SQL は SQLite のみ確認)。

**English**
- All CI jobs passed for `1841ec9` in `COBOL_to`. Both PHP and Laravel outputs match the Python output on 19 samples (SQL verified on SQLite only).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Go の出力の EXEC SQL を SQLite につなぐ作業。SQLite 以外の実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: connect EXEC SQL in Go output to SQLite. Checks on real databases other than SQLite need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Go の出力の EXEC SQL も SQLite につないだ(不具合の修正を含む) / Go output EXEC SQL on SQLite, with a bug fix

**日本語**
- `--backend go --db sqlite` でも COBOL の EXEC SQL が SQLite につながる。
- 不具合の修正: 直前の変更(`72fbb72`)以降、`go` と `--db sqlite` の組み合わせで SQL を使う COBOL は、依存 `rusqlite` が `Cargo.toml` に入らずビルドできない状態だった。依存を入れて直し、`go` を CI の確認対象に加えた。
- 実測(WSL): go と rust-axum で SQL の見本7本と `hello` が Python 版と一致し、COMMIT した行だけが残った。単体試験135件が成功。CI は push 後に確認する。

**English**
- `--backend go --db sqlite` now runs COBOL EXEC SQL on SQLite.
- Bug fix: since the previous change (`72fbb72`), `go` with `--db sqlite` on COBOL using SQL failed to build because the `rusqlite` dependency was missing from `Cargo.toml`. Added it, and added `go` to the CI check.
- Measured on WSL: with go and rust-axum the 7 SQL samples and `hello` match the Python output and only the committed row survives. 135 unit tests pass. CI is checked after pushing.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Go の SQLite の CI 確認。SQLite 以外の実 DB の確認は利用者の許可が必要。期限は 2026-12-05 12:55。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: check the Go SQLite CI step. Checks on real databases other than SQLite need the user's permission. Deadline 2026-12-05 12:55. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 12:45 Go の SQLite の CI 確認と区切り / Go SQLite verified in CI; end of this run

**日本語**
- `4f86e2c` の CI(test・web-matrix)が全手順成功。rust-axum・rust-poem・rpoem・rporea・go の5つで、SQL の見本7本と `hello` が Python 版と一致し、COMMIT した行だけが残った。
- 12:55 を期限とした自動の繰り返しは、ここで終了。
- 残り: SQLite 以外の実データベースの確認(利用者の許可が必要)、Java・PHP への他言語からの変換、Go の経路本体の移植、Reaxt の画面の対応範囲の拡大。

**English**
- All CI steps (test and web-matrix) passed for `4f86e2c`. On rust-axum, rust-poem, rpoem, rporea and go the 7 SQL samples and `hello` match the Python output and only the committed row survives.
- The automatic loop with the 12:55 deadline ends here.
- Open: checks on real databases other than SQLite (needs the user's permission), converting other languages into Java and PHP, porting route bodies into Go output, and wider Reaxt page support.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。残りは、SQLite 以外の実データベースの確認(許可が必要)、他言語から Java・PHP への変換、Go の経路本体の移植、Reaxt の画面の拡大です。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Open: checks on real databases other than SQLite (permission needed), converting other languages into Java and PHP, porting route bodies into Go output, and wider Reaxt pages. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 本物のデータベースでの確認と MySQL の不具合修正 / Real database checks and a MySQL fix

**日本語**
- CI の中の使い捨ての本物のデータベースで、COBOL の EXEC SQL を確認した(pl2pl の `realdb` ワークフロー)。PostgreSQL 17・CockroachDB・MySQL 8.4・MariaDB 11.4 のすべてで、Python(FastAPI)と Laravel の出力が SQL の見本7本とも SQLite の実行と一致した。
- 見つけて直した不具合: 変換後の SQL が `COUNT ( * )` となり、MySQL と MariaDB で文法エラーになっていた。関数名と `(` の間を空けないようにした(試験を追加、変換器の試験28件成功)。
- 未確認: Oracle・SQL Server・Db2・Snowflake・Redshift・TiDB・YugabyteDB・aruaru-db、Java(JDBC)の出力、Rust と Go の出力(SQLite のみ)。

**English**
- COBOL EXEC SQL was checked against real throwaway databases inside CI (the `realdb` workflow in pl2pl). On PostgreSQL 17, CockroachDB, MySQL 8.4 and MariaDB 11.4 both the Python (FastAPI) and Laravel outputs match the SQLite run on all 7 SQL samples.
- Bug found and fixed: converted SQL read `COUNT ( * )`, a syntax error on MySQL and MariaDB. No space is now put between a function name and `(` (test added; 28 converter tests pass).
- Unverified: Oracle, SQL Server, Db2, Snowflake, Redshift, TiDB, YugabyteDB, aruaru-db, the Java (JDBC) output, and Rust and Go output beyond SQLite.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、Java(JDBC)の出力を本物の DB で確認、SQL Server・Oracle・TiDB・YugabyteDB の追加確認。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: checking the Java (JDBC) output against real databases, and adding SQL Server, Oracle, TiDB and YugabyteDB. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Java の出力と TiDB・YugabyteDB も本物の DB で確認 / Java output, TiDB and YugabyteDB verified on real databases

**日本語**
- CI の使い捨ての本物の DB 6種(PostgreSQL 17・MySQL 8.4・MariaDB 11.4・CockroachDB・TiDB 8.5・YugabyteDB 2.25)で、Python(FastAPI)・Laravel・Java(Servlet、JDBC、Jetty)の出力が、SQL の見本7本すべてで SQLite の実行と一致した(18通り)。
- 違いが1つある: 失敗した文の SQLCODE は、Java ではデータベースの番号に負号を付けた値(MySQL 系の文法エラーは -1064)、Python と PHP では -1。比較ではそろえ、生成する Java の README に書いた。
- 未確認: SQL Server・Oracle・Db2(利用条件への同意が必要なため未実施)、Snowflake・Redshift(クラウドの契約が必要)、aruaru-db、Rust と Go の出力(SQLite のみ)。

**English**
- On six real throwaway databases in CI (PostgreSQL 17, MySQL 8.4, MariaDB 11.4, CockroachDB, TiDB 8.5, YugabyteDB 2.25) the Python (FastAPI), Laravel and Java (servlet, JDBC, Jetty) outputs match the SQLite run on all 7 SQL samples (18 combinations).
- One difference: for a failed statement Java returns the negated vendor code as SQLCODE (-1064 for a syntax error on the MySQL family), while Python and PHP return -1. The comparison normalises it and the generated Java README says so.
- Unverified: SQL Server, Oracle and Db2 (not run because they require accepting licence terms), Snowflake and Redshift (need cloud accounts), aruaru-db, and Rust and Go output beyond SQLite.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、利用者の同意があれば SQL Server・Oracle・Db2 の確認、aruaru-db の確認。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: SQL Server, Oracle and Db2 if the user accepts their terms, and aruaru-db. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Rust と Go の出力を MySQL・MariaDB・TiDB につないだ / Rust and Go output on MySQL, MariaDB and TiDB

**日本語**
- `--backend rust-axum|rust-poem|rpoem|rporea|go --db mysql|mariadb|tidb` で、COBOL の EXEC SQL が自動でつながる(`src/sqldb.rs`、`mysql` クレート)。接続先は環境変数 `DATABASE_URL`(mysql://…)。1回の呼び出しが1つのまとまり。失敗の記録に接続先は出さない。
- 実測(CI の使い捨ての本物の DB): MySQL 8.4・MariaDB 11.4・TiDB 8.5 で、rust-axum と go の出力が SQL の見本7本すべて SQLite の実行と一致。同じ実行で Python・Laravel・Java の確認もすべて成功。単体試験135件成功。
- 未確認: rust-poem・rpoem・rporea と MySQL 系の実行(部品は同じ)、MySQL 系での異常終了時の取り消し。未実装: PostgreSQL 系の Rust・Go。SQL Server・Oracle・Db2 は利用条件への同意がないため未実施。

**English**
- With `--backend rust-axum|rust-poem|rpoem|rporea|go --db mysql|mariadb|tidb`, COBOL EXEC SQL is wired automatically (`src/sqldb.rs`, `mysql` crate). The connection comes from `DATABASE_URL` (mysql://…). One call is one transaction; failure logs never include the connection string.
- Measured on real throwaway databases in CI: on MySQL 8.4, MariaDB 11.4 and TiDB 8.5 the rust-axum and go outputs match the SQLite run on all 7 SQL samples. The Python, Laravel and Java checks in the same run also passed. 135 unit tests pass.
- Unverified: rust-poem, rpoem and rporea on the MySQL family (same part), and rollback on abnormal exit there. Not implemented: Rust and Go on the PostgreSQL family. SQL Server, Oracle and Db2 are not run without acceptance of their terms.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次は Rust と Go の出力を PostgreSQL 系につなぐ作業。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next: connect Rust and Go output to the PostgreSQL family. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Rust と Go の出力を PostgreSQL 系にもつないだ / Rust and Go output on the PostgreSQL family

**日本語**
- `--db postgres|cockroachdb|yugabytedb|aruaru-db` でも、Rust と Go の出力で COBOL の EXEC SQL が自動でつながる(`postgres` クレート)。値はサーバー側の引数として渡し、SQL の文に埋め込まない。通信は暗号化なし(TLS が要る接続は未対応)。
- 実測(CI の本物の DB): PostgreSQL 17・CockroachDB・YugabyteDB で rust-axum と go が SQL の見本7本とも一致。同じ実行で6種の DB の Python・Laravel・Java・Rust・Go の確認がすべて成功。単体試験135件と、生成物の単体試験(NUMERIC の読み取りなど)が成功。
- 未確認: aruaru-db、rust-poem・rpoem・rporea と実 DB、日付型の列(未対応でエラーになる)、TLS 接続。SQL Server・Oracle・Db2 は利用条件への同意がないため未実施。

**English**
- With `--db postgres|cockroachdb|yugabytedb|aruaru-db`, COBOL EXEC SQL in Rust and Go output is now wired too (`postgres` crate). Values are sent as server-side parameters, never spliced into the SQL text. Connections are unencrypted (TLS is not supported yet).
- Measured on real databases in CI: on PostgreSQL 17, CockroachDB and YugabyteDB the rust-axum and go outputs match on all 7 SQL samples, and every Python, Laravel, Java, Rust and Go check across six databases passed in the same run. 135 unit tests and the generated app's own test (NUMERIC decoding) pass.
- Unverified: aruaru-db, rust-poem, rpoem and rporea on real databases, date columns (unsupported, they return an error) and TLS. SQL Server, Oracle and Db2 are not run without acceptance of their terms.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、日付型の列への対応、aruaru-db の確認。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: date columns and checking aruaru-db. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Maven の一時的な取得失敗を自動でやり直す / Retry transient Maven download failures

**日本語**
- CI の Java の手順が、Maven Central からの部品の取得の一時的な失敗で2回失敗した(`5003df5` の直前の実行を含む)。試験スクリプトに、取得の失敗のときだけ3回までやり直す処理を入れた。結果は push 後の CI で確認する。

**English**
- The Java steps in CI failed twice on transient download errors from Maven Central (including the run just before `5003df5`). The check scripts now retry up to three times, only for download failures. The result is checked in CI after pushing.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、日付型の列への対応、aruaru-db の確認。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: date columns and checking aruaru-db. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Java の CI の安定化 / Stabilised the Java steps in CI

**日本語**
- 取得のやり直しだけでは、MySQL と TiDB の Java の手順が2回続けて失敗した(`maven-resources-plugin:3.5.0` が取得できない)。原因は特定できていない。生成する `pom.xml` でこの部品の版を 3.3.1 に固定し、CI では Maven の部品を保存して使い回すようにした。
- 確認: `realdb` は6種の DB の30通りがすべて一致、`web-matrix` も全手順成功。

**English**
- Retrying alone was not enough: the Java steps for MySQL and TiDB failed twice in a row because `maven-resources-plugin:3.5.0` could not be fetched; the root cause was not identified. The generated `pom.xml` now pins that plugin to 3.3.1, and CI caches the Maven repository.
- Verified: in `realdb` all 30 combinations across six databases match, and every `web-matrix` step passes.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、日付型の列への対応、aruaru-db の確認。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: date columns and checking aruaru-db. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 日付・日時・小数の列を確認 / Date, timestamp and decimal columns verified

**日本語**
- Rust の PostgreSQL 系の出力が DATE と TIMESTAMP の列を読めるようにした(直前の「日付型の列は未対応」はこの2つの型で解消)。
- DATE・TIMESTAMP・DECIMAL・VARCHAR の列を使う見本(`tests/samples/realdb/sqltypes.cbl`)を実 DB の確認に追加。実測(CI): 6種の DB × Python・Laravel・Java・Rust・Go の30通りすべてで、見本8本が SQLite の実行と一致。
- 未確認: TIME・TIMESTAMP WITH TIME ZONE・バイナリの列、秒の端数のある日時(Rust の単体試験のみ)。

**English**
- Rust output on the PostgreSQL family now reads DATE and TIMESTAMP columns (resolving "date columns unsupported" for these two types).
- Added a sample using DATE, TIMESTAMP, DECIMAL and VARCHAR columns (`tests/samples/realdb/sqltypes.cbl`) to the real database check. Measured in CI: all 30 combinations (six databases x Python, Laravel, Java, Rust, Go) match the SQLite run on 8 samples.
- Unverified: TIME, TIMESTAMP WITH TIME ZONE and binary columns, and fractional seconds (Rust unit test only).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、TIME などほかの型、PostgreSQL 系の TLS 接続、aruaru-db の確認。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: other types such as TIME, TLS for the PostgreSQL family, and checking aruaru-db. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 Rust の PostgreSQL 出力が暗号化(TLS)接続に対応 / TLS for Rust PostgreSQL output

**日本語**
- Rust と Go の PostgreSQL 系の出力が TLS に対応した(`postgres-native-tls`)。`sslmode` に従い、TLS を使うときは証明書と名前を必ず確かめる。直前の記録の「通信は暗号化なし」はこれで古くなった。
- 実測(CI): 使い捨ての認証局で署名したサーバーに `sslmode=require` でつなぎ、認証局を指定すると見本が成功し、指定しないと証明書の検証で失敗する(SQLCODE -1)。6種の DB の30通りも見本8本がすべて一致。
- 注意: Linux のビルドには OpenSSL の開発用ファイルが必要。TLS を持つサーバーが自己署名の場合は、認証局を指定するか `sslmode=disable` にする。確認は rust-axum と PostgreSQL 17 のみ。

**English**
- Rust and Go output on the PostgreSQL family now supports TLS (`postgres-native-tls`). It follows `sslmode`, and whenever TLS is used the certificate and name are verified. This supersedes the earlier "unencrypted" note.
- Measured in CI: connecting with `sslmode=require` to a server signed by a throwaway CA, the sample succeeds when the CA is trusted and fails certificate verification (SQLCODE -1) when it is not. All 30 combinations on six databases also match on 8 samples.
- Note: building on Linux needs the OpenSSL development files. For a server with a self-signed certificate, trust its CA or use `sslmode=disable`. Only rust-axum with PostgreSQL 17 was checked for TLS.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、MySQL 系の TLS、TIME などほかの型、aruaru-db の確認。期限は 2026-12-05 19:00。pl2pl 関連最優先、実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で README・CLAUDE・PORTING・POLICY を読んで更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Candidates next: TLS for the MySQL family, other types such as TIME, and checking aruaru-db. Deadline 2026-12-05 19:00. pl2pl first, verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, read and update the four docs in Japanese and English, commit, push and update the VPS, reply in Japanese.


## 2026-12-05 MySQL 系の暗号化接続(Rust の出力) / TLS for the MySQL family in Rust output

**日本語**
- `--db mysql|mariadb|tidb` の Rust の出力で、`DATABASE_URL` の末尾に `?sslmode=require`(`ssl-mode=REQUIRED` も可)を付けると暗号化して接続します。証明書と名前を必ず確かめます。指定が無いか `disable` なら、これまでどおり暗号化しません。それ以外の指定(`prefer` など)はエラーにします。
- CI で確認: rust-axum の出力を、本物の MySQL 8.4 と MariaDB 11.4(暗号化必須)に接続。信頼する証明書では見本が正しく動き、信頼しないと証明書の検証で拒否されました。
- データベース6種の実行比較(Python・Laravel・Java・rust-axum・Go)は、`82b6010` で全て成功。TiDB の1回目は Maven の部品の取得失敗で止まり、再実行で成功しました。
- 注意: `go`・`rpoem` などで同じ Rust の部品を使う出力も、Linux のビルドに OpenSSL の開発用ファイルが必要になりました。
- 未確認: TiDB の暗号化接続、rust-axum 以外の出力の暗号化接続、自己署名証明書を Windows で指定する方法、aruaru-db。

**English**
- With `--db mysql|mariadb|tidb`, the Rust output encrypts the connection when `DATABASE_URL` ends with `?sslmode=require` (`ssl-mode=REQUIRED` also works) and always verifies the certificate and name. Without it, or with `disable`, the connection stays unencrypted as before. Other values such as `prefer` are rejected.
- Verified in CI: the rust-axum output against real MySQL 8.4 and MariaDB 11.4 requiring TLS. With the trusted certificate the sample runs correctly; without it the connection is refused by certificate verification.
- The comparison on six databases (Python, Laravel, Java, rust-axum, Go) passes at `82b6010`. The first TiDB run stopped on a Maven download failure and passed on rerun.
- Note: building any Rust output that uses this part (including `go` and `rpoem`) on Linux now needs the OpenSSL development files.
- Unverified: TLS with TiDB, TLS in outputs other than rust-axum, how to trust a self-signed certificate on Windows, and aruaru-db.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、ほかの型(TIME など)への対応と aruaru-db の確認です。期限は 2026-12-05 19:00。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next candidates: other column types (TIME etc.) and checking aruaru-db. Deadline 2026-12-05 19:00. Verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 時刻の型(TIME)の対応と確認 / TIME columns supported and checked

**日本語**
- `EXEC SQL` の `TIME` 型に対応しました。Rust の PostgreSQL 系出力は読み取りを追加し、Python の MySQL 系出力は `9:05:00` の形にならないよう `09:05:00` にそろえます。
- 追加した見本(`tests/samples/realdb/sqltime.cbl`)で、Rust の MySQL 系出力が時刻を `009:05:00` と表示する不具合を見つけて直しました(`62435d5`)。以前の出力には `TIME` 列の表示の誤りがありました。
- CI で確認(`62435d5`): 本物のデータベース6種 × Python・Laravel・Java・rust-axum・Go の30通りで、見本9本がすべて一致。PostgreSQL・MySQL・MariaDB の暗号化接続の確認、`test`、`web-matrix` も成功。
- 未確認: 小数秒つきの `TIME`、時間帯つきの型(`timestamptz`・`timetz`)、バイナリの型、aruaru-db。

**English**
- `TIME` columns in `EXEC SQL` are now supported: the Rust PostgreSQL output decodes them, and the Python output formats MySQL-family values as `09:05:00` rather than `9:05:00`.
- The new sample (`tests/samples/realdb/sqltime.cbl`) exposed a bug where the Rust MySQL-family output printed `009:05:00`; fixed in `62435d5`. Earlier output displayed `TIME` columns wrongly.
- Verified in CI at `62435d5`: all nine samples match on 30 combinations (six real databases × Python, Laravel, Java, rust-axum, Go). The TLS checks for PostgreSQL, MySQL and MariaDB, `test` and `web-matrix` also pass.
- Unverified: `TIME` with fractional seconds, time-zone types (`timestamptz`, `timetz`), binary types and aruaru-db.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、小数秒や時間帯つきの型、aruaru-db の確認です。期限は 2026-12-05 19:00。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to` and `runo` and read the end of `runo/PORTING.md`. Next candidates: fractional seconds, time-zone types and checking aruaru-db. Deadline 2026-12-05 19:00. Verify before claiming done (check CI after pushing), no secrets, no new REST, accepting licence terms needs the user's explicit permission, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 aruaru-db への接続の確認 / Checking the aruaru-db connection

**日本語**
- 手元の WSL で aruaru-db をビルドして起動し、`pl2pl web --backend rust-axum --db aruaru-db` の出力をつないで、COBOL の SQL 見本9本を SQLite の既定の実行と比べました。接続と認証(`ARUARU_USERS` で利用者を作り、`DATABASE_URL=postgres://利用者:パスワード@…?sslmode=disable`)はできます。
- 見つけた aruaru-db の不具合2件(列の並びを省いた `INSERT`、`DECIMAL(10,2)` の列の数え違い)を直して push しました(aruaru-db `2fb025e`、試験64件成功)。
- **一致は9本中4本**です(`sql2`・`sql5`・`sql6`・`sql7`)。残り: `sql1`(行が1つ多い)と `sqltime`(`<` の条件で別の行)は、比較が正しくなく、**誤った結果がエラーなしで返ります**。`sql3`・`sql4` は `NULL` が文字列になります。`sqltypes` は `SUM` が未対応です。
- 現状では、aruaru-db を SQL の比較や `NULL`、集計に頼る変換結果の実行先にするのは勧められません。本番の aruaru-db は入れ替えていません。未確認: rust-axum 以外の出力。

**English**
- Built and ran aruaru-db locally on WSL, connected the output of `pl2pl web --backend rust-axum --db aruaru-db`, and compared the nine COBOL SQL samples with the default SQLite run. Connection and authentication work (create users with `ARUARU_USERS`; `DATABASE_URL=postgres://user:password@…?sslmode=disable`).
- Fixed and pushed two aruaru-db bugs found this way: `INSERT` without a column list, and miscounted columns with `DECIMAL(10,2)` (aruaru-db `2fb025e`, 64 tests pass).
- **Four of nine samples match** (`sql2`, `sql5`, `sql6`, `sql7`). Remaining: `sql1` (one extra row) and `sqltime` (a different row for a `<` condition) compare incorrectly and **return wrong results without an error**. `NULL` becomes a string in `sql3` and `sql4`. `SUM` is unsupported in `sqltypes`.
- For now, aruaru-db is not recommended as a target for converted programs that rely on SQL comparisons, `NULL` or aggregates. The production aruaru-db was not swapped. Unverified: outputs other than rust-axum.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。次の候補は、aruaru-db の比較条件(数値と `<`)、`NULL`、`SUM` の修正と、同じ見本での再確認です。期限は 2026-12-05 19:00。実測してから完了、VPS に負荷をかけない、秘密は書かない、新しい REST は作らない、利用条件への同意は利用者の明示の許可が必要、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Next: fix aruaru-db comparisons (numbers and `<`), `NULL` and `SUM`, and recheck with the same samples. Deadline 2026-12-05 19:00. Verify before claiming done, no load on the VPS, no secrets, no new REST, accepting licence terms needs the user's explicit permission, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 VBA の変換(第1段)と RKintone の新設 / VBA conversion (first step) and the new RKintone

**日本語**
- 追加: `pl2pl vba2py <dir|file> --out <dir>`。書き出した Excel・Access の VBA(`.bas`・`.cls`・`.vba`)を Python にします。Sub/Function、If、For、For Each、Do、While、Select Case、With、配列(1次元)、主な文字列と数値の関数に対応。Excel の `Cells`・`Range`(1マス)はメモリ上の仮の表、Access の `CurrentDb`・`DoCmd.RunSQL`・レコードセットは SQLite です。
- 扱えない行は `NotImplementedError` にしてレポートに出します(`On Error`、範囲の指定、書式、フォームなど)。
- 確認(Windows): 見本1本の出力が、VBA の規則から求めた期待値と一致(`tests/vba_e2e.rs`)。本物の Excel・Access との比較はしていません。`.xlsm`・`.accdb` を直接は読みません(VBE から書き出してください)。`Debug.Print` の数値の前後の空白は再現しません。
- kintone には VBA やマクロの機能はなく、カスタマイズは JavaScript です。kintone の変換は未着手です。
- 新設: [RKintone](https://github.com/aon-co-jp/RKintone)(Rust 製の業務アプリ用データベース、公開、MIT/Apache-2.0、サイボウズとは無関係)。v0.1.0 はアプリ・項目・レコードの Connect API と簡単な画面。CI(Linux・Windows)成功、ブラウザで登録を確認。VPS には clone だけで、サービスは起動していません。
- 未着手: jQuery の追加、Next.js・Nuxt.js・Nest.js への出力、Java 以外の追加の組み合わせ。

**English**
- Added `pl2pl vba2py <dir|file> --out <dir>`: converts exported Excel and Access VBA (`.bas`, `.cls`, `.vba`) to Python. Sub/Function, If, For, For Each, Do, While, Select Case, With, one-dimensional arrays and the main string and number functions. Excel `Cells` and single-cell `Range` use an in-memory sheet; Access `CurrentDb`, `DoCmd.RunSQL` and recordsets use SQLite.
- Unsupported lines (`On Error`, ranges, formatting, forms and so on) raise `NotImplementedError` and are listed in the report.
- Verified (Windows): one sample's output matches the values expected from VBA rules (`tests/vba_e2e.rs`). Not compared with real Excel or Access. `.xlsm` and `.accdb` are not read directly (export the modules from the VBE). The spaces `Debug.Print` puts around numbers are not reproduced.
- kintone has no VBA or macro feature; it is customised with JavaScript. kintone conversion is not started.
- New: [RKintone](https://github.com/aon-co-jp/RKintone), a business-app database in Rust (public, MIT/Apache-2.0, unaffiliated with Cybozu). v0.1.0 offers apps, fields and records over a Connect API plus a small page. CI passes on Linux and Windows; adding a record was checked in a browser. The VPS only has a clone; no service runs.
- Not started: adding jQuery, and output to Next.js, Nuxt.js and Nest.js.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は pl2pl の jQuery・Next.js・Nuxt.js・Nest.js 対応、VBA の対応範囲の拡大、kintone のカスタマイズ JavaScript の解析、RKintone の利用者と権限や CSV 取り込み。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: jQuery, Next.js, Nuxt.js and Nest.js in pl2pl, wider VBA coverage, analysing kintone customisation JavaScript, and users, permissions and CSV import in RKintone. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 Next.js・Nuxt・NestJS・jQuery の出力と kintone の解析 / Next.js, Nuxt, NestJS, jQuery output and kintone analysis

**日本語**
- `pl2pl ir --format nextjs|nuxt|nestjs|jquery` を追加しました。サーバー3種はルートの骨組みで、本体は移植せず 501 を返します。jQuery は各ルートを呼ぶ関数(`client.js`)です。入力として、Nuxt の `server/api`・`server/routes`・`pages/*.vue` と、jQuery の固定 URL の `$.get`・`$.post`・`$.getJSON` も読みます。
- 確認(CI `irjs`、`fd8008a`): 生成した Next.js・Nuxt・NestJS を実際にビルドして起動し、6経路すべてが 501 と `nosniff` を返しました。jQuery のファイルは偽の `$.ajax` で URL とメソッドを確認しました(本物の jQuery とブラウザでは未確認)。
- 追加: `pl2pl kintone <dir> --out <dir>`。kintone のカスタマイズ用 JavaScript から、イベント・項目コード・API の呼び出しを一覧にし(`KINTONE.md`)、RKintone のアプリ定義の下書き(`rkintone-app.json`、型はすべて text)を作ります。処理の中身は変換しません。kintone には VBA やマクロはありません。
- 確認: 単体試験141件成功。見本の下書きが、手元の RKintone でアプリ作成に成功(200)。本物の kintone のカスタマイズでの確認はしていません。
- aruaru-db: `=` 以外の `WHERE` が無視され `DELETE`・`UPDATE` が全行を対象にする不具合を修正(`85aa39a`)。**本番は未入れ替え**(利用者の許可待ち)。

**English**
- Added `pl2pl ir --format nextjs|nuxt|nestjs|jquery`. The three server outputs are route skeletons that answer 501; bodies are not ported. The jQuery output (`client.js`) provides a function per route. Nuxt `server/api`, `server/routes`, `pages/*.vue` and jQuery `$.get`, `$.post`, `$.getJSON` with literal URLs are also read as input.
- Verified (CI `irjs`, `fd8008a`): the generated Next.js, Nuxt and NestJS apps were built and started, and all six routes answered 501 with `nosniff`. The jQuery file was checked with a fake `$.ajax` (not with real jQuery in a browser).
- Added `pl2pl kintone <dir> --out <dir>`: lists events, field codes and API calls found in kintone customization JavaScript (`KINTONE.md`) and drafts an RKintone app definition (`rkintone-app.json`, every field as text). Logic is not converted. kintone has no VBA or macros.
- Verified: 141 unit tests pass; the sample draft created an app in a local RKintone (200). Not tried on real kintone customizations.
- aruaru-db: fixed `WHERE` conditions other than `=` being ignored so `DELETE` and `UPDATE` hit every row (`85aa39a`). **Production not swapped** (waiting for the owner's permission).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は VBA の対応範囲の拡大、RKintone の利用者と権限や CSV 取り込み、aruaru-db の `ORDER BY`・`NULL`・`SUM`。本番の aruaru-db の入れ替えは利用者の許可があるまで行わない。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: wider VBA coverage, users, permissions and CSV import in RKintone, and `ORDER BY`, `NULL` and `SUM` in aruaru-db. Do not swap the production aruaru-db without the owner's permission. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 VBA 変換の結果のずれを修正 / Fixed result differences in VBA conversion

**日本語**
- 直した「黙って違う結果になる」所: (1) 整数型の変数や戻り値に小数を入れると、VBA は丸めます(偶数丸め)が、変換後は小数のままでした。宣言した型(整数・小数・文字列)にそろえます。(2) VBA の引数は既定で参照渡しですが、変換後は呼び出し元に伝わりません。配列でない参照渡しの引数を書き換える行は、未対応としてレポートに出し、実行時に止めます(`ByVal` はそのまま変換)。(3) 配列の引数が関数呼び出しに変換されていました。
- 追加: 2次元以上の配列、1次元の `ReDim` / `ReDim Preserve`。
- 確認(Windows): 単体142件と、見本を実行する通し試験が成功。期待値は VBA の規則から求めたもので、本物の Excel・Access との比較はしていません。
- 未確認・未対応: `On Error`、`Type`、`Format`、整数型の桁あふれ、`.xlsm`・`.accdb` の直接の読み込み。

**English**
- Fixed silent result differences: (1) VBA rounds (banker's rounding) when a fraction is stored into an integer variable or return value; the output now converts to the declared type (integer, floating point, string). (2) VBA passes arguments by reference by default, which the output cannot propagate; writing to a non-array by-reference parameter is now reported as unsupported and stops at run time (`ByVal` converts as before). (3) Array parameters were converted into function calls.
- Added arrays of two or more dimensions and one-dimensional `ReDim` / `ReDim Preserve`.
- Verified (Windows): 142 unit tests and the end-to-end sample run pass. Expected values follow VBA rules; not compared with real Excel or Access.
- Unverified / unsupported: `On Error`, `Type`, `Format`, integer overflow, reading `.xlsm` / `.accdb` directly.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は RKintone の利用者と権限や CSV 取り込み、aruaru-db の `ORDER BY`・`NULL`・`SUM`、VBA の `On Error`。本番の aruaru-db の入れ替えは利用者の許可があるまで行わない。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: users, permissions and CSV import in RKintone, `ORDER BY`, `NULL` and `SUM` in aruaru-db, and `On Error` in VBA. Do not swap the production aruaru-db without the owner's permission. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 RKintone に CSV と読み取り専用トークンを追加 / CSV and a read-only token in RKintone

**日本語**
- RKintone `89403c3`: `rkintone.Records/Import`(1行でも誤りがあれば何も登録しない)、`rkintone.Records/Export`(表計算ソフトで式にならないように `'` を付ける)、読むだけの呼び出しに使う `RKINTONE_READ_TOKEN`。
- 確認: 試験4件成功、CI(Linux・Windows)成功。VPS は clone の更新だけで、サービスは起動していません。
- 未対応: 利用者ごとの権限、64 KiB を超える CSV の取り込み、画面からの CSV 操作。
- このほか、方針の自動配布(`versionless-sync`)が RKintone の4文書に方針を追記しました。

**English**
- RKintone `89403c3`: `rkintone.Records/Import` (nothing is added if any row is invalid), `rkintone.Records/Export` (prefixes `'` so spreadsheets do not run formulas) and `RKINTONE_READ_TOKEN` for read-only calls.
- Verified: 4 tests pass; CI passes on Linux and Windows. The VPS only has an updated clone; no service runs.
- Not supported: per-user permissions, CSV imports above 64 KiB, CSV from the web page.
- Separately, the automatic policy rollout (`versionless-sync`) added policy sections to RKintone's four documents.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db の `ORDER BY`・`NULL`・`SUM`、VBA の `On Error`、RKintone の画面からの CSV 操作と利用者の権限。本番の aruaru-db の入れ替えは利用者の許可があるまで行わない。実測してから完了(push 後は CI も確認)、秘密は書かない、新しい REST は作らない、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: `ORDER BY`, `NULL` and `SUM` in aruaru-db, `On Error` in VBA, CSV from the RKintone page and user permissions. Do not swap the production aruaru-db without the owner's permission. Verify before claiming done (check CI after pushing), no secrets, no new REST, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 aruaru-db の ORDER BY 対応 / ORDER BY in aruaru-db

**日本語**
- aruaru-db に1列の `ORDER BY`(`ASC`・`DESC`)を追加して push しました。COBOL の SQL 見本の一致は9本中6本です。残りは `NULL`(`sql3`・`sql4`)と `SUM`(`sqltypes`)。
- 本番の aruaru-db は入れ替えていません(利用者の許可待ち)。

**English**
- Added single-column `ORDER BY` (`ASC`, `DESC`) to aruaru-db and pushed. Six of nine COBOL SQL samples now match; the rest need `NULL` (`sql3`, `sql4`) and `SUM` (`sqltypes`).
- The production aruaru-db is not swapped (waiting for the owner's permission).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db の `NULL` と `SUM`、VBA の `On Error`、RKintone の利用者の権限。本番の aruaru-db の入れ替えは利用者の許可があるまで行わない。実測してから完了、秘密は書かない、新しい REST は作らない、日英で4文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: `NULL` and `SUM` in aruaru-db, `On Error` in VBA, user permissions in RKintone. Do not swap the production aruaru-db without the owner's permission. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push, update the VPS, reply in Japanese only.


## 2026-12-05 RKintone: 画面から CSV を保存・読み込み / CSV download and import from the web page

**日本語**
- RKintone の画面に「CSV を保存」と「CSV を読み込む」を追加した。保存する CSV は表計算ソフト向けに BOM を付ける。読み込みは UTF-8 のみで、1行でも誤りがあれば何も登録しない(本文は約64KiBまで)。
- 手元のブラウザで確認: 読み込み2件、誤りの行の拒否、Shift_JIS の拒否、保存内容と BOM、CSP 違反なし。`cargo test` 4件成功。
- 未確認: 実際のファイル保存(保存の操作は試験用に差し替えて内容だけ確認)、Excel での表示。利用者ごとの権限は未実装。

**English**
- Added "Download CSV" and "Import CSV" to the RKintone web page. Downloads start with a BOM for spreadsheet software. Imports must be UTF-8 and add nothing if any row is wrong (body limit about 64 KiB).
- Checked in a local browser: two rows imported, a bad row rejected, Shift_JIS rejected, exported content and BOM, no CSP violations. `cargo test`: 4 passed.
- Not verified: an actual file save (the click was intercepted to inspect the content) and display in Excel. Per-user permissions are not implemented.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db の `NULL` と `SUM`、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db の入れ替えは利用者の許可があるまで行わないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: `NULL` and `SUM` in aruaru-db, `On Error` in VBA, per-user permissions in RKintone. Do not swap the production aruaru-db without the user's permission. Verify before claiming done, no secrets, no new REST, update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 aruaru-db: 誤差の出ない SUM / Exact SUM in aruaru-db

**日本語**
- COBOL の見本で `SELECT SUM(AMT)` が失敗していた。分析用の経路(DataFusion)は大文字の列名を見つけられず、組み込みエンジンは `SUM` を知らなかった。組み込みエンジンに、小数を誤差なく足す `SUM(列)`(`WHERE` 可)を追加した。対象が無ければ NULL、数値でない値と桁あふれはエラー。
- 確認: `aruaru-query` 67件、`aruaru-graphql` 24件、`aruaru-wire` 10件が成功。rust-axum の生成アプリで SQL 見本9本中7本が基準の出力と一致。
- 未解決: sql3・sql4(NULL が文字列 "NULL" として保存される)。分析用の経路の大文字の列名は直していないため、`COUNT`・`AVG`・`GROUP BY` は大文字の列名で失敗しうる(未確認)。`SUM` と他の列を並べる形は未対応。
- 本番の aruaru-db は入れ替えていない(利用者の回答は「今はしない」)。

**English**
- `SELECT SUM(AMT)` in a COBOL sample failed: the analytical path (DataFusion) could not find upper-case column names and the built-in engine had no `SUM`. Added an exact decimal `SUM(column)` (with `WHERE`) to the built-in engine. No rows gives NULL; non-numeric values and overflow are errors.
- Verified: 67 `aruaru-query`, 24 `aruaru-graphql` and 10 `aruaru-wire` tests pass; 7 of 9 SQL samples match the reference output in the generated rust-axum app.
- Open: sql3 and sql4 (NULL is stored as the string "NULL"). Upper-case names in the analytical path are not fixed, so `COUNT`, `AVG` and `GROUP BY` may fail with them (unverified). `SUM` mixed with other columns is not supported.
- The production aruaru-db was not swapped (the user answered "not now").

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db の `NULL`、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db は入れ替えないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo` and `aruaru-db`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: `NULL` in aruaru-db, `On Error` in VBA, per-user permissions in RKintone. Do not swap the production aruaru-db. Verify before claiming done, no secrets, no new REST, update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 aruaru-db: NULL の区別と本番の入れ替え / NULL handling and production swap

**日本語**
- 引用符なしの `NULL` を、文字列の `'NULL'` と区別して保存・応答するようにした(`044f742`)。主キー(先頭の列)の NULL はエラー。以前に保存された文字の "NULL" はそのまま。試験が成功し、rust-axum の生成アプリで SQL 見本9本がすべて一致。
- 利用者の指示で本番を入れ替えた(実行ファイルの SHA-256 先頭 `f16d7dd6724b3427`)。対象は `aruaru-main-db`・`aruaru-realdata-db`・`aruaru-pro-db`・`aruaru-runo-db`。事前に本番データの写しで古い版と新しい版の読み出しが一致することを確認(runo の kv_store、pro の10表、realdata の2表。main は表なし)。
- バックアップ: VPS の `/root/adb-backup-20261205/`(旧実行ファイルと各データの tar.gz)。
- 入れ替え後、`aruaru-pro` は DB へ再接続せず 500 になったため再起動し、`/categories`・`/services`・`/jobs`・`/career-agent-programs` が 200。`open-runo-gateway` も再起動し、`/health` 200、接続と移行が成功。本番ゲートウェイ経由の書き込みは試していない(写しでは upsert・読み出し・削除を確認)。
- 今後、`AND`・`OR` などを含む条件はエラーになる。DB を再起動するときは、`aruaru-pro` も再起動する(自動で再接続しない。直す必要がある)。
- 注意: `open-runo-gateway` は起動時に、パスワードを含む接続 URL をログへ書く。伏せる修正とパスワードの交換が必要(未実施)。

**English**
- An unquoted `NULL` is now stored and returned separately from the string `'NULL'` (`044f742`); NULL in the primary key (first column) is an error; previously stored "NULL" text is unchanged. Tests pass and all 9 SQL samples match in the generated rust-axum app.
- At the user's instruction the production binaries were swapped (SHA-256 prefix `f16d7dd6724b3427`) for `aruaru-main-db`, `aruaru-realdata-db`, `aruaru-pro-db` and `aruaru-runo-db`, after checking on copies of the production data that old and new binaries read the same rows (runo kv_store, 10 pro tables, 2 realdata tables; main has none).
- Backup: `/root/adb-backup-20261205/` on the VPS (old binaries and a tar.gz of each data directory).
- `aruaru-pro` did not reconnect and returned 500 until restarted; then `/categories`, `/services`, `/jobs` and `/career-agent-programs` returned 200. `open-runo-gateway` was restarted too (`/health` 200, connected, migrations applied). No write through the production gateway was tried (upsert, read and delete were checked on the copy).
- Conditions with `AND` / `OR` now return errors. Restart `aruaru-pro` whenever its database restarts (it does not reconnect; needs a fix).
- Caution: `open-runo-gateway` logs its connection URL including the password at start. It needs masking and the password should be rotated (not done).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。RKintone に業務テンプレート、自動見積もりのサンプル、Excel・CSV・テンプレートの読み込みと登録を追加します。残りはゲートウェイのログの伏せ字とパスワード交換(交換は利用者の確認が必要)、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Add business templates, a sample auto-quotation app, and import/registration of Excel, CSV and templates to RKintone. Also open: mask the gateway's log and rotate the password (rotation needs the user's confirmation), reconnection in aruaru.pro, `On Error` in VBA, per-user permissions in RKintone. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 RKintone: 表・テンプレート・読み込みと書き出し / Spreadsheet, templates, import and export in RKintone

**日本語**
- RKintone に表の画面を追加した(最初から見えるマス目の線、罫線、書式と色、フォーム部品、簡単な計算式、下のシート見出し、印刷設定)。業務テンプレート24種、テンプレートの登録、自動見積もりのサンプル、Excel・CSV・JSON の読み込みと書き出しを追加。詳しい範囲と未実装は RKintone の README。
- 確認: `cargo test` の API 試験7件が成功。手元のブラウザで自動見積もりの計算、テンプレートの利用と登録、.xlsx の読み込み、Excel 出力の再読み込み、Shift_JIS の CSV、全部の書き出しと読み込みを確認し、CSP 違反なし。
- 未確認・未実装: 本物の Excel との相互確認、印刷の実物。Excel と Kintone の全機能ではない。画面やアプリを HTML5・CSS3・TypeScript・Bootstrap・Python/FastAPI・aruaru-db へ出力する機能はこれから。

**English**
- Added to RKintone: a spreadsheet screen (visible gridlines, borders, formatting and colors, form controls, simple formulas, sheet tabs, print settings), 24 business templates, user templates, a sample auto-quotation sheet, and Excel/CSV/JSON import and export. The RKintone README lists scope and gaps.
- Verified: 7 API tests pass; in a local browser the quotation math, template use and registration, .xlsx import, re-import of the Excel export, a Shift_JIS CSV and a full export/import worked, with no CSP violations.
- Not verified / not done: interoperability with real Excel and real printing. This is not all of Excel or Kintone. Generating HTML5, CSS3, TypeScript, Bootstrap, Python/FastAPI and aruaru-db code from screens and apps is still to come.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は RKintone の画面とアプリを HTML5・CSS3・TypeScript・Bootstrap・Python/FastAPI(Connect 形式、REST は作らない)・aruaru-db へ出力する機能です。残りはゲートウェイのログの伏せ字とパスワード交換(交換は利用者の確認が必要)、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。実測してから完了とし、秘密は書きません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: generate HTML5, CSS3, TypeScript, Bootstrap, Python/FastAPI (Connect style, no REST) and aruaru-db code from RKintone screens and apps. Also open: mask the gateway log and rotate the password (rotation needs the user's confirmation), reconnection in aruaru.pro, `On Error` in VBA, per-user permissions in RKintone. Verify before claiming done, no secrets, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 RKintone: コード出力(分割 / 単一 index、複数言語) / Code generation in RKintone

**日本語**
- RKintone のアプリから、HTML5・CSS3・Bootstrap、TypeScript、Python/FastAPI(Connect 形式)と aruaru-db のコードを ZIP で出力できるようにした。画面は分割か `index.html` 1つ、出力言語と画面の表示言語(ja・en・zh・ko)は複数選択。表は HTML のみ。
- 確認: API 試験8件成功。出力したアプリ(分割・単一)を手元の aruaru-db につなぎ、追加・更新・一覧・削除・各種の拒否を確認。ブラウザで画面、HTML の混入がないこと、表の出力の再計算を確認。`tsc` の型検査は未実行。
- 見つけた制限: aruaru-db はバイナリ形式の整数の引数を正しく読めない(出力したコードは文字で送る)。aruaru-db 側の修正はこれから。

**English**
- RKintone apps can now be downloaded as a ZIP of HTML5/CSS3/Bootstrap, TypeScript, Python/FastAPI (Connect style) and aruaru-db code, with split files or a single `index.html`, several output languages and several UI languages (ja, en, zh, ko). Sheets export as HTML only.
- Verified: 8 API tests pass; the generated app (split and single) against a local aruaru-db (add, update, list, delete, rejections); in a browser the screen, no HTML injection, and recalculation of an exported sheet. `tsc` type checking not run.
- Limit found: aruaru-db does not read binary-format integer parameters correctly (the generated code sends strings). The aruaru-db fix is still to do.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は aruaru-db のバイナリ整数引数の修正、RKintone の残る Excel 機能(結合、列幅、行列の挿入と削除、固定、並べ替え、フィルター、関数、グラフ)、ゲートウェイのログの伏せ字とパスワード交換(交換は利用者の確認が必要)、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: fix binary integer parameters in aruaru-db; remaining Excel features in RKintone (merges, column width, insert/delete rows and columns, freeze, sort, filter, functions, charts); mask the gateway log and rotate the password (rotation needs the user's confirmation); reconnection in aruaru.pro; `On Error` in VBA; per-user permissions in RKintone. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 aruaru-db: 引数の処理の修正 / Parameter handling fixes in aruaru-db

**日本語**
- バイナリ形式で送られた引数(整数・小数・真偽値・文字)を正しく読むようにした。以前は整数が制御文字になって黙って壊れた。日時などの未対応の型は、壊さずにエラーを返す。
- 引数を SQL に展開する処理の安全上の不具合を修正した(1回だけ前から展開し、SQL の文字列の中は置き換えない)。
- 確認: `aruaru-query` 68件、`aruaru-graphql` 24件、`aruaru-wire` 12件が成功。実際の psycopg で整数・小数・真偽値・文字の往復と、日時の拒否を確認。rust-axum の生成アプリの SQL 見本9本が一致。
- 本番の aruaru-db には未反映(利用者の確認待ち)。

**English**
- Binary-format parameters (integers, floats, booleans, text) are now decoded correctly; before, integers silently turned into control characters. Unsupported types such as timestamps now return an error.
- Fixed a safety defect in how parameters are expanded into SQL (expanded once, left to right, never inside SQL string literals).
- Verified: 68 `aruaru-query`, 24 `aruaru-graphql` and 12 `aruaru-wire` tests pass; round trips with the real psycopg client and refusal of binary timestamps; all 9 SQL samples match in the generated rust-axum app.
- Not yet deployed to the production aruaru-db (waiting for the user's confirmation).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。aruaru-db の引数の修正は本番へ未反映で、入れ替えは利用者の確認が必要です。次は RKintone の残る Excel 機能(結合、列幅、行列の挿入と削除、固定、並べ替え、フィルター、関数、グラフ)、ゲートウェイのログの伏せ字とパスワード交換(交換は確認が必要)、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. The aruaru-db parameter fix is not in production; swapping needs the user's confirmation. Next: remaining Excel features in RKintone (merges, column width, insert/delete rows and columns, freeze, sort, filter, functions, charts); mask the gateway log and rotate the password (needs confirmation); reconnection in aruaru.pro; `On Error` in VBA; per-user permissions in RKintone. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 RKintone の表: 計算式の拡張と行列の操作 / RKintone sheets: richer formulas and row/column operations

**日本語**
- 計算式を作り直し(`eval` を使わない)。`+ - * / ^ &`、比較、文字列、`$` つきの参照、IF・IFERROR・AND・OR・NOT・ROUND 系・COUNTIF・SUMIF・VLOOKUP・文字列関数・TODAY などを追加。
- 行と列の挿入・削除(参照を直す)、選んだ行の並べ替え、下へコピー(`Ctrl+D`)。
- 実測: `node scripts/test-formula.js` と `cargo test`(8件)が成功。CI は Windows と Ubuntu で成功(`9be9b86`)。ブラウザで自動見積もり(280000 / 308000)、挿入・削除と元に戻す、並べ替え、CSP 違反なし、出力した HTML の表の再計算を確認。
- 未確認: 本物の Excel との結果の一致。結合、列幅、固定、フィルター、グラフはまだありません。
- 本番の aruaru-db の2回目の入れ替えと、DB パスワードの交換は、利用者の確認待ちです。

**English**
- Formula engine rewritten without `eval`: `+ - * / ^ &`, comparisons, strings, `$` references, IF, IFERROR, AND, OR, NOT, the ROUND family, COUNTIF, SUMIF, VLOOKUP, text functions, TODAY and more.
- Insert and delete rows and columns (references adjusted), sort selected rows, fill down (`Ctrl+D`).
- Verified: `node scripts/test-formula.js` and `cargo test` (8) pass; CI succeeds on Windows and Ubuntu (`9be9b86`). In a browser: the sample quotation (280000 / 308000), insert/delete with undo, sorting, no CSP violations, and recalculation in the exported HTML sheet.
- Unverified: matching real Excel results. Merged cells, column widths, freeze panes, filters and charts are still missing.
- The second production aruaru-db swap and the database password rotation await the user's confirmation.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は RKintone の結合・列幅・固定・フィルター・表示形式・グラフ、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: merged cells, column widths, freeze panes, filters, number formats and charts in RKintone; masking the gateway log; aruaru.pro reconnection; VBA `On Error`; per-user permissions in RKintone. The production aruaru-db swap and the password rotation need the user's confirmation. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 RKintone の表: 列幅・行高・固定・表示形式 / RKintone sheets: sizes, freeze panes and number formats

**日本語**
- 列幅と行高の指定、上の行と左の列の固定、表示形式(整数・小数2桁・桁区切り・円・%)を追加。Connect の `rkintone.Sheets/Layout` で保存し、複製と JSON の書き出し・読み込みにも残ります。
- 行と列の挿入・削除では幅と高さもずれ、元に戻せます。横に動かすと左上の角が消える不具合も直しました。
- 実測: 計算式の試験と `cargo test`(9件)が成功、CI も成功(`af6c1ec`)。ブラウザで円の表示、幅、高さ、固定、挿入と元に戻す、読み直し後の保持、CSP 違反なしを確認。
- 未対応: 列幅と表示形式は Excel の書き出し・読み込みに含みません。出力した HTML の表に固定はありません。テンプレートに登録すると列幅と固定は残りません。
- RKintone には `rustfmt.toml` が無く、`cargo fmt` は無関係な行まで書き換えるので使いません。

**English**
- Added column widths, row heights, frozen top rows and left columns, and number formats (integer, 2 decimals, thousands, yen, percent), saved through the Connect method `rkintone.Sheets/Layout` and kept by copy and JSON export/import.
- Inserting or deleting rows and columns shifts the sizes and can be undone. Fixed the top-left corner disappearing on horizontal scroll.
- Verified: formula tests and `cargo test` (9) pass and CI succeeds (`af6c1ec`). In a browser: yen format, width, height, freeze, insert with undo, persistence after reload, no CSP violations.
- Not supported: widths and formats are not part of Excel import/export, exported HTML sheets do not freeze, and saved templates drop widths and freezing.
- RKintone has no `rustfmt.toml`; do not run `cargo fmt`, which rewrites unrelated lines.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 13:00。次は RKintone の結合・フィルター・条件付き書式・グラフ・Excel 読み書きでの列幅と表示形式、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 13:00. Next: merged cells, filters, conditional formatting, charts and Excel import/export of widths and formats in RKintone; masking the gateway log; aruaru.pro reconnection; VBA `On Error`; per-user permissions in RKintone. The production aruaru-db swap and the password rotation need the user's confirmation. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-05 RKintone の Excel 読み書きを拡張、停止して引き継ぎ / RKintone Excel round-trip, stop and hand-off

**日本語**
- Excel の読み込みと書き出しに、書式・罫線・列幅・行高・固定・数の表示形式を追加(`f1eeee4`、CI 成功、VPS のソース反映)。
- 確認: この書き出しで作った試験ファイルを本物の Excel で開き、値・式・書式・大きさ・固定を確認。ブラウザで書き出しと読み込みの往復が43マスで差なし(既定フォント修正後)。Excel で作ったファイルは、読み取り処理をその XML で確認(ファイル全体の取り込み操作は未実行)。
- 未対応: 日付の表示形式、結合、フィルター、条件付き書式、グラフ。
- 利用者がパソコンを終了するため、1分ごとの繰り返しはここで停止しました。
- 未回答: 本番の aruaru-db を安全修正版(`de21286`)へ入れ替えるか。DB パスワードを交換するか(起動ログに接続 URL が出るため推奨)。

**English**
- Excel import and export now carry styles, borders, column widths, row heights, frozen panes and number formats (`f1eeee4`, CI passed, VPS source updated).
- Verified: a test file from this writer opens in real Excel with the expected values, formulas, styles, sizes and freezing; the browser round trip showed no differences over 43 cells (after fixing the default font). For an Excel-made file the readers were checked on its XML (a full import was not run).
- Not supported: date formats, merged cells, filters, conditional formatting, charts.
- The one-minute loop was stopped because the user is shutting down the PC.
- Unanswered: whether to swap the production aruaru-db to the safety-fix version (`de21286`), and whether to rotate the database password (recommended, since the start-up log prints the connection URL).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。次は RKintone の結合・フィルター・条件付き書式・日付の表示形式・グラフ、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error`、RKintone の利用者の権限です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。実測してから完了とし、秘密は書かず、新しい REST は作りません。日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映をしてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Next: merged cells, filters, conditional formatting, date formats and charts in RKintone; masking the gateway log; aruaru.pro reconnection; VBA `On Error`; per-user permissions in RKintone. The production aruaru-db swap and the password rotation need the user's confirmation. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS. Reply in Japanese.


## 2026-12-06 RKintone の表: フィルター / RKintone sheets: filter

**日本語**
- 見出しのマスを選んで「フィルター」を押すと、列の値で行を絞り込めます。文字は「含む」、`>=100` `<>済` のような比較も使え、複数の列を重ねられます。対象は見出しの下の、空の行まで(合計行が続いていれば対象に入ります)。
- 絞り込み中は、隠れた行を選択・書式・消去・写し・印刷の対象にしません。行列の挿入と削除、並べ替え、下へコピー、貼り付けは先に解除が必要です。罫線は隠れた行にもかかります。
- フィルターは保存せず、表を開き直すと解除されます。出力した HTML や Excel には含まれません。
- 実測: 計算式の試験(フィルターを含む)と `cargo test` 9件が成功。ブラウザで絞り込み、2列の重ねがけ、矢印移動の飛び越し、並べ替えの拒否、解除、CSP 違反なしを確認。印刷物の見た目は未確認。
- 本番の aruaru-db の入れ替えと DB パスワードの交換は、利用者の確認待ちです。

**English**
- Select a heading cell and press Filter to show only matching rows: plain text means "contains", comparisons such as `>=100` or `<>done` work, and several columns combine. The range runs from below the heading to the first empty row (adjacent total rows are included).
- While filtered, hidden rows are excluded from selection, formatting, clearing, copying and printing. Insert/delete, sort, fill down and paste require clearing the filter first. Borders still apply to hidden rows.
- Filters are not saved and clear when the sheet is reopened; they are not part of HTML or Excel export.
- Verified: formula tests (including filtering) and `cargo test` (9) pass; in a browser: filtering, two columns combined, arrow keys skipping hidden rows, sort refusal, clearing, no CSP violations. Printed appearance not checked.
- The production aruaru-db swap and the database password rotation await the user's confirmation.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: merged cells, conditional formatting, date formats, charts and per-user permissions in RKintone; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Verify before claiming done, no secrets, no new REST. Every time, update README, CLAUDE, PORTING and POLICY in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.


## 2026-12-06 RKintone の表: 写真・動画のアップロードと動画 URL の再生 / RKintone sheets: photos, videos and video links

**日本語**
- 表のマスに、写真(PNG・JPEG・GIF・WebP、10MB まで)と動画(MP4・WebM、100MB まで)をアップロードして置けます。写真(表紙)を押すと開いて再生します。動画には表紙の写真を後から付けられます。
- YouTube・Vimeo・ニコニコ動画の URL を置くと、押したときに再生します。URL はそのまま保存せず、サイトと動画の番号だけを保存します。
- 中身は `<データのファイル>.media` フォルダーに保存し、Connect(`rkintone.Media/Create・Append・Read・List・Delete・Prune`)で分けて送受信します。全体で 1GB・1000 件まで。種類は先頭のバイトでも確かめます。SVG は受け付けません。
- 注意: YouTube の表紙は表を開くと Google の画像サーバーから読み込みます。再生すると各動画サイトに接続します。
- 注意: JSON の書き出しに写真・動画の中身は含まれません(別の環境では「見つかりません」になります)。バックアップはデータのファイルと `.media` フォルダーを一緒に取ってください。Excel・印刷・出力した HTML では、写真と動画は文字(動画 URL はリンク)になります。
- 実測: `cargo test` 10件と node の試験が成功。ブラウザで写真と約5MBの WebM のアップロード、表紙、写真の表示、動画の再生、YouTube の埋め込み表示(音を出さないため自動再生を切って確認)、開き直し後の保持、CSP 違反なし。
- 未確認: MP4 の再生、Vimeo とニコニコの実際の再生、100MB 近いファイル。アプリのレコードの添付欄は次の作業です。

**English**
- Sheet cells can hold uploaded photos (PNG, JPEG, GIF, WebP up to 10 MB) and videos (MP4, WebM up to 100 MB); clicking the picture opens or plays it, and a poster photo can be added to a video.
- YouTube, Vimeo and Niconico URLs can be placed and played on click; only the site and video id are stored.
- Files live in the `<data file>.media` folder and travel in chunks over Connect (`rkintone.Media/Create, Append, Read, List, Delete, Prune`), limited to 1 GB and 1000 files; the content is checked against its type and SVG is refused.
- Note: YouTube thumbnails load from Google's image server when a sheet is open, and playing contacts the video site.
- Note: JSON export does not include media bytes; back up the data file together with the `.media` folder. Excel, print and exported HTML show media as text (video links as links).
- Verified: `cargo test` (10) and node tests pass; in a browser: uploading a photo and a ~5 MB WebM, posters, showing the photo, playing the video, the YouTube embed (autoplay disabled for the test to avoid sound), persistence after reload, no CSP violations.
- Unverified: MP4 playback, real Vimeo and Niconico playback, files near 100 MB. An attachment field for app records is next.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone のアプリのレコードの写真・動画欄、結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: photo/video fields in RKintone app records, merged cells, conditional formatting, date formats, charts, per-user permissions; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.


## 2026-12-06 RKintone のアプリ: 写真・動画の項目 / RKintone apps: photo and video fields

**日本語**
- アプリの項目の型に `photo`(写真)と `video`(動画)を追加しました。レコード追加でファイルを選んで送れます。動画はファイルの代わりに YouTube・Vimeo・ニコニコの URL も入れられます。一覧の表紙を押すと表示・再生します。
- 「未使用の写真・動画を削除」は、レコード・表・テンプレートのどこからも使われていないものだけを消します。
- 不具合の修正: 別の環境へ JSON を読み込むと、同じ番号の別の写真を指すことがありました。同じ写真(番号・名前・種類・大きさが一致)がある場合だけ参照を残し、それ以外は「見つかりません」にします。
- 実測: `cargo test` 10件と node の試験が成功。ブラウザで、項目の作成、写真の送信と表示、YouTube の URL の表紙、知らない URL の拒否、CSP 違反なし、表の画面が引き続き動くことを確認。
- 未対応・未確認: レコードの編集画面、出力した Python・TypeScript アプリでの写真と動画(番号の文字として扱います)。アプリ画面の動画ファイル送信は表と同じ処理で、アプリ画面では未実行です。

**English**
- App fields gain the types `photo` and `video`. Adding a record uploads the chosen file; a video may instead be a YouTube, Vimeo or Niconico URL. Clicking the picture in the list shows or plays it.
- "Remove unused media" deletes only files not referenced by any record, sheet or template.
- Fixed: importing JSON into another instance could point at a different photo with the same number. References are now kept only when the same file (number, name, type, size) exists; otherwise they show as not found.
- Verified: `cargo test` (10) and node tests pass; in a browser: creating the fields, uploading and showing a photo, the YouTube thumbnail, rejecting an unknown URL, no CSP violations, and the sheet page still working.
- Not supported / unverified: a record edit screen, and media in generated Python/TypeScript apps (treated as id text). Video file upload from the app page uses the same code as sheets but was not run there.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone のレコードの編集画面、結合・条件付き書式・日付の表示形式・グラフ・利用者の権限、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: a record edit screen in RKintone, merged cells, conditional formatting, date formats, charts, per-user permissions; masking the gateway log; aruaru.pro reconnection; VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.


## 2026-12-06 RKintone: 実用の自動見積もりと業務アプリ24種 / A usable quotation sheet and 24 business apps

**日本語**
- 自動見積もりを実務向けの「御見積書」に作り直しました。品目と数量を入れると、単価表から単価と単位が入り、金額・値引き・消費税・合計が出ます。単価表は右側にあり、印刷範囲(A1:E26)の外です。値引き率と税率は変えられます。単価表に無い品目は単価を直接入力します。
- 業務アプリのひな形を24種類追加しました。事務所: 顧客、案件、タスク、経費精算、備品、来客、稟議、問い合わせ。店舗: 商品台帳、在庫、日次売上、予約、発注、衛生点検。製造・品質: 受入検査、工程内検査、出荷検査、不具合報告、是正処置、設備点検、測定器の校正、生産日報、ヒヤリハット、変化点管理。
- 計算項目(`calc:式`、`+ - * /`、`round` `floor` `ceil`)を追加し、不良率や在庫などをサーバーで自動計算します。
- レコードの編集と検索を追加しました。画面は先頭500件を表示・検索します。
- 実測: `cargo test`(単体2件・API 11件)と node の試験が成功。ブラウザで見積書の自動計算(合計 290,765 円まで手計算と一致)、生産日報の作成・追加・編集・検索、CSP 違反なし。印刷範囲の行数と列数を確認(紙への印刷は未確認)。
- 注意: 既に使っているデータでは、最初に登録された古いサンプルは変わりません。テンプレートの「自動見積もり・見積書」から新しい表を作ってください。税の端数処理などは自社の規定と、各業務の項目は現場と合わせて確認してください。法令や規格(インボイス、ISO など)への適合は確認していません。
- 未対応: 出力した Python・TypeScript アプリは計算項目を自動計算しません。承認の流れや利用者ごとの権限はありません。

**English**
- Rebuilt the quotation sheet for real use: enter item and quantity and the unit price and unit come from a price list, with amounts, discount, consumption tax and total. The price list sits outside the print range (A1:E26); rates are editable; items not in the list take a typed price.
- Added 24 app templates for offices (customers, deals, tasks, expenses, assets, visitors, approvals, inquiries), shops (products, stock, daily sales, reservations, orders, hygiene) and manufacturing and quality (incoming, in-process and shipping inspection, defects, corrective actions, equipment checks, gauge calibration, production reports, near misses, change control).
- Added calculated fields (`calc:expression` with `+ - * /`, `round`, `floor`, `ceil`) computed on the server, plus record editing and search (the first 500 records).
- Verified: `cargo test` (2 unit, 11 API) and node tests pass; in a browser: quotation totals matching a hand calculation, creating the production report app, adding, editing and searching, no CSP violations. Print range dimensions checked; printing on paper not checked.
- Note: existing data keeps the old sample; create a new sheet from the quotation template. Check rounding rules and fields against your own practice; compliance with laws or standards (invoice system, ISO) was not verified.
- Not supported: generated Python/TypeScript apps do not compute calculated fields; no approval workflow or per-user permissions.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の出力アプリの計算項目対応、利用者の権限と承認、一覧の集計とグラフ、結合・条件付き書式・日付の表示形式、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: calculated fields in generated apps, per-user permissions and approvals, totals and charts, merged cells, conditional formatting, date formats, masking the gateway log, aruaru.pro reconnection, VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.


## 2026-12-06 RKintone の出力アプリ: 計算項目と写真・動画の項目 / Generated apps: calculated and media fields

**日本語**
- 出力する Python(FastAPI)アプリが、計算項目をサーバーで計算するようになりました(`eval` は使わない)。画面の入力欄には計算項目を出しません。
- 写真と動画の項目は、出力アプリでは URL を入れる文字の欄です(アップロードはありません)。`https://` の値だけリンクにします。
- 実測: `cargo test`(単体2件・API 11件)成功。「生産日報」のひな形から出力したアプリを手元の aruaru-db につなぎ、追加・更新・一覧で良品数 494、達成率 100、不良率 1.2、0 で割る場合は空欄になることを確認。式の計算は RKintone と同じ試験値で一致。ブラウザで入力欄に計算項目が無いことと、値がそのまま文字で出ることを確認(静的サーバーでの表示確認で、画面からの保存は未実行)。
- 未確認: TypeScript の型検査(`tsc`)。

**English**
- The generated Python (FastAPI) app now computes calculated fields on the server (no `eval`), and its form omits them.
- Photo and video fields become URL text fields in generated apps (no uploads); only `https://` values are linked.
- Verified: `cargo test` (2 unit, 11 API) passes. An app generated from the production-report template, connected to a local aruaru-db, gave 494 good units, 100 achievement and 1.2 defect rate on add, update and list, and blank on division by zero. The expression results match RKintone's test values. In a browser the form has no calculated inputs and values render as plain text (checked with a static server; saving from the screen was not run).
- Unverified: TypeScript type checking (`tsc`).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の一覧の集計とグラフ、利用者の権限と承認、結合・条件付き書式・日付の表示形式、ゲートウェイのログの伏せ字、aruaru.pro の再接続、VBA の `On Error` です。本番の aruaru-db の入れ替えと DB パスワードの交換は利用者の確認が必要です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: totals and charts for RKintone lists, per-user permissions and approvals, merged cells, conditional formatting, date formats, masking the gateway log, aruaru.pro reconnection, VBA `On Error`. The production aruaru-db swap and password rotation need the user's confirmation. Run no tests that play sound. Verify before claiming done, no secrets, no new REST. Every time, update the four docs in Japanese and English, commit, push, update the VPS and write a resume message. Reply in Japanese.


## 2026-12-06 kintone 相互変換・aruaru-db 本番入れ替え・パスワード交換 / kintone conversion, aruaru-db production swap, password rotation

**日本語**
- pl2pl `3a942df`: `pl2pl kintone` がフィールド定義 JSON から `rkintone-import.json` を出力します(全試験成功)。
- RKintone: kintone のファイルと URL での取り込み・書き出しを追加しました。本物の kintone アカウントでは未確認です。
- RPoem `d24e81d`: ログの接続先 URL を伏せ字にしました(本番の gateway は未入れ替え)。
- 本番(承認済み): aruaru-db の 4 サービスを安全性の修正版に入れ替え、旧版とデータを `/root/adb-backup-20261206/` に退避しました。入れ替え後のエラーは 0、公開サイトは 200 でした。
- 本番(承認済み): runo の DB パスワードを交換しました。新しい方は接続でき、古い方は拒否されます。旧パスワードを含む env の退避ファイルが VPS に残っています(無効な値です)。gateway にはログの URL 行を除く設定を足しました。

**English**
- pl2pl `3a942df`: `pl2pl kintone` writes `rkintone-import.json` from a field definition JSON (all tests pass).
- RKintone: added file and URL conversion from and to kintone; not verified against a real kintone account.
- RPoem `d24e81d`: connection URLs are masked in logs (production gateway not replaced).
- Production (approved): swapped four aruaru-db services to the safety-fix build, keeping old binaries and data in `/root/adb-backup-20261206/`. No errors afterwards; public sites returned 200.
- Production (approved): rotated the runo database password. The new one connects and the old one is rejected. Backup env files holding the old (dead) password remain on the VPS. The gateway now drops log lines containing URLs.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・一覧の集計・セル結合です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions, list totals and merged cells in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 一覧の集計 / Record totals

**日本語**
- アプリの画面に「集計」を追加しました。数と計算の項目の件数・合計・平均・最小・最大を、全体と、文字・選択・日付(月ごと)の項目別に表示します(`rkintone.Records/Summary`、読み取りトークンでも可、まとまりは500まで)。
- 保存されている全レコードが対象で、画面の検索の絞り込みは反映しません。
- 確認: 単体5件・API12件の試験と、ブラウザで経費精算アプリの月別集計。

**English**
- Added a "Totals" panel to apps: count, sum, average, min and max of number and calculated fields, overall and grouped by a text, choice or date (per month) field (`rkintone.Records/Summary`, allowed with the read token, up to 500 groups).
- It covers all stored records and ignores the on-screen search filter.
- Verified: 5 unit and 12 API tests, and monthly totals of the expenses app in a browser.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・セル結合・グラフです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions, merged cells and charts in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 集計の棒グラフ / Bar chart of totals

**日本語**
- 「集計」でまとめる項目を選ぶと、まとまりごとの横棒グラフを表示します。項目と値(合計・平均・最小・最大)を選べます。負の値は左へ伸びます。狭い画面では縮めて表示します。
- 確認: ブラウザで棒の位置と幅(正負の値)、狭い画面での表示、CSP 違反なし。単体5件・API12件の試験も成功。折れ線・円グラフはありません。

**English**
- Choosing a group field in "Totals" now draws a horizontal bar chart per group, with a selectable field and value (sum, average, min, max). Negative values extend left; it shrinks on narrow screens.
- Verified in a browser: bar positions and widths (positive and negative), narrow-screen layout, no CSP violations; 5 unit and 12 API tests pass. No line or pie charts.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・表のセル結合です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and merged cells in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 表のセル結合 / Merged cells in sheets

**日本語**
- 表に「セル結合」「結合解除」を追加しました。左上以外の中身は確認してから消します。元に戻せます。
- 行や列の挿入・削除で結合範囲も移動します。矢印キーは結合の外へ出ます。印刷と Excel(.xlsx)の読み書きにも反映します。
- 結合を含む範囲の並べ替えと下へコピーはできません。絞り込み中は結合せずに表示します。**コード出力(HTML など)には結合は反映されません**。
- 確認: API13件・単体5件・数式の試験と、ブラウザでの結合・移動・挿入・元に戻す・再読み込み・印刷用の表・xlsx の書き出しと読み戻し。本物の Excel では未確認です。

**English**
- Added Merge and Unmerge to sheets. Content outside the top-left cell is cleared after confirmation; undo works.
- Inserting or deleting rows and columns moves merges; arrow keys leave a merged cell; printing and .xlsx import/export include merges.
- Sorting and fill-down are refused on ranges with merges; merges are not drawn while filtering. **Generated code (HTML and so on) does not include merges.**
- Verified: 13 API tests, 5 unit tests, formula tests, and in a browser merge, navigation, insert, undo, reload, the print table and an xlsx round trip. Not checked in real Excel.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限・条件付き書式です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and conditional formatting in RKintone. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 ホームページビルダー / Website builder

**日本語**
- `/site` にホームページビルダーを追加しました。部品はクリックかドラッグで追加し、「移動」のつまみや ↑↓ で並べ替えます。文字はページ上で直接直せます。変更は自動保存し、元に戻せます。
- 部品: 大見出し帯・見出し・文章・写真・ボタン・箇条書き・表・横並びカード・動画(URL かファイル)・お問い合わせ(メールへのリンク)・アプリのレコード一覧・区切り線・余白。
- 応用: 複数ページとメニュー、色・文字の形・本文の幅、ひな形5種(白紙・会社・お店・工場・作品集)、PC/タブレット/スマホ幅の確認。
- 「公開用に書き出す」は HTML・style.css・写真の ZIP です。中身をそのまま Web サーバーに置きます。**自動で公開する機能はありません**。アプリの一覧を置くと、その内容が公開されます(書き出し前に確認します)。
- API: `rkintone.Sites/List|Get|Create|Save|Delete`。リンクは https・http・mailto・tel・ページ内のみ。全体の書き出し・読み込みと、未使用写真の削除にもサイトを含めます。
- 確認: 単体5件・API14件の試験。ブラウザで、ひな形作成、全部品の追加、ページ上の文字の入力、写真アップロード、元に戻す、自動保存、書き出した ZIP の中身(文字はエスケープ)と表示、CSP 違反なし。ドラッグはブラウザのドラッグイベントを発生させて確認し、**実際のマウスでのドラッグとスマホのタッチ操作は未確認**です。入力フォームの送信受付、独自ドメインへの公開はありません。

**English**
- Added a website builder at `/site`. Add blocks by click or drag, reorder with the grip or arrows, edit text on the page. Changes autosave and can be undone.
- Blocks: hero, heading, text, image, button, list, table, cards, video (URL or file), contact (mail link), app record list, divider, spacer.
- Advanced: multiple pages with a menu, colours, font and width, five templates (blank, company, shop, factory, portfolio), PC/tablet/phone preview.
- Export produces a ZIP of HTML, style.css and media to place on any web server. **There is no automatic publishing.** App record lists make those records public (confirmed before export).
- API: `rkintone.Sites/List|Get|Create|Save|Delete`. Links are limited to https, http, mailto, tel and pages. Full export/import and media pruning include sites.
- Verified: 5 unit and 14 API tests; in a browser template creation, every block, typing on the page, image upload, undo, autosave, the exported ZIP content (text escaped) and its rendering, no CSP violations. Drag and drop was checked with dispatched drag events; **a real mouse drag and touch were not verified**. No form submission handling or domain publishing.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。RKintone のホームページビルダー(/site)を続けて強化してください(部品の追加、スマホ用メニュー、フォーム、公開手順など)。あとは利用者ごとの権限と条件付き書式です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Keep improving the RKintone website builder at /site (more blocks, mobile menu, forms, publishing steps), then per-user permissions and conditional formatting. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 ホームページビルダー: 写真のドロップ・配色・よくある質問 / Builder: photo drop, colour sets, FAQ

**日本語**
- パソコンの写真(png・jpeg・gif・webp、一度に20枚まで)をページへドラッグすると、写真の部品になります。写真が未設定の枠は、押すとファイルを選べます。
- 配色6種をワンクリックで切り替えられます。
- 「よくある質問」の部品を追加しました(公開ページでは押すと答えが開きます)。
- 確認: 単体5件・API14件の試験と、ブラウザで写真のドロップ(ドラッグの信号をプログラムから送出)、写真以外の拒否、配色の切り替え、質問の書き出し、CSP 違反なし。実際のマウスでのドロップと、空の枠を押すファイル選択は未確認です。

**English**
- Dragging photos from the computer (png, jpeg, gif, webp, up to 20) onto the page creates image blocks. An empty photo frame opens the file chooser.
- Six one-click colour sets.
- New FAQ block (answers open on click on the published page).
- Verified: 5 unit and 14 API tests, and in a browser a photo drop (dispatched drag events), rejection of non-images, colour switching, FAQ export, no CSP violations. A real mouse drop and the click-to-choose frame were not verified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。RKintone のホームページビルダー(/site)の強化(スマホ用メニュー、2列の写真と文章、公開手順)と、利用者ごとの権限・条件付き書式を進めてください。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Keep improving the RKintone website builder (mobile menu, two-column image and text, publishing steps), then per-user permissions and conditional formatting. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 ホームページビルダー: スマホ用メニュー・写真と文章・公開手順 / Builder: mobile menu, image and text, publishing steps

**日本語**
- 幅600px以下では「☰ メニュー」を押すとメニューが開きます(スクリプトなし)。
- 「写真と文章」の2列の部品を追加しました。そろえを「右」にすると写真が右になり、狭い画面では縦に並びます。
- 書き出す ZIP に公開の手順 `PUBLISH.txt` を入れました。
- 確認: 単体5件・API14件の試験と、ブラウザで広い幅と375px幅のメニュー・2列の並び、右寄せ、書き出しの内容、CSP 違反なし。実機のスマホでは未確認です。

**English**
- At 600px or narrower, the menu opens from a "☰" button (no scripts).
- New two-column "image and text" block; align right puts the image on the right; stacks on narrow screens.
- The export ZIP now includes publishing steps in `PUBLISH.txt`.
- Verified: 5 unit and 14 API tests, and in a browser the menu and columns at wide and 375px widths, right alignment, export contents, no CSP violations. Not checked on a real phone.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限と条件付き書式、ホームページビルダーのさらなる強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and conditional formatting in RKintone, plus further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 表の条件付き書式 / Conditional formatting in sheets

**日本語**
- 範囲を選んで「条件付き書式」を押し、条件(`>100`・`<=0`・`=済`・`<>0`・含む文字)を入れると、合うマスに上の「塗り」と「文字色」を当てます。空のマスには当てません。「条件を消す」で外せます。
- 値の変更にその場で追従し、行や列の挿入・削除で範囲も移動します。印刷にも反映します。**Excel の読み書きとコード出力には反映されません**。
- 確認: 数式の試験、単体5件・API14件の試験と、ブラウザで適用・値の変更・印刷用の表・行の挿入・解除・元に戻す、CSP 違反なし。

**English**
- Select cells, press "Highlight if" and enter a condition (`>100`, `<=0`, `=done`, `<>0`, or contained text); matching cells take the current fill and text colours. Empty cells are skipped. "Clear rules" removes them.
- Updates as values change, moves with inserted or deleted rows and columns, and applies to printing. **Not carried into .xlsx import/export or generated code.**
- Verified: formula tests, 5 unit and 14 API tests, and in a browser apply, value change, print table, row insert, clear, undo, no CSP violations.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限、表のグラフ、ホームページビルダーのさらなる強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions and sheet charts in RKintone, plus further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 表のグラフ / Charts in sheets

**日本語**
- 左の列が項目名、右が数の範囲を選んで「グラフ」を押すと、棒・折れ線・円グラフを表示し、SVG 画像で保存できます。1行目が文字なら系列名になります(系列は8つまで)。円は最初の系列の正の値だけです。
- グラフは表に保存されず、印刷や Excel にも含まれません。
- 確認: 試験(単体5件・API14件・数式とグラフのデータ)と、ブラウザで3種類の描画、円の割合の合計100%、SVG 保存、CSP 違反なし。

**English**
- Select a range with labels on the left and numbers to the right and press "Chart" for bar, line or pie, saveable as SVG. A text first row names the series (up to 8). Pie uses the positive values of the first series.
- Charts are not stored in the sheet and are not part of printing or Excel files.
- Verified: tests (5 unit, 14 API, formula and chart data) and in a browser all three types, pie percentages summing to 100%, SVG save, no CSP violations.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の利用者ごとの権限、ホームページビルダーのさらなる強化、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: per-user permissions in RKintone, further website builder work, and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 利用者ごとの権限 / Per-user permissions

**日本語**
- 環境変数 `RKINTONE_USERS` に JSON ファイルを指定すると、利用者ごとのトークンを使えます。例: `[{"name":"clerk","token_sha256":"<64桁>","write":true,"apps":[1]}]`。`apps` は `"all"` かアプリ番号の一覧で、省略はできません。
- トークンのハッシュは `rkintone hash-token`(標準入力、16文字以上)で作ります。ファイルにトークンそのものは書きません。
- アプリを限った利用者は、そのアプリのレコードの閲覧(`write:true` なら追加・更新・削除・CSV 読み込み)だけができます。表・サイト・写真と動画・全体の書き出しは使えません。`apps:"all"` で `write:false` は読み取り専用です。
- 画面は利用者向けに隠していないので、許可されない操作はエラー表示になります。写真・動画の項目は表示できません。承認の流れと、利用者ごとの操作記録はありません。設定の変更は再起動で反映します。
- 確認: 単体5件・API15件の試験と、起動した実サーバーに curl で許可・拒否(403・401)。**画面からの利用者ログインは未確認**です。

**English**
- Point `RKINTONE_USERS` at a JSON file to use per-user tokens, e.g. `[{"name":"clerk","token_sha256":"<64 hex>","write":true,"apps":[1]}]`. `apps` is `"all"` or a list of app numbers and cannot be omitted.
- Create hashes with `rkintone hash-token` (stdin, 16+ characters). The file never holds the token itself.
- App-limited users can only read records of their apps (add, update, delete and CSV import with `write:true`). Sheets, sites, media and full export are denied. `apps:"all"` with `write:false` is read-only.
- The UI is not tailored per user, so disallowed actions show errors; photo and video fields cannot be displayed. No approval flow or per-user audit log. Changes need a restart.
- Verified: 5 unit and 15 API tests, and allow/deny (403, 401) with curl against a running server. **Using a user token through the UI was not verified.**

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化、利用者の画面対応、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: further website builder work, per-user UI, and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 画面を利用者の権限に合わせる / UI follows user permissions

**日本語**
- トップ画面が `rkintone.Session/Me` で権限を聞き、アプリを限った利用者には作成・ひな形・kintone・全体の入出力・コード出力・他の画面へのリンクを、読み取り専用には追加・編集・削除・取り込みを隠します。利用者名も表示します。トークンを替えると前の利用者の表示を消します。
- 許可の判定はサーバーが行います(隠すのは見た目だけです)。表とホームページの画面は合わせていません。
- 確認: 単体5件・API15件の試験と、ブラウザで管理者と「読み取り専用・アプリ限定」の利用者を切り替えて表示を確認。直前の記録の「画面からの利用は未確認」はこの範囲で解消です。

**English**
- The top page asks `rkintone.Session/Me` and hides creation, templates, kintone, full import/export, code output and other pages from app-limited users, and add/edit/delete/import from read-only users. It shows the user name and clears the previous user's view when the token changes.
- Permission checks happen on the server; hiding is cosmetic. The sheet and website pages are not tailored.
- Verified: 5 unit and 15 API tests, and in a browser switching between the admin and a read-only app-limited user. This resolves the earlier "UI use not verified" for the top page.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化と、pl2pl と RKintone の連携です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: further website builder work and pl2pl-RKintone integration. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 SQL の表定義から RKintone のアプリへ / SQL table definitions to RKintone apps

**日本語**
- `pl2pl sql2rkintone <dir|file> --out <dir>` を追加しました。`CREATE TABLE`(`.sql`・`.ddl`)から `rkintone-package.json` と説明 `RKINTONE.md` を出します。そのまま RKintone の `rkintone.Data/Import` に渡せます。
- 数の型は数値、`date` は日付、`enum` は選択、ほかは文字にします。`NOT NULL` で既定値や自動採番がない列は必須にします。**データ、主キー、外部キー、索引、ビューは移しません**。方言のすべてには対応していません(読めない列は説明に出します)。
- 確認: pl2pl の試験と、MySQL と PostgreSQL 風の見本を変換して、起動した RKintone に取り込み、アプリ2つと項目の型を確認。

**English**
- Added `pl2pl sql2rkintone <dir|file> --out <dir>`: from `CREATE TABLE` in `.sql`/`.ddl` it writes `rkintone-package.json` plus `RKINTONE.md`; post the JSON to RKintone's `rkintone.Data/Import`.
- Numeric types become numbers, `date` dates, `enum` choices, everything else text. `NOT NULL` columns without a default or auto number are required. **Data, primary and foreign keys, indexes and views are not moved.** Not every dialect is covered; unread columns are listed.
- Verified: pl2pl tests, and converting MySQL- and PostgreSQL-style samples, importing into a running RKintone and checking the two apps and field types.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は sql2rkintone のデータ(INSERT)対応、ホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp`, then read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: INSERT data support in sql2rkintone and further website builder work. No audio tests. Verify before reporting done, never write secrets, add no new REST. Update the four documents in Japanese and English each iteration, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 sql2rkintone が INSERT のデータも取り込む / sql2rkintone now moves INSERT data

**日本語**
- `pl2pl sql2rkintone`(c98a544)は、CREATE TABLE に加えて INSERT 文の行を RKintone のレコードとして `rkintone-package.json` に入れます。
- 列の指定がない INSERT は表の列順で対応させます。型に合わない任意の値(例: `0000-00-00`)は空にし、必須の値が無い行や列数が合わない行は飛ばして件数を報告します。
- 実測: cargo test 全件成功(単体145件ほか)。見本の SQL(日本語の表名、引用符のエスケープ、NULL)を一時 RKintone に取り込み、Records/List で 2 件を確認しました。
- 未確認・非対応: INSERT 以外(COPY など)のデータは移しません。すべての SQL 方言と大きなダンプは確認していません。取り込みは 4MiB までです。

**English**
- `pl2pl sql2rkintone` (c98a544) now puts rows from INSERT statements into `rkintone-package.json` as RKintone records, in addition to CREATE TABLE.
- INSERTs without a column list follow the table's column order. Optional values that do not fit the type (e.g. `0000-00-00`) are blanked; rows missing a required value or with a wrong column count are skipped and counted in the report.
- Measured: all cargo tests pass (145 unit tests plus others). A sample dump (Japanese table name, escaped quote, NULL) was imported into a temporary RKintone and Records/List returned the 2 records.
- Unverified / unsupported: data outside INSERT (e.g. COPY) is not moved. Not every SQL dialect or large dumps were tried. Import is limited to 4MiB.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、表・サイト画面を利用者の権限に合わせることです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: improve the website builder and make the sheet and site pages follow user permissions. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone ホームページビルダー: 写真ギャラリーと部品の貼り付け / RKintone website builder: photo gallery and block paste

**日本語**
- RKintone(9978355)に「写真ギャラリー」の部品を足しました。写真はまとめて選べます(1部品30枚まで)。公開ページでは写真を押すと大きく表示し、もう一度押すと戻ります。スクリプトは使いません。
- 部品を Ctrl+C / Ctrl+V(またはボタン)でコピー・貼り付けできます。別のページや別のサイトにも貼れます。「ページを複製」も足しました。
- 実測: cargo test 全件、数式・グラフの試験が成功。ブラウザで、2枚の写真の追加、コピーと貼り付け(キー操作はスクリプトから送信)、ページの複製、保存、書き出し内容、拡大表示を確認しました。
- 未確認: 実物のキーボードとマウス、実機のスマホ、書き出した ZIP を別の Web サーバーに置いた表示。

**English**
- RKintone (9978355) gains a photo gallery block. Several photos can be picked at once (up to 30 per block). On the published page, clicking a photo enlarges it and clicking again closes it, without any script.
- Blocks can be copied and pasted with Ctrl+C / Ctrl+V (or buttons), also across pages and sites. A "duplicate page" button was added.
- Measured: all cargo tests and the formula/chart tests pass. In the browser: adding two photos, copy and paste (key events sent by script), page duplication, saving, export contents and the enlarged view were checked.
- Unverified: a physical keyboard and mouse, a real phone, and the exported ZIP served by another web server.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーのさらなる強化と、表・サイト画面を利用者の権限に合わせることです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work, and make the sheet and site pages follow user permissions. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: 表とホームページの画面を利用者の権限に合わせる / RKintone: sheet and site pages follow permissions

**日本語**
- RKintone(6bc45ad)で、閲覧のみの利用者には表とホームページの画面の編集操作を出さないようにしました。表の閲覧・書き出し・グラフ、サイトの閲覧・表示幅の切り替え・書き出しは使えます。
- アプリを限った利用者には、表とホームページの画面を使えないことを表示します。拒否はこれまでどおりサーバーが行います。
- 実測: cargo test 全件成功。テスト用の利用者(閲覧のみ・アプリ限定・管理者)を一時サーバーに作り、実ブラウザで3通りの表示と、閲覧のみで編集が変わらないことを確認しました。確認後、一時の設定は削除しました。
- 未確認: すべての操作を1つずつ閲覧のみで試してはいません(変更はサーバーが拒否します)。

**English**
- In RKintone (6bc45ad), read-only users no longer see editing controls on the sheet and website pages. They can still view and export sheets, draw charts, view sites, switch preview widths and export them.
- Users limited to certain apps are told these two pages are not available to them. The server still enforces the rules.
- Measured: all cargo tests pass. With temporary test users (read only, app limited, admin) on a temporary server, the three views and the fact that a read-only edit changes nothing were checked in a real browser. The temporary settings were removed afterwards.
- Unverified: not every operation was tried one by one as a read-only user (the server rejects changes).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、RKintone の申請・承認の流れ(kintone のプロセス管理相当)です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work and an approval workflow in RKintone (like kintone process management). No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: 申請・承認の流れ(kintone のプロセス管理相当) / RKintone: approval workflow

**日本語**
- RKintone(29bcec8)で、アプリごとに状態(例: 下書き→申請中→承認)と操作を設定できるようになりました。一覧に状態と操作ボタンが出て、状態の欄にマウスを置くと履歴(日時・利用者・操作)が見えます。
- 操作ごとに実行できる利用者を限れます。状態の末尾に ! を付けると、その状態のレコードは編集と削除ができません。
- API は Connect の `rkintone.Process/Set` と `rkintone.Records/Act` です。書き出し・読み込みで設定と状態・履歴も移ります。
- 実測: cargo test 全件成功(流れの試験を追加)、数式・グラフの試験も成功。実ブラウザで、例の流れを保存し、申請→承認と進めて固定されることと履歴を確認しました。
- 限界: トークンを利用者ごとに分けていない場合と管理者トークンは、どの操作も実行でき、履歴の利用者は空です。通知、条件分岐、複数人の全員承認はありません。CSV と kintone 用の書き出しには状態を含めません。kintone のプロセス管理設定の取り込みは未対応です。

**English**
- RKintone (29bcec8) now lets each app define statuses (e.g. draft, requested, approved) and actions. The record list shows the status and action buttons; hovering the status shows the history (time, user, action).
- Actions can be limited to named users. A status ending with ! locks its records against editing and deletion.
- The API is Connect: `rkintone.Process/Set` and `rkintone.Records/Act`. Data export and import carry the settings, statuses and history.
- Measured: all cargo tests pass (a workflow test was added), as do the formula and chart tests. In a real browser the sample workflow was saved, a record was requested and approved, and the lock and history were checked.
- Limits: without per-user tokens, and with the admin token, every action is allowed and the history has no user name. No notifications, conditional branches or all-approver steps. CSV and kintone exports omit statuses. Importing kintone process settings is not supported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone のプロセス管理設定の取り込みと、ホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone process management settings and improve the website builder. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: kintone のプロセス管理も相互変換 / RKintone: kintone process management converts both ways

**日本語**
- RKintone(014fa48)の kintone 取り込みで、プロセス管理の設定(`/k/v1/app/status.json` の応答)と、レコードの今の状態を引き継ぐようになりました。ファイル取り込みでは JSON を任意で選びます。URL 取り込みでは自動で読み、読めない場合は注意を出してレコードの取り込みを続けます。
- 書き出しの ZIP には、申請・承認の設定があるとき `process.json` が入ります。
- 実測: cargo test 全件成功(往復の試験を追加)。実ブラウザでファイルから取り込み、状態・操作ボタン・書き出しを確認しました。
- 限界: kintone の担当者と操作の実行条件、編集禁止の指定、実行できる利用者の指定は移りません。レコードの状態と履歴は kintone へは移りません。実際の kintone アカウントでの URL 取り込み、書き出した `process.json` の kintone への登録は未確認です。

**English**
- RKintone's (014fa48) kintone import now carries process management settings (the `/k/v1/app/status.json` response) and each record's current status. For file import the JSON is optional. URL import reads it automatically and, if it cannot, adds a warning and still imports the records.
- The export ZIP contains `process.json` when the app has a workflow.
- Measured: all cargo tests pass (a round-trip test was added). In a real browser a file import was done and the status, action buttons and export were checked.
- Limits: kintone assignees and action conditions, locked statuses and allowed users are not carried over. Record statuses and history do not move to kintone. URL import against a real kintone account and registering the exported `process.json` in kintone are unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化と、pl2pl の kintone 変換にプロセス管理を足すことです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work, and add process management to pl2pl's kintone conversion. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 pl2pl kintone がプロセス管理の設定も取り込み本文に入れる / pl2pl kintone now includes process settings

**日本語**
- `pl2pl kintone`(c7de907)は、フォルダーに kintone のプロセス管理の JSON(`app/status` の応答)があると、`rkintone-import.json` の `status` に入れます。RKintone に取り込むと状態・操作・レコードの状態が引き継がれます。
- 実測: cargo test 全件成功。定義・レコード・プロセス管理の見本を変換し、一時の RKintone に取り込んで、設定とレコードの状態を確認しました。
- 限界: 該当する JSON がフォルダーに2つ以上あるときは選びません。担当者と実行条件は移りません。実際の kintone の応答では確認していません。

**English**
- `pl2pl kintone` (c7de907) now puts a kintone process management JSON (`app/status` response) found in the folder into the `status` field of `rkintone-import.json`. Importing it into RKintone carries statuses, actions and record statuses over.
- Measured: all cargo tests pass. A sample definition, records and process JSON were converted and imported into a temporary RKintone, and the settings and record status were checked.
- Limits: nothing is chosen when the folder holds more than one matching JSON. Assignees and conditions are not carried. Not checked against real kintone responses.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はホームページビルダーの強化です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more website builder work. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone ホームページビルダー: 地図・ページの説明・アイコン・公開前チェック / RKintone website builder: map, descriptions, icon, pre-publish check

**日本語**
- RKintone(38e679f)に「地図」の部品を足しました。住所と「地図で開く」ボタンを表示します。地図は埋め込まず、押したときだけ地図のサイトを開きます。
- ページごとの説明(検索や共有で出る文)と、タブの小さな絵(PNG)を設定でき、書き出す HTML に入ります。
- 「公開前チェック」で、説明の無いページ、写真や代替文字の無い部品、リンク先の無いボタン、見本のメールアドレスなどを一覧にします。
- 実測: cargo test 全件成功。実ブラウザで追加・保存・チェックの表示と、書き出した HTML の内容を確認しました。
- 未確認: 実際の検索結果や共有での見え方、公開した Web サーバーでの表示。地図のリンクは開いて確かめていません。

**English**
- RKintone (38e679f) gains a map block showing an address and an "open in maps" button. No map is embedded; the map site opens only when clicked.
- Each page can have a description (used by search and sharing) and the site a tab icon (PNG); both go into the exported HTML.
- "Pre-publish check" lists pages without descriptions, blocks missing photos or alt text, buttons without links, sample e-mail addresses and so on.
- Measured: all cargo tests pass. In a real browser adding, saving, the check output and the exported HTML were verified.
- Unverified: how search results and sharing actually look, display on a published web server; the map link was not opened.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の一覧の絞り込みと通知など kintone 相当の残り機能です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining kintone-like features in RKintone such as saved list filters and notifications. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: 保存した一覧(絞り込みと並べ替え) / RKintone: saved list views

**日本語**
- RKintone(5195cc2)で、アプリごとに一覧を保存できるようになりました。条件(同じ・違う・含む・大小)と並べ替えを画面の選択欄で指定し、上の「一覧」で切り替えます。申請・承認の状態も条件にできます。
- API は `rkintone.Views/Set` と、`rkintone.Records/List` の `view` です。データの書き出し・読み込みで一覧も移ります。
- 実測: cargo test 全件成功(試験を追加)。実ブラウザで保存、絞り込みと並び順、追加後も一覧が保たれること、削除を確認しました。
- 限界: 条件はすべて満たす場合だけ(「または」は無し)。画面の欄は3つまでです。列の選択はできません。集計と CSV の書き出しは全レコードが対象です。kintone の一覧設定の取り込みは未対応です。

**English**
- RKintone (5195cc2) can now save list views per app. Conditions (equal, different, contains, greater/less) and sorting are chosen with drop-downs and switched with the "view" selector. Workflow status can be a condition.
- The API is `rkintone.Views/Set` and the `view` field of `rkintone.Records/List`. Data export and import carry views.
- Measured: all cargo tests pass (a test was added). In a real browser saving, filtering and order, keeping the view after adding a record, and deletion were checked.
- Limits: conditions are combined with "and" only. The screen offers three condition rows. Columns cannot be chosen. Totals and CSV export still cover all records. kintone view settings are not imported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone の一覧設定の取り込みと、レコードのコメント機能です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone view settings and add record comments. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: レコードのコメント / RKintone: record comments

**日本語**
- RKintone(15d2c9b)で、レコードごとにコメントを書けるようになりました。一覧の ID の下のボタンから開き、日時と利用者名が残ります。固定された状態のレコードにも書けます。閲覧のみの利用者は読むだけです。
- API は `rkintone.Records/Comment` です。データの書き出し・読み込みでコメントも移ります。
- 実測: cargo test 全件成功(試験を追加)。実ブラウザで投稿、改行と記号がそのまま文字として出ること、件数の表示を確認しました。
- 限界: 1レコード200件、1件3000バイトまで。コメントの編集と削除はできません。通知と宛先の指定はありません。kintone のコメントの取り込み、CSV への出力はありません。

**English**
- RKintone (15d2c9b) now supports comments on records. Open them from the button under the ID; time and user name are kept. Comments can be added to locked records too. Read-only users can only read.
- The API is `rkintone.Records/Comment`. Data export and import carry comments.
- Measured: all cargo tests pass (a test was added). In a real browser posting, display of line breaks and markup as plain text, and the count were checked.
- Limits: 200 comments per record, 3000 bytes each. Comments cannot be edited or deleted. No notifications or mentions. kintone comments are not imported and CSV omits them.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は kintone の一覧設定の取り込みです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: import kintone view settings. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 kintone の一覧設定も相互変換(RKintone と pl2pl) / kintone view settings convert both ways

**日本語**
- RKintone(c8733fe)は kintone の一覧設定(`/k/v1/app/views.json` の応答)をファイルでも URL でも取り込み、書き出しの ZIP に `views.json` を入れます。pl2pl(73e04d7)は、フォルダー内の一覧設定を `rkintone-import.json` に入れます。
- 取り込める条件は、`=` `!=` `>` `>=` `<` `<=` `like`、値が1つの `in` / `not in` を `and` でつないだものです。それ以外の条件を持つ一覧は、余分なレコードを出さないよう丸ごと取り込まず、注意を出します。並べ替えは1つ目だけです。
- 実測: 両方の cargo test が全件成功。pl2pl で変換した見本を一時の RKintone に取り込み、一覧の絞り込み結果と書き出しを確認しました。
- 未確認: 実際の kintone の応答、書き出した `views.json` の kintone への登録。書き出しの状態の項目コードは「ステータス」固定です。kintone の `like` と RKintone の「含む」は一致の仕方が同じとは確かめていません。

**English**
- RKintone (c8733fe) imports kintone view settings (`/k/v1/app/views.json` response) from a file or by URL and puts `views.json` in the export ZIP. pl2pl (73e04d7) includes view settings found in a folder in `rkintone-import.json`.
- Supported conditions: `=`, `!=`, `>`, `>=`, `<`, `<=`, `like`, and single-value `in` / `not in`, joined with `and`. A view with any other condition is skipped entirely with a warning, so that it never shows extra records. Only the first sort key is used.
- Measured: all cargo tests pass in both. A sample converted by pl2pl was imported into a temporary RKintone and the filtered list and export were checked.
- Unverified: real kintone responses and registering the exported `views.json` in kintone. The exported status field code is fixed as "ステータス". Whether kintone `like` matches the same way as RKintone "contains" was not checked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の残りの機能(グラフの保存、ホームページビルダーの強化)です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining RKintone features (saved charts, website builder). No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone ホームページビルダー: お知らせと別ページへの移動 / RKintone website builder: news block and moving blocks

**日本語**
- RKintone(6f3684e)に「お知らせ」の部品を足しました。ボタンで今日の日付の項目が一番上に増え、公開ページでは日付と内容を並べます。
- 部品の設定欄の「別のページへ移す」で、部品を別のページの最後へ移せます。
- 実測: cargo test 全件成功。実ブラウザでお知らせの追加、別ページへの移動と元に戻す操作、保存、書き出した HTML を確認しました。
- 限界: お知らせは1部品30件までです。過去分の自動整理、RSS、日付順の自動並べ替えはありません。公開した Web サーバーでの表示は未確認です。

**English**
- RKintone (6f3684e) gains a news block. A button adds an item dated today at the top; the published page lists dates and text.
- "Move to page" in a block's settings moves the block to the end of another page.
- Measured: all cargo tests pass. In a real browser adding news, moving a block and undo, saving and the exported HTML were checked.
- Limits: 30 items per news block. No archiving, RSS or automatic date ordering. Display on a published web server is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の残りの機能(グラフの保存など)と pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: remaining RKintone features (such as saved charts) and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: グラフを表に保存 / RKintone: charts kept with sheets

**日本語**
- RKintone(2c4cbba)で、グラフの窓の「表の下に置く」を押すと、グラフが表の下に残るようになりました(1つの表に12個まで)。値を直すと描き直し、行や列の挿入・削除に範囲が追従します。「外す」で消せます。
- 実測: cargo test 全件、数式・グラフの試験が成功。実ブラウザで保存、値の変更の反映、行の挿入での範囲の移動、開き直し、削除を確認しました。
- 限界: Excel への書き出し、印刷、コード出力、テンプレートにはグラフを含めません。グラフの題名・色・大きさは指定できません。絞り込みで隠れた行はグラフからも除きます。

**English**
- In RKintone (2c4cbba), "keep below" in the chart window now keeps a chart under the sheet (up to 12 per sheet). It redraws when values change and its range follows row and column insertion and deletion. "Remove" deletes it.
- Measured: all cargo tests and the formula/chart tests pass. In a real browser keeping, updating on value change, range shift on row insert, reload and removal were checked.
- Limits: charts are not included in Excel export, print, code output or templates. No chart title, color or size settings. Rows hidden by a filter are also left out of the chart.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はグラフの Excel 書き出しや印刷への対応と pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: charts in print and Excel export, and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 RKintone: 保存したグラフを印刷 / RKintone: kept charts are printed

**日本語**
- RKintone(4567830)の印刷で、表の下に置いたグラフを表の後に印刷するようになりました。印刷設定の「表の下のグラフも印刷」で外せます(初期は入)。画面で確認にも出ます。
- 実測: cargo test 全件、数式・グラフの試験が成功。実ブラウザで、印刷の呼び出し(window.print は差し替え)、印刷内容にグラフが入ること・外せること、画面で確認の表示を確かめました。
- 未確認: 実際の紙や PDF への印刷結果、改ページの位置。Excel の書き出しにはグラフを含めません。

**English**
- Printing in RKintone (4567830) now prints the charts kept below a sheet after the table. "Print kept charts" in print settings (on by default) turns it off. The on-screen preview shows them too.
- Measured: all cargo tests and the formula/chart tests pass. In a real browser (with window.print replaced) the print content with and without charts and the preview were checked.
- Unverified: actual paper or PDF output and page break positions. Excel export still omits charts.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次はグラフの Excel 書き出しと pl2pl です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `github.com/aon-co-jp/pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem`, and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: charts in Excel export, and pl2pl. No sound tests. Report done only after measuring, write no secrets, add no new REST. Each time update README, CLAUDE, PORTING and POLICY in JA/EN, commit, push, update the VPS and write a resume message. Reply in Japanese only.


## 2026-12-06 VBA の On Error GoTo を変換 / Converting VBA On Error GoTo

**日本語**
- `vba2py` が、よくある形の `On Error GoTo ラベル` … `Exit Sub/Function` … `ラベル:` を Python の `try / except` に直します。未対応の行(`NotImplementedError`)と名前の変換漏れ(`NameError`)は、エラー処理に飲み込ませず外へ出します。
- 型つきの `Function` の戻り値を、VBA と同じ初期値(数値は 0、文字列は空)から始めるように直しました。以前は `None` から始まり、戻り値への足し込みが実行時に失敗しました。
- 確認: `cargo test` 全件成功(単体 146 件)。見本を変換して Python で実行し、`10`・`-1`(0 で割った場合)・`6` を確認。
- 未対応(レポートに出ます): `On Error Resume Next`、`Resume`、`Err` オブジェクト、ラベルへ普通の流れが落ちる形、1 手続きに複数の `On Error`。
- 注意: Python 側で起きるその他の例外もエラー処理へ入ります。VBA でエラーになる条件と完全には一致しません。Office の実物との比較は未確認です。

**English**
- `vba2py` now turns the common `On Error GoTo label` ... `Exit Sub/Function` ... `label:` form into Python `try / except`. Unsupported lines (`NotImplementedError`) and missed names (`NameError`) are re-raised, not swallowed.
- Typed `Function` results now start at the VBA default (0 for numbers, empty string). They used to start as `None`, so accumulating into the result failed at run time.
- Verified: all `cargo test` pass (146 unit tests). A converted sample run in Python printed `10`, `-1` (division by zero) and `6`.
- Not supported (reported): `On Error Resume Next`, `Resume`, the `Err` object, fall-through into the label, several `On Error` statements in one procedure.
- Note: other Python exceptions also reach the handler, so error conditions do not match VBA exactly. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は pl2pl の VBA 変換(`On Error Resume Next` など)と RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: more VBA conversion in pl2pl (such as `On Error Resume Next`) and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の On Error Resume Next を変換 / Converting VBA On Error Resume Next

**日本語**
- `vba2py` が `On Error Resume Next` から `On Error GoTo 0`(または手続きの終わり)までの単純な文を、1 文ずつ `try / except` で包みます。未対応の行と名前の変換漏れは飲み込まず外へ出します。
- 確認: `cargo test` 全件成功(単体 147 件)。見本を Python で実行し、0 除算のあとも続いて `next`・`0`・`1` が出て、`GoTo 0` の後の 0 除算では止まることを確認。
- 制限: `If` などの条件式や 1 行 `If` でのエラーは飛ばさずに止まります。`If` の中に書いた `On Error` 文と `Err` オブジェクトは未対応です(レポートに出ます)。Office の実物との比較は未確認です。

**English**
- `vba2py` now wraps each simple statement between `On Error Resume Next` and `On Error GoTo 0` (or the end of the procedure) in `try / except`. Unsupported lines and missed names are re-raised.
- Verified: all `cargo test` pass (147 unit tests). A converted sample continued past a division by zero (`next`, `0`, `1`) and stopped at the one after `GoTo 0`.
- Limits: errors in block conditions or one-line `If` still stop the program. `On Error` inside a block and the `Err` object are unsupported (reported). Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の `Err` オブジェクトと RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: the VBA `Err` object and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の Err オブジェクトを変換 / Converting the VBA Err object

**日本語**
- `vba2py` が `Err.Number`・`Err.Description`・`Err.Source`・`Err.Clear`・`Err.Raise 番号, ソース, 説明` を変換します。`On Error` のエラー処理に入ると `Err` に内容が入ります。
- 確認: `cargo test` 全件成功(単体 148 件)。見本を Python で実行し、`25`・`1001:zero`・`11`(0 除算)・`0`(`Clear` の後)を確認。
- 制限: 番号を合わせるのは 0 除算(11)・桁あふれ(6)・添字の範囲外(9)・型の不一致(13)と `Err.Raise` だけで、ほかは -1 です。説明文は英語です。`Err.Raise` の名前つき引数は未対応(レポートに出ます)。`Exit Sub` で `Err` が消える動きは再現していません。Office の実物との比較は未確認です。

**English**
- `vba2py` now converts `Err.Number`, `Err.Description`, `Err.Source`, `Err.Clear` and `Err.Raise number, source, description`. Entering an `On Error` handler fills `Err`.
- Verified: all `cargo test` pass (148 unit tests). A converted sample run in Python printed `25`, `1001:zero`, `11` (division by zero) and `0` (after `Clear`).
- Limits: only division by zero (11), overflow (6), subscript out of range (9), type mismatch (13) and `Err.Raise` keep their VBA numbers; others are -1. Descriptions are in English. Named arguments to `Err.Raise` are unsupported (reported). Clearing `Err` on `Exit Sub` is not reproduced. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining pl2pl items. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 RKintone: レコードの複製 / RKintone: copying records

**日本語**
- レコードの行に「複製 / Copy」ボタンを追加しました。内容(写真・動画を含む)を新しいレコードの入力欄に写し、直してから追加できます。状態が固定されたレコードも複製できます。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで写真と YouTube の URL を持つレコードを複製し、件名だけ変えて追加すると、新しいレコードに同じ写真と動画が入ることを確認。
- 未確認: 実際のマウスやスマートフォンでの操作。写真と動画は同じファイルを 2 件が参照します。

**English**
- Each record row now has a "Copy" button. It fills the new-record form with the record's values (photos and videos included) so you can edit and add. Locked records can be copied too.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser, copying a record with a photo and a YouTube URL, changing only the title and adding it produced a new record with the same photo and video.
- Unverified: operation with a real mouse or phone. Both records refer to the same media file.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining pl2pl items. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 RKintone: 見出しのクリックで並べ替え / RKintone: sort by clicking headers

**日本語**
- レコード一覧の見出し(ID・状態・各項目)を押すと、昇順 → 降順 → 元の順に切り替わります。数は数として比べ、空欄はいつも後ろです。写真と動画の項目は対象外です。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで金額の昇順・降順・解除、件名、ID の降順と ▲▼ の表示を確認。
- 制限: 画面に読み込んだ先頭 500 件の中だけを並べ替えます。保存した表示の並びは変わりません。実際のマウスやスマートフォンでの操作は未確認です。

**English**
- Clicking a header of the record list (ID, status, fields) cycles ascending, descending and original order. Numbers compare as numbers and blanks always come last. Photo and video columns are excluded.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: amount ascending, descending and reset, title, ID descending and the arrow marks.
- Limits: only the first 500 loaded records are sorted; saved views are unchanged. Not tried with a real mouse or phone.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining pl2pl items. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の組み込み関数を追加 / More VBA built-in functions

**日本語**
- `vba2py` に `Round`(偶数への丸め)・`Fix`・`Sgn`・`Sqr`・`String`・`Space`・`IsNumeric`・`IsEmpty`・`IIf`・`StrReverse`・`LTrim`・`RTrim`・`InStrRev`・`Format` を追加しました。以前は、レポートに出ないまま実行時に名前のエラーになるものがありました。
- 確認: `cargo test` 全件成功(単体 149 件)。見本を Python で実行し、VBA の規則どおりの出力を確認。
- 制限: `Format` は数の書式 `0`・`0.00`・`#,##0`・`#,##0.00` だけで、ほかは実行時に止まります。`Collection`、`Debug.Print a, b`(カンマ区切り)、`GoTo`、日付の関数は未対応です。まだ知らない関数はレポートに出ず、実行時に `NameError` になります。Office の実物との比較は未確認です。

**English**
- `vba2py` gained `Round` (banker's), `Fix`, `Sgn`, `Sqr`, `String`, `Space`, `IsNumeric`, `IsEmpty`, `IIf`, `StrReverse`, `LTrim`, `RTrim`, `InStrRev` and `Format`. Some of these used to pass unreported and fail at run time with a name error.
- Verified: all `cargo test` pass (149 unit tests). A converted sample printed the output expected from VBA rules.
- Limits: `Format` handles only the number patterns `0`, `0.00`, `#,##0` and `#,##0.00`; others stop at run time. `Collection`, comma-separated `Debug.Print`, `GoTo` and date functions are unsupported. Functions still unknown are not reported and raise `NameError` at run time. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の未知の関数をレポートに出すこと、`Collection`、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: report unknown VBA functions, `Collection`, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の知らない関数をレポートに出す / Reporting unknown VBA functions

**日本語**
- `vba2py` が、知らない名前の呼び出し(`CreateObject(...)`、`Now()`、`DateAdd(...)` など)をレポートに出し、その行は `NotImplementedError` にします。以前は、レポートに出ないまま実行時に `NameError` になりました。
- 確認: `cargo test` 全件成功(単体 150 件)。見本の変換で `CreateObject` と `Now()` の 2 行がレポートに出ること、同じモジュールの関数は通ることを確認。
- 制限: かっこを付けない参照(`x = Now`)は変数とみなすため、この確認にかかりません。別のモジュールの関数の呼び出しもレポートに出ます(今の出力はモジュール間の読み込みをしないため)。

**English**
- `vba2py` now reports calls to unknown names (`CreateObject(...)`, `Now()`, `DateAdd(...)` and so on) and emits `NotImplementedError` for that line. They used to pass unreported and fail at run time with `NameError`.
- Verified: all `cargo test` pass (150 unit tests). A sample conversion reported the `CreateObject` and `Now()` lines, and functions of the same module still convert.
- Limits: a reference without parentheses (`x = Now`) is treated as a variable and is not caught. Calls into other modules are reported too, since the output does not import across modules.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の日付の関数や `Collection`、モジュール間の呼び出し、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: VBA date functions, `Collection`, cross-module calls, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の Collection を変換 / Converting VBA Collection

**日本語**
- `vba2py` が `As Collection` で宣言した変数の `New Collection`・`Add 値, キー`・`Remove`・`Count`・`Item`・`c(番号またはキー)`・`For Each` を変換します。番号は 1 から、キーは大文字小文字を区別しません。
- 確認: `cargo test` 全件成功(単体 151 件)。見本を Python で実行し、件数・取り出し・削除と、同じキーの追加で `Err.Number` が 457 になることを確認。
- 制限: `Add` の Before / After と名前つき引数、かっこ付きの `c.Add(x)`、`Variant` や引数で受け渡して型が分からない変数の `Add` は未対応です。`Dictionary` は未対応。Office の実物との比較は未確認です。

**English**
- For variables declared `As Collection`, `vba2py` now converts `New Collection`, `Add value, key`, `Remove`, `Count`, `Item`, `c(index or key)` and `For Each`. Indexes start at 1 and keys ignore case.
- Verified: all `cargo test` pass (151 unit tests). A converted sample run in Python showed counts, lookups and removal, and `Err.Number` 457 when adding a duplicate key.
- Limits: `Add` with Before / After or named arguments, the parenthesised `c.Add(x)` form, and `Add` on variables whose type is not declared as Collection are unsupported. `Dictionary` is unsupported. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の `Dictionary` や日付の関数、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: VBA `Dictionary`, date functions, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の Dictionary を変換 / Converting Scripting.Dictionary

**日本語**
- `vba2py` が `Scripting.Dictionary`(`CreateObject` と `New` の両方)の `Add`・`d(キー)` の読み書き・`Exists`・`Item`・`Keys`・`Items`・`Count`・`Remove`・`RemoveAll`・`For Each` を変換します。
- 確認: `cargo test` 全件成功(単体 152 件)。見本を Python で実行し、値の更新・キーの一覧・削除と、同じキーの追加で `Err.Number` が 457 になることを確認。
- 制限: `CompareMode`(大文字小文字を区別しない設定)は未対応です。辞書だと分からない書き方(引数で受け取るだけの変数など)は変換できません。Office の実物との比較は未確認です。

**English**
- `vba2py` now converts `Scripting.Dictionary` (via `CreateObject` or `New`): `Add`, reading and writing `d(key)`, `Exists`, `Item`, `Keys`, `Items`, `Count`, `Remove`, `RemoveAll` and `For Each`.
- Verified: all `cargo test` pass (152 unit tests). A converted sample run in Python showed updates, key listing, removal and `Err.Number` 457 on a duplicate key.
- Limits: `CompareMode` is unsupported. Variables that cannot be recognised as dictionaries (such as ones only received as parameters) are not converted. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の日付の関数と RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: VBA date functions and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の日付の関数を変換 / Converting VBA date functions

**日本語**
- `vba2py` が `Now`・`Date`・`DateSerial`・`DateAdd`・`Year`・`Month`・`Day`・`Hour`・`Minute`・`Second`、日付への日数の加減と日付どうしの差、`Format` の `yyyy mm dd hh nn ss` を変換します。
- 確認: `cargo test` 全件成功(単体 153 件)。見本を Python で実行し、月末の繰り下げ(1/31 の 1 か月後が 2/28)、`DateSerial` の月や日のはみ出し、日数の差、26 時間後の時刻を確認。
- 制限: 日付の文字列化は日本語 Windows の既定の形に固定です。`#1/31/2026#` の日付リテラル、`DateDiff`、`DateValue`、曜日の書式は未対応です。Office の実物との比較は未確認です。

**English**
- `vba2py` now converts `Now`, `Date`, `DateSerial`, `DateAdd`, `Year`, `Month`, `Day`, `Hour`, `Minute`, `Second`, adding days to dates, differences between dates, and `Format` with `yyyy mm dd hh nn ss`.
- Verified: all `cargo test` pass (153 unit tests). A converted sample run in Python showed month-end clamping (one month after Jan 31 is Feb 28), `DateSerial` roll-over, day differences and the time 26 hours later.
- Limits: dates print in the default Japanese Windows form. Date literals (`#1/31/2026#`), `DateDiff`, `DateValue` and weekday formats are unsupported. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は VBA の日付リテラルや `DateDiff`、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: VBA date literals and `DateDiff`, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 RKintone サイトビルダー: ご利用の流れ / RKintone website builder: steps block

**日本語**
- ホームページビルダーに「ご利用の流れ」の部品を追加しました。番号つきの手順を、右の欄で追加・並べ替え(↑)・削除でき、見出しと説明は画面の上でも直せます。手順は30件までです。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで部品の追加、手順の追加と並べ替え、保存、書き出し用の HTML(番号つきの一覧)と CSS を確認。
- 未確認: 実際のマウスやスマートフォンでの操作、公開した Web サーバー上での表示。

**English**
- The website builder has a new "Steps" block: a numbered process list whose steps can be added, moved up and removed in the side panel, with titles and text editable on the canvas. Up to 30 steps.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: adding the block, adding and reordering steps, saving, and the exported HTML (ordered list) and CSS.
- Unverified: a real mouse or phone, and display on a published web server.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の日付リテラルと DateDiff / VBA date literals and DateDiff

**日本語**
- `vba2py` が日付リテラル `#月/日/年#` と `DateDiff`(`yyyy`・`q`・`m`・`d`・`y`・`h`・`n`・`s`)を変換します。`DateDiff` は VBA と同じく、またいだ区切りの数を数えます。
- 確認: `cargo test` 全件成功(単体 154 件)。見本を Python で実行し、年またぎの年・月・四半期が 1、分の区切り、負の日数、文字列の中の `#...#` がそのまま残ることを確認。
- 未対応: 時刻を含むリテラル、`2026-01-31` などほかの書き方、`DateDiff` の週(`w`・`ww`)。Office の実物との比較は未確認です。

**English**
- `vba2py` now converts date literals `#month/day/year#` and `DateDiff` (`yyyy`, `q`, `m`, `d`, `y`, `h`, `n`, `s`). As in VBA, `DateDiff` counts boundaries crossed.
- Verified: all `cargo test` pass (154 unit tests). A converted sample run in Python gave 1 year, month and quarter across New Year, the minute boundary, negative day differences, and `#...#` inside strings left as is.
- Unsupported: literals with a time, other forms such as `2026-01-31`, and weekly `DateDiff` (`w`, `ww`). Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 RKintone: カレンダー表示 / RKintone: calendar view

**日本語**
- 日付の項目があるアプリに、月のカレンダーを追加しました。予定の名前を押すと編集、日付を押すとその日の新しいレコードを書けます。日付の項目が複数あれば選べます。閲覧のみの利用者は見るだけです。
- 確認: `cargo test` 全件成功(単体 7・API 19)。ブラウザで 2026年12月と2027年1月の曜日の位置、同じ日の複数の予定、検索との連動、日付からの新規入力、予定からの編集を確認し、画面の写しも確認。
- 制限と未確認: 読み込んだ先頭 500 件が対象です。日曜始まりで、祝日は表示しません。閲覧のみの利用者の画面、実際のマウスやスマートフォンでの操作は未確認です。

**English**
- Apps with a date field now have a month calendar. Pressing an entry edits it and pressing a day starts a new record on that date. You can choose among several date fields; read-only users can only view.
- Verified: all `cargo test` pass (7 unit, 19 API). In a browser: weekday positions for December 2026 and January 2027, several entries on one day, filtering with the search box, new entry from a day, editing from an entry, plus a screenshot.
- Limits and unverified: covers the first 500 loaded records; weeks start on Sunday and holidays are not shown. The read-only user's screen and a real mouse or phone were not tried.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 VBA の Debug.Print のカンマ区切り / Comma-separated Debug.Print

**日本語**
- `vba2py` が `Debug.Print a, b` を、VBA と同じく 14 桁ごとの区切り位置へ進む出力に変換します。
- 確認: `cargo test` 全件成功(単体 155 件)。見本を Python で実行し、2 つ目の区切りが 15 桁目から始まること、14 文字ちょうどの後は次の区切りへ進むこと、先頭のカンマを確認。
- 制限: 全角文字も 1 桁として数えます。数値の前後に付く空白(正の数の先頭の空白など)は再現していません。`Spc` と `Tab` は未対応です。Office の実物との比較は未確認です。

**English**
- `vba2py` now converts `Debug.Print a, b` so each comma advances to the next 14-column print zone, as in VBA.
- Verified: all `cargo test` pass (155 unit tests). A converted sample run in Python showed the second zone starting at column 15, moving on after exactly 14 characters, and a leading comma.
- Limits: full-width characters count as one column. The spaces VBA adds around numbers are not reproduced; `Spc` and `Tab` are unsupported. Not compared with real Office.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo`・`aruaru-db`・`RPoem` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-06 19:00。次は RKintone の改善と pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to`, `runo`, `aruaru-db` and `RPoem` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-06 19:00. Next: RKintone improvements and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 RKintone: サイトを複数の言語・フレームワークで書き出す / RKintone: export a site with several server stacks

**日本語**
- ホームページビルダーの書き出し(ZIP)に、サーバーの雛形を複数選んで入れられるようにしました。選べるのは Python・FastAPI、Rust・axum、Go、PHP です。何も選ばなければ、今までどおり静的ファイルだけです。選ぶと、公開用ファイルは `public/`、雛形は `fastapi/`・`axum/`・`go/`・`php/`、起動の手順は `README.md` に入ります。どれも 127.0.0.1:8080 だけで待ち受け、`nosniff` を付けます。
- 確認: `cargo test` 全件成功(API 19)。ブラウザで ZIP に入るファイルの一覧と README を確認。取り出した雛形を実際に起動し、Go・FastAPI(`/docs` は 404)・axum(リリースビルド)が `public/index.html` を 200 と `nosniff` で返すことを確認。
- 未確認: PHP の雛形(この PC に PHP が無いため実行していません)。Kintone 側のアプリは、取り込んだあとの RKintone のアプリとして従来の「コード出力」(HTML・TypeScript・Python)を使います。
- 次: pl2pl と RKintone の相互変換(RKintone のアプリ → SQL → pl2pl の各スタック)は未着手です。

**English**
- The website builder's ZIP export can now include server code for several stacks at once: Python/FastAPI, Rust/axum, Go and PHP. With none selected the output is the same static files as before. With some selected, the site goes in `public/`, the servers in `fastapi/`, `axum/`, `go/` and `php/`, and `README.md` lists how to start each. All listen on 127.0.0.1:8080 only and send `nosniff`.
- Verified: all `cargo test` pass (19 API). In a browser: the ZIP's file list and README. The extracted servers were started: Go, FastAPI (`/docs` is 404) and axum (release build) each served `public/index.html` with 200 and `nosniff`.
- Unverified: the PHP code (no PHP on this PC). Apps imported from kintone use the existing code output (HTML, TypeScript, Python) once they are RKintone apps.
- Next: conversion between pl2pl and RKintone (RKintone app to SQL to pl2pl's stacks) is not started.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。2026-12-06 19:00 の期限でループは止めました(続けるなら新しい期限をください)。最優先は pl2pl と RKintone/Kintone の相互変換で、RKintone のアプリや書き出しの JSON から SQL(CREATE TABLE と INSERT)を作る `pl2pl rkintone2sql` を足し、`sql2rkintone` と往復して一致を確かめ、そのあと pl2pl の各スタック(axum・Poem・FastAPI など)でアプリにすることです。次に、アプリの「コード出力」へ Rust・Go の選択を足すこと、PHP の雛形の実行確認です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. The loop stopped at its 2026-12-06 19:00 deadline (give a new one to continue). Top item: conversion between pl2pl and RKintone/Kintone: add `pl2pl rkintone2sql` that turns an RKintone app or its export JSON into SQL (CREATE TABLE and INSERT), verify a round trip with `sql2rkintone`, then build the app with pl2pl's stacks (axum, Poem, FastAPI and so on). Then add Rust and Go choices to the apps' code output, and run the PHP code. No audio tests; verify before claiming done; no secrets; no new REST; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-07 pl2pl rkintone2sql: RKintone のアプリを SQL へ / RKintone apps to SQL

**日本語**
- `pl2pl rkintone2sql <dir|file> --out <dir> [--dialect mysql|portable]` を追加しました。RKintone の `rkintone.Data/Export` の応答(`package` の中身やアプリ 1 つでも可)から、`schema.sql`(CREATE TABLE と INSERT)と説明 `SQL.md` を出します。`mysql` は選択肢を ENUM に、`portable` は TEXT にします。数は DOUBLE、日付は DATE、必須は NOT NULL。
- 戻せます: 出した SQL を `pl2pl sql2rkintone` に渡すと、項目・型・選択肢・レコードが元と同じアプリに戻ります(試験で比較)。ここから、pl2pl の `web` で各スタック(axum・Poem・FastAPI など)のアプリにできます。
- 確認: `cargo test` 全件成功(単体 156 件、往復の試験を追加)。見本を実行し、`portable` の SQL を SQLite で実行して 2 行が入ること、`'` と `\` を含む値、読めない数・日付が空になる件数の報告を確認。
- 制限: 写真・動画・自動計算の項目は移しません。状態・履歴・コメント・一覧の設定は移しません。列名は項目のコードで、表示名は残りません。MySQL 以外の ENUM は TEXT です。実際の MySQL・PostgreSQL への投入は未確認です。

**English**
- Added `pl2pl rkintone2sql <dir|file> --out <dir> [--dialect mysql|portable]`. From a `rkintone.Data/Export` response (the inner `package` or a single app also work) it writes `schema.sql` (CREATE TABLE and INSERT) and a report `SQL.md`. `mysql` makes choices ENUM and `portable` makes them TEXT; numbers are DOUBLE, dates DATE, required fields NOT NULL.
- It round-trips: feeding the SQL to `pl2pl sql2rkintone` gives back the same fields, types, options and records (compared in a test). From there pl2pl's `web` command builds an app in any of its stacks (axum, Poem, FastAPI and so on).
- Verified: all `cargo test` pass (156 unit tests, with a new round-trip test). A sample run; the `portable` SQL executed in SQLite and inserted both rows; values with `'` and `\` and the count of unreadable numbers and dates blanked were reported.
- Limits: photo, video and calc fields are not moved; neither are statuses, history, comments or saved views. Column names are field codes, so labels are not kept. Outside MySQL, ENUM becomes TEXT. Loading into real MySQL or PostgreSQL is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。次は、kintone のフィールド定義 JSON から直接 SQL を作る道(`pl2pl kintone` の出力を `rkintone2sql` へ)、RKintone のアプリの「コード出力」へ Rust・Go を足すこと、PHP の雛形の実行確認、pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。確認不要で進め、毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Next: a direct path from kintone field-definition JSON to SQL (`pl2pl kintone` output into `rkintone2sql`), Rust and Go choices in RKintone's app code output, running the PHP code, and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST. Proceed without asking; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-07 rkintone2sql が kintone の定義から直接 SQL を作る / rkintone2sql reads kintone definitions

**日本語**
- `pl2pl rkintone2sql` が、kintone のフィールド定義の JSON(`app/form/fields` の応答)を直接読み、あればレコードの JSON(`app/records` の応答)も合わせて、`schema.sql` にします。RKintone を通さずに kintone → SQL → pl2pl の各スタック(axum・Poem・FastAPI など)の道ができました。
- 対応する型: 文字(1行・複数行・リッチ・リンク・時刻・日時・ユーザー等の選択)は TEXT、数と数値の計算は DOUBLE、日付は DATE、ドロップダウンとラジオボタンは ENUM(`portable` では TEXT)。チェックボックスと複数選択はコンマ区切りの TEXT。添付ファイル・サブテーブル・システムの項目・ラベルなどは移さず、説明に書きます。
- 確認: `cargo test` 全件成功(単体 157 件、kintone の定義の試験を追加)。見本で、選択肢が並び順どおりの ENUM になること、レコードが INSERT になること、移さない項目が説明に出ることを確認。
- 制限: 列の順は項目コードの並びです(kintone の画面の並びは定義の JSON に無いため)。定義が 2 つ以上あるときは、レコードを付けません。実際の kintone からの取得と、MySQL への投入は未確認です。

**English**
- `pl2pl rkintone2sql` now reads a kintone field-definition JSON (the `app/form/fields` response) directly, plus a records JSON (the `app/records` response) when present, and writes `schema.sql`. This gives a path kintone to SQL to pl2pl's stacks (axum, Poem, FastAPI and so on) without going through RKintone.
- Type mapping: text kinds (single line, multi line, rich, link, time, date-time, user pickers) become TEXT; numbers and numeric calculations DOUBLE; dates DATE; drop-downs and radio buttons ENUM (TEXT under `portable`); check boxes and multi-selects comma-separated TEXT. File attachments, subtables, system fields and labels are not moved and are listed in the report.
- Verified: all `cargo test` pass (157 unit tests, with a new kintone-definition test). A sample showed ENUM options in their index order, records as INSERT, and skipped fields in the report.
- Limits: columns are ordered by field code, because the definition JSON has no screen order. Records are attached only when there is exactly one definition. Fetching from a real kintone and loading into MySQL are unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。次は、RKintone のアプリの「コード出力」へ Rust・Go を足すこと、PHP の雛形の実行確認、pl2pl の VBA の残りです。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。確認不要で進め、毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Next: Rust and Go choices in RKintone's app code output, running the PHP code, and the remaining VBA items in pl2pl. No audio tests; verify before claiming done; no secrets; no new REST. Proceed without asking; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-07 RKintone: アプリの「コード出力」に Rust と Go を追加 / RKintone: Rust and Go in app code output

**日本語**
- アプリの「コード出力」で、Python・FastAPI のほかに Rust・axum と Go(標準ライブラリだけ)のサーバーを選べるようにしました(複数可)。どれも同じ画面(HTML・TypeScript)と同じ Connect 形式の API(`POST /app.Records/List・Save・Delete`)を持ち、127.0.0.1:8000 だけで待ち受けます。レコードは `data.json` に保存し(Python 版のような外部のデータベースは要りません)、必須・数・日付・選択肢の検査と、計算項目(四則・かっこ・round・floor・ceil)も同じ規則です。
- 確認: `cargo test` 全件成功(単体 7・API 19、Rust・Go の出力の一覧を追加)。実際に RKintone で計算項目つきのアプリを作って出力し、Rust(リリースビルド)と Go(WSL)を起動して、同じ試験を両方に行い、結果が一致することを確認: 画面 200、保存・更新・一覧・削除、計算(1000×3×1.1 → 3300)、必須・数・選択肢・未知の項目の 400、見つからない 404、ヘッダーなしと JSON でない場合の 403、別の Host の 403、`nosniff`。
- 違いと制限: 64KiB を超える本文は、Rust では axum の標準の 413(JSON ではない本文)、Go と Python では JSON の 413 です。外部のデータベース(aruaru-db)へ保存するのは Python 版だけです。利用者の認証はありません。複数の人が同時に使う用途は想定していません。

**English**
- The app "code output" can now generate a Rust (axum) server and a Go (standard library only) server besides Python/FastAPI, in any combination. Each serves the same screen (HTML and TypeScript) and the same Connect-style API (`POST /app.Records/List, Save, Delete`) on 127.0.0.1:8000 only. Records are stored in `data.json` (no external database, unlike the Python output), with the same checks (required, numbers, dates, choices) and the same calculated fields (arithmetic, parentheses, round, floor, ceil).
- Verified: all `cargo test` pass (7 unit, 19 API, with a new file-list check for Rust and Go). I created an app with a calculated field in RKintone, generated the code, started the Rust (release build) and Go (WSL) servers and ran the same test on both with identical results: page 200, save, update, list and delete, the calculation (1000 x 3 x 1.1 gives 3300), 400 for missing required, bad number, bad choice and unknown field, 404 for a missing record, 403 without the header or for non-JSON, 403 for another Host, and `nosniff`.
- Differences and limits: a body over 64 KiB gets axum's default 413 (not JSON) in Rust and a JSON 413 in Go and Python. Only the Python output stores into an external database (aruaru-db). There is no user authentication, and concurrent multi-user use is not the goal.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`COBOL_to`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。次は PHP の雛形(サイトの書き出し)の実行確認、pl2pl の VBA の残り、RKintone の改善です。音を鳴らす試験はしないでください。実測してから完了とし、秘密は書かず、新しい REST は作りません。確認不要で進め、毎回、日英で README・CLAUDE・PORTING・POLICY を更新し、commit・push・VPS 反映と再開メッセージを書いてください。返答は日本語のみです。
- English: Continuing. Clone `pl2pl`, `RKintone`, `COBOL_to` and `runo` from `github.com/aon-co-jp` and read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Next: running the PHP code from the site export, the remaining VBA items in pl2pl, and RKintone improvements. No audio tests; verify before claiming done; no secrets; no new REST. Proceed without asking; update README, CLAUDE, PORTING and POLICY in Japanese and English each time, commit, push, update the VPS and write the resume message. Reply in Japanese only.


## 2026-12-06 SQL → kintone の書き出し / SQL to kintone files

**日本語**
- 追加: `pl2pl sql2kintone <dir|file> --out <dir>`。SQL の CREATE TABLE と INSERT から、表ごとに `<名前>.fields.json`(kintone のフォーム項目定義 `properties`)と `<名前>.records.json`(`records`)を書く。選択肢は DROP_DOWN(index つき)、数は NUMBER、日付は DATE、そのほかは SINGLE_LINE_TEXT。
- 確認: 単体158件が成功(往復の試験を追加)。実際の SQL から出した2ファイルを `rkintone2sql` に入れて、元と同じ表・INSERT に戻ることを確認した。
- 制限: kintone への送信はしない(利用者が自分で API に渡す。レコードは100件ずつ)。実際の kintone への投入は未確認。主キー・外部キー・索引は移さない。

**English**
- Added `pl2pl sql2kintone <dir|file> --out <dir>`: per table it writes `<name>.fields.json` (kintone form `properties`) and `<name>.records.json` (`records`) from CREATE TABLE and INSERT. Choices become DROP_DOWN with indexes, numbers NUMBER, dates DATE, everything else SINGLE_LINE_TEXT.
- Verified: 158 unit tests pass (a round-trip test was added). The two files from a real SQL sample fed into `rkintone2sql` give back the same table and INSERT.
- Limits: nothing is sent to kintone (the user passes the files to the API, 100 records at a time); a real kintone import is unverified; keys and indexes are not moved.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。次は kintone の JS(`pl2pl kintone`)から RKintone への対応の拡張、VBA の残り、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Next: widen `pl2pl kintone` (customization JS) to RKintone mapping, remaining VBA, and PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push and fast-forward the VPS. Reply in Japanese.


## 2026-12-06 RKintone → kintone の直接書き出し / RKintone to kintone files

**日本語**
- 追加: `pl2pl rkintone2kintone <dir|file> --out <dir>`。RKintone の `rkintone.Data/Export` の JSON(または `package`、アプリ1つ)から、`<名前>.fields.json`(kintone のフォーム項目定義)と `<名前>.records.json`(`records`)を書く。写真・動画の項目は移さず、自動計算は値だけ文字で移す(どちらも `KINTONE.md` に出す)。
- 確認: 単体159件が成功(試験を追加)。写真つきのアプリで実際に実行し、DROP_DOWN の index、必須、レコードの形を確認した。前回の `sql2kintone` の CI(test・web-matrix・docs-latest)は成功。
- 制限: kintone へは送らない。実際の kintone への投入は未確認。サブテーブルやユーザー選択は RKintone に無いので対象外。

**English**
- Added `pl2pl rkintone2kintone <dir|file> --out <dir>`: from an RKintone `rkintone.Data/Export` JSON (or its `package`, or one app) it writes `<name>.fields.json` (kintone form properties) and `<name>.records.json` (`records`). Photo and video fields are skipped and calc fields move as value-only text (both listed in `KINTONE.md`).
- Verified: 159 unit tests pass (one added). Ran it on a real app with a photo field and checked the DROP_DOWN indexes, required flags and record shape. The CI of the earlier `sql2kintone` commit (test, web-matrix, docs-latest) succeeded.
- Limits: nothing is sent to kintone and a real import is unverified; sub-tables and user selects do not exist in RKintone and are out of scope.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず今回の CI を確認し、次は `pl2pl kintone`(カスタマイズ JS)の対応拡張、VBA の残り、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. First check this commit's CI, then widen `pl2pl kintone` (customization JS), remaining VBA, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-06 kintone カスタマイズ JS の解析に UI 操作を追加 / More UI calls in the kintone JS scan

**日本語**
- `pl2pl kintone` が、`setFieldShown`(項目の表示切替)・`setFieldDisabled`(入力禁止)・`event.error`(入力検査のエラー)を見つけて、`KINTONE.md` の注意に RKintone での扱い(手で設定する・読み取り専用の項目・必須や型の検査との照合)とともに出す。
- 確認: 単体160件が成功(試験を追加)。前回の `rkintone2kintone` の CI(test・web-matrix・docs-latest)は成功。
- 制限: 見つけて知らせるだけで、RKintone の設定への自動変換はしない。実際のカスタマイズ JS での通しは未確認。

**English**
- `pl2pl kintone` now detects `setFieldShown` (show or hide a field), `setFieldDisabled` and `event.error` (validation errors) and lists them in the `KINTONE.md` notes with how to handle them in RKintone (set by hand, read-only field, compare with required and type checks).
- Verified: 160 unit tests pass (one added). The CI of the earlier `rkintone2kintone` commit (test, web-matrix, docs-latest) succeeded.
- Limits: it only reports; nothing is converted into RKintone settings. A run on real customization JS is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず今回の CI を確認し、次は VBA の残り、`pl2pl kintone` で見つけた UI 操作の RKintone 側の対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check this commit's CI first, then remaining VBA, RKintone-side support for the UI calls found by `pl2pl kintone`, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-06 VBA の Spc 関数 / VBA Spc

**日本語**
- `pl2pl vba2py` が `Spc(n)` を `Space(n)` と同じに変換する(`Debug.Print "a" & Spc(3) & "b"` が `a   b` になる)。実際に変換して Python で実行して確認し、単体161件が成功。前回の kintone UI 検出の CI(test・web-matrix・docs-latest)は成功。
- 制限: `Spc` は `&` でつないだ式の中だけ。`Print` の `;` 区切りの中の `Spc`、`Tab(n)` の桁位置合わせは未対応。

**English**
- `pl2pl vba2py` converts `Spc(n)` like `Space(n)` (`Debug.Print "a" & Spc(3) & "b"` prints `a   b`). Verified by converting and running the Python; 161 unit tests pass. The CI of the earlier kintone UI scan commit (test, web-matrix, docs-latest) succeeded.
- Limits: `Spc` works only inside `&` expressions; `Spc` inside `;`-separated `Print` lists and `Tab(n)` column alignment are unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず今回の CI を確認し、次は `Tab(n)`、`Print` の `;` 区切り、RKintone 側の UI 操作対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check this CI first, then `Tab(n)`, `;`-separated `Print`, RKintone-side UI call support, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-06 RKintone: 初期のマス目の線の ON/OFF と、罫線をマス目に合わせる機能 / Default gridlines and aligning borders

**日本語**
- 追加(Excel の「目盛線」に近い): 表の「マス目の線(初期の線)」のチェックを、表ごとに保存するようにした(`layout.hide_grid`)。OFF にしても、罫線を引いたマスの線は残る。読み込み直しても状態が戻る。
- 追加: 「線をマス目に合わせる」。隣り合うマスの同じ辺で線がくい違っている(例: 左のマスの右は赤い実線、右のマスの左は緑の破線)ところを、線のあるほうにそろえる(両方にあれば選んだマスの線)。「線を選んだ線にそろえる」は、選んだ範囲の線を今選んでいる種類と色に直す。どちらも辺の両側を同じにする。
- 確認: `cargo test` は全件成功(レイアウトの試験に `hide_grid` を追加)。実ブラウザで、くい違った罫線がそろうこと、ON/OFF が保存され読み込み直しても残ること、OFF でも罫線のマスの線が残ることを確認した。
- 制限: 「そろえる」は辺の両側を同じにするだけで、Excel のようにマス目からずれた位置に引いた線(図形の線)を動かすものではない(RKintone の罫線はマスの辺にだけ付く)。xlsx の書き出しで `hide_grid` は引き継がない。

**English**
- Added (like Excel's gridlines option): the "Default gridlines" checkbox is now saved per sheet (`layout.hide_grid`). Turning it off keeps the borders drawn on cells, and the state returns after a reload.
- Added: "Align lines to grid" makes both sides of every shared edge agree where adjacent cells disagree (for example a red solid right edge next to a green dashed left edge): the side that has a line wins, and the selected cell wins if both do. "Restyle lines" rewrites the lines in the selection to the currently chosen style and color. Both write both sides of the edge.
- Verified: `cargo test` passes (the layout test now includes `hide_grid`). In a real browser the mismatched border became uniform, the ON/OFF state was saved and survived a reload, and borders on cells stayed when the default grid was off.
- Limits: aligning only equalizes the two sides of an edge; RKintone borders attach only to cell edges, so there are no free-floating lines to move as in Excel. `hide_grid` is not carried into xlsx export.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず今回の CI を確認し、次は xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、RKintone 側の UI 操作対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check this CI first, then carry `hide_grid` into xlsx, `Tab(n)`, RKintone-side UI call support, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-06 RKintone: 表示を「WEBサイトビルダー」に変更 / Label renamed to Website builder

**日本語**
- 画面の「ホームページビルダーを開く」を「WEBサイトビルダーを開く / Open the website builder」に変えた。表の画面のリンクとサイト画面のタイトルも「WEBサイトビルダー / Website builder」にそろえた(日本語と英語を並べて表示)。
- 確認: `cargo test` は全件成功(表示文字の変更だけ)。画面を実際に開いての目視は今回していない。直前の罫線の機能(2428a91)の CI は未確認。
- 制限: 文書(README など)の過去の記録には「ホームページビルダー」の名前が残る。

**English**
- The screen label "ホームページビルダーを開く" is now "WEBサイトビルダーを開く / Open the website builder"; the link on the sheet screen and the title of the site screen are "WEBサイトビルダー / Website builder" (Japanese and English side by side).
- Verified: `cargo test` passes (label text only). The pages were not opened visually this time; the CI of the earlier gridline commit (2428a91) is unchecked.
- Limits: older entries in the docs still say "ホームページビルダー".

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。期限は 2026-12-07 13:00。まず RKintone と pl2pl の CI を確認し、次は xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、RKintone 側の UI 操作対応、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Deadline 2026-12-07 13:00. Check CI of RKintone and pl2pl first, then carry `hide_grid` into xlsx, `Tab(n)`, RKintone-side UI call support, PHP run check (needs permission). Verify before done, no secrets, no new REST, update four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-06 シャットダウン前: RKintone の「DB 登録・追加登録・削除」の設計(未実装) / Pre-shutdown: DB entry, add and delete for RKintone sites (design only, not built)

**日本語**
- 依頼: WEBサイトビルダーに、データベース(RKintone のアプリ)への登録・追加登録・削除など、普通の WEB サイトに要る機能を載せる。**コードはまだ書いていない**(読んで設計しただけ)。
- 設計(次回の最初の作業): (1) 部品に `entry`(登録フォーム。アプリの項目から入力欄を作る)と `board`(登録データの一覧と削除ボタン)を追加(`src/site.rs` の `Kind`、`src/web/sitecore.js` の描画、設定欄は `src/web/site.js`)。(2) 動作は `sitecore.js` の `bindDatabase(root, call)` 1 つにまとめ、ビルダーの画面では `site.js` の `call` を、書き出したサイトでは `db.js`(同じ関数の文字列)を使う。呼ぶのは既存の Connect の `rkintone.Records/Add`・`List`・`Delete` だけで、新しい REST は作らない。(3) 公開サイトで誰でも書けると危ないので、次の段階で、書き出しに入れるサーバー(Rust・Go)に、許可した操作だけを通す窓口(Add・List・Delete と本文64KiB上限)を付ける。FastAPI・PHP は最後。(4) 試験: ビルダーで登録→一覧に出る→削除、書き出したサイトで同じ操作。
- 現状: `siteFiles(name, content, media, records)` の呼び出しは `site.js:473` の 1 か所。編集画面の描画は `drawCanvas`(`site.js`)。
- 確認: ループは 12/7 13:00 を待たずに止めた(所有者のシャットダウン)。直前の commit(RKintone 1535a7b と文書 431938c、pl2pl 側の文書)は push と VPS 反映済み。罫線機能の CI は未確認。

**English**
- Request: give the website builder the features a normal site needs against the database (an RKintone app): register, add more, delete. **No code was written yet** (only reading and design).
- Design (first task next time): (1) add `entry` (a form built from the app's fields) and `board` (the stored data with delete buttons) blocks (`Kind` in `src/site.rs`, rendering in `src/web/sitecore.js`, settings in `src/web/site.js`). (2) Put the behavior in one function `bindDatabase(root, call)` in `sitecore.js`: the builder passes `site.js`'s `call`; exported sites ship `db.js` (the same function as text). Only existing Connect calls `rkintone.Records/Add`, `List` and `Delete` are used; no new REST. (3) A public site must not let anyone write anything, so the next stage adds, to the exported Rust and Go servers, a gate that passes only those operations with a 64 KiB body limit; FastAPI and PHP last. (4) Tests: in the builder add, see it listed, delete; the same on an exported site.
- State: `siteFiles(name, content, media, records)` has one caller (`site.js:473`); the editor draws in `drawCanvas` (`site.js`).
- Status: the loop was stopped before 12/7 13:00 because the owner is shutting down. The last commits (RKintone 1535a7b with docs 431938c, plus the pl2pl-side docs) are pushed and deployed to the VPS. The CI of the gridline commit is unchecked.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾「シャットダウン前」を読んでください。まず RKintone と pl2pl の CI を確認し、次に RKintone のサイトビルダーへ `entry`(登録フォーム)と `board`(一覧と削除)の部品を、`bindDatabase` と既存の Connect(`Records/Add・List・Delete`)で実装し、ビルダーで登録・一覧・削除を実ブラウザで確認してください。そのあと書き出しサーバーの窓口、xlsx への `hide_grid` の引き継ぎ、`Tab(n)`、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo` and read "シャットダウン前" at the end of `runo/PORTING.md`. Check the CI of RKintone and pl2pl, then build the `entry` and `board` blocks in the RKintone site builder with `bindDatabase` and the existing Connect calls (`Records/Add`, `List`, `Delete`), verifying add, list and delete in a real browser. Then the export-server gate, carrying `hide_grid` into xlsx, `Tab(n)`, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 RKintone: サイトビルダーに登録・一覧・削除の部品 / Entry form and data list with delete in the site builder

**日本語**
- 追加: WEBサイトビルダーの部品に「登録フォーム(`entry`)」と「登録データの一覧と削除(`board`)」。右の欄でアプリを選ぶと、フォームの入力欄(文字・数・日付・選択肢、必須は必須のまま)と、一覧の列がアプリの項目から作られる。登録すると一覧に出て、削除ボタンで消せる(確認の質問つき)。写真・動画・自動計算の項目は出さない。
- 作り: 動きは `bindDatabase(root, call)` 1 つ(`src/web/sitecore.js`)。ビルダーの画面では既存の Connect(`Records/Add`・`List`・`Delete`)を、書き出したサイトでは同じ関数を文字にした `db.js`(同じ origin の Connect を呼ぶ)を使う。新しい REST は作っていない。書き出しの各ページに `db.js` を読み込む。
- 確認: 実ブラウザで、アプリ(必須の文字・数・選択肢)とサイトを用意し、フォームから登録→一覧に出る→削除→サーバー側の `Records/List` と一致、必須が空だと登録できない(ブラウザの検査)、を確認した。書き出しに `db.js` が入り、構文が正しいことを確認した。`cargo test` は全件成功(部品を保存できる試験を追加)。
- 制限(重要): **書き出したサイトで登録・削除が動くには、同じ origin で `rkintone.Records/Add・List・Delete` を受けるサーバーが要る。** それを公開で誰にでも開くと、誰でも書き換えられるので、許可した操作だけを通す窓口(書き出しサーバー側、Rust・Go から)は次の段階。いまは書き出し側のサーバーは未対応で、動作確認はビルダーの画面だけ。編集(更新)の部品と、検索・ページ分けも未実装。

**English**
- Added: the website builder now has "Entry form" (`entry`) and "Data list with delete" (`board`) blocks. Choose an app in the right panel and the form inputs (text, number, date, choice; required stays required) and the list columns are built from the app's fields. Submitting adds a record, the list updates, and a delete button removes one (with a confirm). Photo, video and calc fields are left out.
- How: the behavior is one function, `bindDatabase(root, call)` (`src/web/sitecore.js`). The builder uses the existing Connect calls (`Records/Add`, `List`, `Delete`); an exported site ships the same function as `db.js` (calling the same-origin Connect). No new REST. Every exported page loads `db.js`.
- Verified: in a real browser I made an app (required text, number, choice) and a site, then added a record from the form, saw it in the list, deleted it, matched the server-side `Records/List`, and confirmed a required field blocks an empty submit. The export includes `db.js` with valid syntax. `cargo test` passes (a test that blocks can be saved was added).
- Limits (important): **for registration and deletion to work on an exported site, a server on the same origin must accept `rkintone.Records/Add`, `List` and `Delete`.** Opening that publicly would let anyone rewrite the data, so a gate that passes only the allowed operations (in the exported Rust and Go servers) is the next stage. Export-side servers are not done; the behavior is verified only in the builder. Edit (update), search and paging are not built.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。まず CI を確認し、次に RKintone の書き出しサーバー(Rust・Go)へ、許可した操作だけ(`Records/Add・List・Delete`、本文64KiB上限、127.0.0.1)を通す窓口を付け、書き出したサイトで登録・一覧・削除を実測してください。そのあと編集(更新)の部品、検索、xlsx への `hide_grid` の引き継ぎ、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone` and `runo`, read the end of `runo/PORTING.md`. Check CI, then add to the exported Rust and Go servers a gate that passes only the allowed operations (`Records/Add`, `List`, `Delete`, 64 KiB body limit, 127.0.0.1), and measure add, list and delete on an exported site. Then the edit (update) block, search, carrying `hide_grid` into xlsx, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 書き出しサーバーの窓口(Rust・Go)・version-control の数え方の修正・RACCESS の依頼の記録 / Export gate, scanner fix, RACCESS request

**日本語**
- 完了: 書き出したサイトの Rust(axum)・Go のサーバーに、`/rkintone.Records/{method}` の窓口を付けた。受けるのは `Add`・`List`・`Delete` だけ(`Update` などは 404)。`x-rkintone: 1` ヘッダーと JSON の content-type が要り、本文は 64KiB まで(超えると 413)。値は項目の定義(必須・数・日付・選択肢・未知の項目)で検査し、`data/db.json`(公開フォルダーの外)に保存する。FastAPI・PHP は未対応で、選ぶと README に「動かない」と出す。サーバーを選ばない書き出しでは `db.json` を出さない(データが公開されないように)。
- 確認: 書き出した Rust と Go のサーバーを実際に起動し、同じ試験で同じ結果になった(登録200・一覧・削除200、必須の欠け・数でない・選択肢外・日付の誤り・未知の項目は 400、未許可の操作と未知のアプリは 404、ヘッダーなし 403、text/plain 415、70KB の本文 413、ページと nosniff)。ビルダーの書き出しが `data/db.json` を出すことも実ブラウザで確認した。Go は WSL で実行。
- 制限: これは書き込みを許す窓口なので、公開するときは前に Web サーバーを置いて相手を絞る(README にも書いた)。認証・編集(更新)・検索は未実装。
- version-control の通知「REST風ルート +1(RKintone の `/{service}/{method}`)」は誤検出だった。これは Connect の入口 `POST /<パッケージ>.<Service>/<Method>` をまとめて受ける 1 本。数え方を直し(`94c9a93`、試験46件成功)、VPS も更新した。窓口の `/rkintone.Records/{method}` も同じ形で、`rkintone.Records` と点を含むので Connect として数えられる。
- 依頼の記録(未着手、次の作業): 新しいリポジトリ **RACCESS**(Microsoft Access と互換性のある DB アプリ)。(1) 構成は Rust+RPoRea、または Poem+HTML5・CSS3・TypeScript・Bootstrap。保存先は、あとから切り替えられる MongoDB か aruaru-db(必要なリポジトリ・言語・フレームワークは足す)。(2) Web アプリの利用開始時に、データベースを自動で作り、名前も既定の名前を自動登録し、あとで変更できる。変更・削除・バックアップができ、バックアップは Google ドライブへの保存と、Gmail・Outlook メールへの添付ができる。(3) すでにデータベースを自動作成している場合は、データベース名を表示し、名前の編集と、中身の表示・編集・削除ができる。(4) **RKintone と RACCESS は、名前だけが違う同じものとして、互いに補い合うハイブリッドにする。どちらかを更新したら、もう一方も同じに直す**(kintone の側は改造できない)。
- RACCESS の設計メモ: 共有する部分を 1 つの土台にし、名前(RKintone と RACCESS)だけを差し替えて両方を作る形が確実。Access の互換は、まず表・クエリ・フォーム・レポートの考え方、CSV・xlsx・SQL の取り込みと書き出し、VBA は `pl2pl vba2py` に頼る。`.accdb` を直接読み書きできるかは未調査。Google ドライブ・Gmail・Outlook は、利用者本人の認証(OAuth)が要るので、鍵やトークンは書かず、許可の流れだけを作る。**新しい GitHub のリポジトリを作る前に、土台の共有のしかた(同じリポジトリの別名か、別リポジトリへの自動同期か)をユーザーに確認する。**

**English**
- Done: the exported Rust (axum) and Go servers now have a gate on `/rkintone.Records/{method}` that accepts only `Add`, `List` and `Delete` (anything else is 404). It needs the `x-rkintone: 1` header and a JSON content type, the body is capped at 64 KiB (413 above that), values are validated against the field definitions (required, number, date, choice, unknown fields), and data is stored in `data/db.json` outside the public folder. FastAPI and PHP are not supported yet and the README says so. A static-only export does not write `db.json`, so the data is never public.
- Verified: I started the exported Rust and Go servers and ran the same test against both with identical results (add 200, list, delete 200; missing required, non-number, non-option, bad date and unknown field 400; unsupported operation and unknown app 404; no header 403; text/plain 415; a 70 KB body 413; the page and nosniff). A real browser also confirmed that the builder's export writes `data/db.json`. Go ran in WSL.
- Limits: this gate allows writes, so put a web server in front and limit who can reach it (also in the README). Authentication, edit (update) and search are not built.
- The version-control notice "REST-like route +1 (RKintone `/{service}/{method}`)" was a false positive: it is the single route that receives every Connect call `POST /<package>.<Service>/<Method>`. I fixed the counting (`94c9a93`, 46 tests pass) and updated the VPS. The gate's `/rkintone.Records/{method}` has the same Connect shape (a dotted package) and is counted as Connect.
- Request recorded (not started, next job): a new repository **RACCESS** (a database app compatible with Microsoft Access). (1) Stack: Rust + RPoRea, or Poem + HTML5, CSS3, TypeScript and Bootstrap; storage switchable later between MongoDB and aruaru-db (add whatever repositories, languages and frameworks are needed). (2) When the web app is first used it creates a database automatically with a default name registered automatically, which can be changed later; change, delete and backup are available, and backups can be saved to Google Drive and attached to Gmail or Outlook mail. (3) If a database was already created automatically, show its name and allow renaming plus viewing, editing and deleting its contents. (4) **RKintone and RACCESS are one hybrid that complements each other, differing only in name: when either is updated, the other is updated to match** (kintone itself cannot be modified).
- RACCESS design notes: the reliable way is one shared core with only the names (RKintone vs RACCESS) swapped to build both. Access compatibility starts with tables, queries, forms and reports, CSV, xlsx and SQL import and export, and VBA through `pl2pl vba2py`; reading and writing `.accdb` directly is not researched. Google Drive, Gmail and Outlook need the user's own OAuth consent, so no keys or tokens are written and only the consent flow is built. **Before creating the new GitHub repository, ask the user how to share the core (a renamed copy in one repository, or automatic sync between two repositories).**

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。まず CI を確認し、次に RACCESS を始めます。最初にユーザーへ「RKintone と RACCESS の共通の土台を、同じリポジトリの別名にするか、2 つのリポジトリを自動で同期するか」を確認し、答えが出たら、新しいリポジトリ RACCESS を作って、自動作成される既定名のデータベース、名前の変更・削除・バックアップ(Google ドライブ・Gmail・Outlook の添付は利用者の認証が要る)、既存データベースの名前表示と中身の表示・編集・削除を作ります。そのあと RKintone の書き出しサーバー(FastAPI・PHP)の窓口、編集の部品、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. Check CI, then start RACCESS. First ask the user whether the shared core of RKintone and RACCESS should be a renamed copy in one repository or two repositories synced automatically; once answered, create the new RACCESS repository with the automatically created default-named database, rename, delete and backup (Google Drive, Gmail and Outlook attachments need the user's own consent), and name display plus view, edit and delete of an existing database's contents. Then the FastAPI and PHP gates for RKintone export servers, the edit block, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 RACCESS = RKintone の別名(同じリポジトリ)と、データベースの自動名・変更・バックアップ / RACCESS as a name of the same repository, and database naming and backup

**日本語**
- 決定(ユーザー): RKintone と RACCESS は**同じリポジトリの別名**にする。新しい GitHub リポジトリは作らない。同じコードから、名前だけが違う 2 つの実行ファイル(`rkintone`・`raccess`)を作る。どちらを更新しても、もう一方も同時に同じになる(同じコードなので自動)。
- 実装: `Cargo.toml` に同じ `src/main.rs` から作る `[[bin]]` を 2 つ。`raccess` の名前で起動すると、画面の「RKintone」が「RACCESS」になり、既定のデータベース名も「RACCESS データベース」になる(中身は同じ)。名前は `set_brand` で決め、画面の HTML に起動時に差し込む。
- データベース: 初回に既定の名前(「RKintone データベース」/「RACCESS データベース」)を自動で付ける。すでにデータがある保存先は、起動時に名前だけが付く(中身は変えない)。新しい `rkintone.Database/Get`(名前と、アプリ・レコード・表・サイト・テンプレートの数)・`Rename`(1〜80文字)・`Clear`(いまの名前を打ち込んだときだけ中身を全部消す)を Connect に追加(新しい REST はない)。トップ画面に「データベース / Database」の欄: 名前の表示と変更、中身の数、バックアップのダウンロード、Gmail・Outlook の新規メール画面と Google ドライブを開くリンク、中身をすべて消す(名前の入力が要る)。中身の表示・編集・削除は、これまでのアプリ・レコードの画面でできる。
- 確認: `cargo test` は全件成功(名前の自動付け・変更・拒否・消去の試験を追加)。実ブラウザで、既定の名前が自動で付くこと、名前の変更がサーバーに残ること、違う名前だと消せないこと、正しい名前で中身が 0 になることを確認。`raccess` を実際に起動して、画面の題名・見出しが RACCESS になり、既定名が「RACCESS データベース」になることを確認した。
- 制限(正直に): **メールへの添付と Google ドライブへの保存は自動ではない**。ダウンロードしたファイルを、利用者ご自身のアカウントで添付・アップロードする(自動で送るには利用者の認証(OAuth)が要り、鍵を持たないため)。**MongoDB・aruaru-db への切り替え、Rust+RPoRea / Poem+TypeScript+Bootstrap の画面、Microsoft Access(`.accdb`)との互換は未着手**。いまの保存先は JSON ファイルのまま。`cargo` が同じファイルを 2 つの実行ファイルに使うため、ビルドのたびに警告が 1 つ出る。

**English**
- Decision (user): RKintone and RACCESS are **names of the same repository**; no new GitHub repository is created. The same code builds two executables that differ only in name (`rkintone` and `raccess`). Updating either updates both, because it is one codebase.
- Built: `Cargo.toml` has two `[[bin]]` targets from the same `src/main.rs`. Started as `raccess`, the page text "RKintone" becomes "RACCESS" and the default database name becomes "RACCESS データベース" (everything else is identical). The name is set with `set_brand` and substituted into the page HTML at serve time.
- Database: on first start a default name ("RKintone データベース" / "RACCESS データベース") is set automatically; an existing store just gets a name at startup (contents untouched). New Connect calls `rkintone.Database/Get` (name plus counts of apps, records, sheets, sites, templates), `Rename` (1 to 80 characters) and `Clear` (deletes everything only when the current name is typed); no new REST. The top page has a "Database" section: show and change the name, the counts, a backup download, links to open a new Gmail or Outlook message and Google Drive, and delete all contents (requires typing the name). Viewing, editing and deleting the contents is done in the existing app and record screens.
- Verified: `cargo test` passes (a test for default naming, rename, rejection and clearing was added). In a real browser: the default name appears automatically, a rename persists on the server, a wrong name cannot clear, and the right name empties the database. I started `raccess` for real: the page title and heading say RACCESS and the default name is "RACCESS データベース".
- Limits (honest): **attaching to mail and saving to Google Drive is not automatic**: the user attaches or uploads the downloaded file with their own account (automatic sending would need the user's OAuth consent, and no keys are held). **Switching to MongoDB or aruaru-db, Rust+RPoRea or Poem+TypeScript+Bootstrap front ends, and Microsoft Access (`.accdb`) compatibility are not started.** Storage is still a JSON file. Cargo prints one warning per build because two targets share one file.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ、`raccess` の実行ファイル)で、新しいリポジトリは作りません。まず CI を確認し、次に、保存先を切り替えられる形(JSON ファイル・MongoDB・aruaru-db。Rust の trait で分ける)と、Access 互換(表・クエリ・フォーム・レポート、CSV・xlsx・SQL の取り込みと書き出し、`.accdb` の調査)を、小さく実測しながら進めてください。あとは RKintone の書き出しサーバー(FastAPI・PHP)の窓口、編集の部品、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository, the `raccess` executable); no new repository. Check CI, then work in small measured steps on a switchable storage layer (JSON file, MongoDB, aruaru-db, split by a Rust trait) and Access compatibility (tables, queries, forms, reports, CSV, xlsx and SQL import and export, and research on `.accdb`). Then the FastAPI and PHP gates for export servers, the edit block, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 RACCESS: Microsoft Access(.accdb・.mdb)の取り込み / Importing Microsoft Access files

**日本語**
- 調査(英語・日本語): Access のファイルを純 Rust で読める部品 `jetdb`(Access 97〜2019、パスワード付き .accdb も可、保存済みクエリの SQL・VBA のソース・フォーム/レポートの部品も読める。読み取り専用)がある。mdbtools は旧い .mdb 向け、Jackcess(Java)は書き込みもできるが Java が要る。そこで `jetdb` を使う(外のプログラムは呼ばない)。
- 追加: `rkintone.Access/Import`(Connect。新しい REST はない)と、トップ画面の「Microsoft Access から取り込む」。表がアプリに、行がレコードになる(元のファイルは変えない)。型の対応: 数・通貨・小数・実数・長整数 → 数、日付/時刻 → 日付(時刻は捨てて報告)、はい/いいえ → 選択肢(はい・いいえ)、文字・メモ・GUID → 文字(16KiB で切る)。添付・OLE・複雑な型は移さず報告。1 つの表は 20,000 行まで、項目は 200 まで。保存済みのクエリの SQL と VBA のソースは、取り込まずに画面へ表示する(VBA は `pl2pl vba2py` で Python にできる)。
- 確認: `cargo test` は全件成功(日付の変換・項目コード・Access でないファイルの拒否・API が拒否して何も変えないこと)。実ブラウザで、Access でないファイルを選ぶと「Access のファイルを開けません」と断られ、アプリが増えないことを確認した。
- **未確認(正直に)**: 手元に本物の .accdb・.mdb が無いため、**実際の Access のファイルでの取り込みは確認できていない**。型の対応と行の読み取りは `jetdb` の仕様に基づく。次は、利用者の Access のファイル(または公開の見本)で実測する。フォーム・レポート・マクロ・リレーションの取り込みと、RKintone から Access への書き出しは未着手。

**English**
- Research (English and Japanese): `jetdb` is a pure Rust crate that reads Access files (Access 97 to 2019, password-protected .accdb too, plus saved query SQL, VBA source and form and report controls; read-only). mdbtools targets older .mdb files; Jackcess (Java) can write but needs Java. So `jetdb` is used (no external program is called).
- Added: `rkintone.Access/Import` (Connect; no new REST) and "Import from Microsoft Access" on the top page. Tables become apps and rows become records (the original file is not changed). Type mapping: number, currency, decimal, double and long integer become number; date and time become date (the time is dropped and reported); yes/no becomes a choice (はい / いいえ); text, memo and GUID become text (cut at 16 KiB). Attachments, OLE and complex types are not moved and are reported. At most 20,000 rows per table and 200 fields. Saved query SQL and VBA source are shown on screen, not imported (VBA can become Python with `pl2pl vba2py`).
- Verified: `cargo test` passes (date conversion, field codes, refusing a non-Access file, and the API refusing without changing anything). In a real browser, choosing a non-Access file shows "could not open the Access file" and no app is added.
- **Unverified (honest)**: there is no real .accdb or .mdb on this machine, so **an import from a real Access file has not been checked**; the type mapping and row reading rely on `jetdb`'s documented behavior. Next: measure with the user's Access file (or a public sample). Importing forms, reports, macros and relationships, and exporting from RKintone to Access, are not started.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。まず CI を確認し、本物の Access ファイル(利用者が用意したもの、または公開の見本。ダウンロードは許可を取ってから)で `Access/Import` を実測して、型の対応と行数を確かめてください。そのあと、Access のクエリ(SQL)を RKintone の一覧の条件へ、フォーム・レポートの取り込み、保存先の切り替え(JSON・MongoDB・aruaru-db)、書き出しサーバー(FastAPI・PHP)の窓口、PHP の実行確認(許可が必要)です。実測してから完了、秘密は書かず、新しい REST は作らない。毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Check CI, then measure `Access/Import` on a real Access file (one the user provides, or a public sample; ask permission before downloading) to confirm the type mapping and row counts. Then Access queries (SQL) into RKintone list conditions, form and report import, the switchable storage (JSON, MongoDB, aruaru-db), the FastAPI and PHP gates for export servers, and the PHP run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 書き出しサーバー: FastAPI にも登録・一覧・削除の窓口 / FastAPI gate for the export server

**日本語**
- 追加: 書き出したサイトの Python・FastAPI のサーバーにも、Rust・Go と同じ窓口(`/rkintone.Records/{method}`、`Add`・`List`・`Delete` だけ)を付けた。ヘッダー `x-rkintone: 1` と JSON、本文 64KiB まで(読みながら数え、超えたら 413)、値は項目の定義で検査し、`data/db.json` に保存する。書き出しの README も、Rust・Go・FastAPI のどれかを選べば動く(PHP は未対応)と書くようにした。
- 確認: 書き出した FastAPI のサーバーを uvicorn で実際に起動し、Rust・Go と同じ試験を行って、同じ結果になった(登録・一覧・削除 200、必須の欠け・数でない・選択肢外・日付の誤り・未知の項目 400、未許可の操作と未知のアプリ 404、ヘッダーなし 403、text/plain 415、70KB の本文 413、ページと nosniff)。`cargo test` は全件成功。
- 制限: PHP は未対応のまま(PHP が手元に無く、導入は許可が要る)。認証・編集(更新)・検索は未実装。公開するときは前に Web サーバーを置いて相手を絞る。

**English**
- Added: the exported Python FastAPI server now has the same gate as Rust and Go (`/rkintone.Records/{method}`, only `Add`, `List` and `Delete`): the `x-rkintone: 1` header and JSON, a 64 KiB body cap (counted while reading; 413 above it), values validated against the field definitions, and storage in `data/db.json`. The export README now says Rust, Go or FastAPI works (PHP does not).
- Verified: I started the exported FastAPI server under uvicorn and ran the same test as for Rust and Go with identical results (add, list, delete 200; missing required, non-number, non-option, bad date and unknown field 400; unsupported operation and unknown app 404; no header 403; text/plain 415; a 70 KB body 413; the page and nosniff). `cargo test` passes.
- Limits: PHP is still unsupported (no PHP here, and installing it needs permission). Authentication, edit (update) and search are not built. When publishing, put a web server in front and limit who can reach it.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。期限は 2026-12-07 15:00。まず CI を確認し、次に、編集(更新)の部品、保存先を切り替えられる形(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意かダウンロードの許可が要る)、PHP の窓口と実行確認(許可が必要)に進みます。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Deadline 2026-12-07 15:00. Check CI, then the edit (update) block, a switchable storage layer (JSON, MongoDB, aruaru-db behind a Rust trait), Access query (SQL) import, measuring `Access/Import` on a real Access file (needs a file or permission to download), and the PHP gate and run check (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 サイトビルダー: 登録データの編集(更新) / Editing (updating) records from the site blocks

**日本語**
- 追加: 一覧(`board`)の各行に「編集」ボタン。押すと、同じアプリの登録フォーム(`entry`)にその行の値が入り、ボタンが「更新する」、「やめる」が出る。更新すると `rkintone.Records/Update`(ビルダーでは版の番号つき)で保存し、一覧が直る。「やめる」で元に戻る。
- 書き出したサイトの窓口(Rust・Go・FastAPI)にも `Update` を足した(同じ検査: 必須・数・日付・選択肢・未知の項目。存在しない番号は 404、`id` か `values` が無ければ 400)。Add と Update の検査は 1 つの関数にまとめた。
- 確認: 3 つのサーバーを実際に起動して同じ試験を行い、同じ結果になった(更新 200、必須の欠け・選択肢外 400、存在しない番号 404、`id` なし 400、更新のあとも追加と一覧が正しい)。実ブラウザで、編集ボタン→フォームに値が入る→更新→一覧が直る→サーバーの値と版が一致、やめるで元に戻ることを確認。`cargo test` は全件成功。
- 制限: 書き出したサーバーには版の番号による衝突検出はない(最後に保存した人の値になる)。認証・検索・ページ分けは未実装。PHP は未対応。

**English**
- Added: each row of the list (`board`) has an "Edit" button. It fills the entry form (`entry`) of the same app with that row, the button becomes "Update" and a "Cancel" appears. Saving calls `rkintone.Records/Update` (with the revision number in the builder) and the list refreshes; "Cancel" restores the form.
- The exported gates (Rust, Go, FastAPI) also accept `Update` (same validation: required, number, date, choice, unknown fields; an unknown id is 404, a missing `id` or `values` is 400). Validation for Add and Update is one shared function.
- Verified: I started all three servers and ran the same test with identical results (update 200; missing required and a bad choice 400; unknown id 404; no `id` 400; add and list stay correct after an update). In a real browser: Edit fills the form, Update refreshes the list, the server value and revision match, Cancel restores the form. `cargo test` passes.
- Limits: the exported servers have no revision-based conflict detection (the last save wins). Authentication, search and paging are not built. PHP is unsupported.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名(同じリポジトリ)です。期限は 2026-12-07 15:00。まず CI を確認し、次に、保存先を切り替えられる形(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、一覧の検索とページ分け、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意かダウンロードの許可が要る)、PHP の窓口(許可が必要)に進みます。実測してから完了、秘密は書かず、新しい REST は作らない。確認不要で進め、毎回日英で4文書を更新して commit・push・VPS 反映。返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is a name of RKintone (same repository). Deadline 2026-12-07 15:00. Check CI, then the switchable storage layer (JSON, MongoDB, aruaru-db behind a Rust trait), Access query (SQL) import, search and paging for the list, measuring `Access/Import` on a real Access file (needs a file or permission to download), and the PHP gate (needs permission). Verify before done, no secrets, no new REST, update the four docs in Japanese and English each time, commit, push, fast-forward the VPS. Reply in Japanese.


## 2026-12-07 サイトビルダー: 一覧の検索欄 / Search box on the board

**日本語**
- 追加: 一覧(`board`)の上に「検索 / Search」欄。入力した語を含まない行を、画面内で隠す(大小文字は区別しない)。サーバーには問い合わせない。登録・更新・削除で一覧を描き直したときも、絞り込みは保たれる。ビルダーの画面と書き出したサイトの `db.js` で同じ関数 `bindDatabase` を使う。
- 実測: `cargo test` 成功(11+22)。実ブラウザで、2 行の表に「ban」と入力すると、`apple` の行だけが隠れ `banana` は残ることを確認。
- 未確認・制限: 書き出したサイトでの検索の実行、ページ分け(ページ送り)は未実装。一覧は最大 500 件まで読み込み、その範囲での絞り込みになる。

**English**
- Added: a "検索 / Search" box above each board; rows not containing the typed text (case-insensitive) are hidden in the page, with no server call. The filter survives redraws after add, update and delete. The builder and exported sites share `bindDatabase`.
- Measured: `cargo test` passes (11+22). In a real browser, typing "ban" into a two-row table hid `apple` and kept `banana`.
- Unverified / limits: running the search in an exported site; paging is not implemented. The board loads at most 500 records, so filtering covers that range.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、保存先の切り替え(JSON・MongoDB・aruaru-db を Rust の trait で分ける)、Access のクエリ(SQL)の取り込み、ページ分け、本物の Access ファイルでの実測(ファイルの用意が要る)、PHP の窓口(許可が要る)。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo` and read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: switchable storage (JSON, MongoDB, aruaru-db behind a Rust trait), Access queries (SQL), paging, a real Access file measurement (needs a file), the PHP gate (needs permission). Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 保存先の切り替えの土台(Backend trait) / Storage backend trait

**日本語**
- 追加: `store::Backend`(`load` / `save` / `name`)。データ全体の置き場所をこの trait の後ろに分けた。標準は `JsonFile`(従来どおり、一時ファイルに書いてから置き換える)。`Store::with_backend` で別の置き場所を渡せる。保存に失敗した変更を反映しない動きは変えていない。
- 実測: `cargo test` 成功(11 + 23)。メモリ上の別実装で、保存の内容が渡り、開き直すと同じアプリが読めることを試験。既存の 22 件は変更なしで成功。
- 未実装・未確認: MongoDB と aruaru-db の実装(クレートの追加と、実サーバーでの確認が要る)、起動時に保存先を選ぶ設定、写真・動画の置き場所の切り替え(今は JSON ファイルの隣のフォルダーのまま)。

**English**
- Added: `store::Backend` (`load` / `save` / `name`). Whole-data persistence now sits behind this trait; the default `JsonFile` behaves as before (temp file then rename). `Store::with_backend` accepts another backend. A failed save still leaves the change unapplied.
- Measured: `cargo test` passes (11 + 23). A test with an in-memory backend checks that saved text reaches it and that reopening reads the same app. The existing 22 tests pass unchanged.
- Not done / unverified: MongoDB and aruaru-db backends (need a crate and a real server), a startup option to choose the backend, and switching where photos and videos live (still beside the JSON file).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、起動時に保存先を選ぶ設定、aruaru-db 用の Backend(実サーバーでの確認が要る)、MongoDB(クレート追加の確認)、Access のクエリ取り込み、ページ分け。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control` and `runo`, read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: a startup option to choose the backend, an aruaru-db Backend (needs a real server), MongoDB (confirm adding a crate), Access query import, paging. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 起動時の保存先の選択(RKINTONE_STORAGE) / Choosing the storage at startup

**日本語**
- 追加: 環境変数 `RKINTONE_STORAGE`(空か `json` が標準)。`Store::open_named` が名前から保存先を選ぶ。`mongodb` と `aruaru-db` は、まだ作っていないので、黙って JSON に切り替えず、起動をエラーで止めて知らせる。知らない名前も同じ。
- 実測: `cargo test` 成功(11 + 24)。実際に `RKINTONE_STORAGE=mongodb` で起動すると `not implemented yet (available: json)` で終了することを確認。
- 未実装: MongoDB・aruaru-db の Backend 本体(クレートの追加と実サーバーでの確認が要る)。

**English**
- Added: env var `RKINTONE_STORAGE` (empty or `json` is the default). `Store::open_named` picks the backend by name. `mongodb` and `aruaru-db` are not built yet, so startup fails with a clear error instead of silently falling back to JSON; unknown names fail too.
- Measured: `cargo test` passes (11 + 24). Starting the real binary with `RKINTONE_STORAGE=mongodb` exits with `not implemented yet (available: json)`.
- Not done: the MongoDB and aruaru-db backends themselves (need a crate and a real server).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、aruaru-db 用 Backend(実サーバーが要る)、MongoDB(クレート追加の確認)、Access のクエリ取り込み、ページ分け。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: an aruaru-db Backend (needs a real server), MongoDB (confirm adding a crate), Access query import, paging. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 サイトビルダー: 一覧のページ分け / Paging on the board

**日本語**
- 追加: 一覧(`board`)を 20 件ずつ表示し、「前へ / 次へ」と「ページ / 全ページ(件数)」を出す。20 件以内なら送り欄は隠れる。検索で絞り込んだ結果にもページ分けが効き、検索語を変えると 1 ページ目に戻る。画面内の処理で、ビルダーと書き出したサイトの `db.js` で同じ関数を使う。
- 実測: 実ブラウザで 45 行の表を試験。1 ページ目=20 行(`item1` から)・「1 / 3(45)」、次へで `item21`、もう一度で 5 行(`item41` から)と「次へ」が無効、「item4」で絞ると 7 行(`item4`・`item40`〜`item45`)で送り欄が隠れた。`cargo test` 成功。
- 制限: 読み込みは最大 500 件のまま(それ以上は表示されない)。書き出したサイトでの実行は未確認。

**English**
- Added: boards show 20 rows per page with Prev / Next and "page / pages (count)"; the pager hides when 20 rows or fewer fit. Paging applies to search results, and changing the search term returns to page 1. It is in-page code shared by the builder and the exported `db.js`.
- Measured: a real browser with a 45-row table: page 1 shows 20 rows from `item1` with "1 / 3(45)"; Next shows `item21`; again shows 5 rows from `item41` with Next disabled; searching "item4" gives 7 rows and hides the pager. `cargo test` passes.
- Limits: loading is still capped at 500 records; running it in an exported site is unverified.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、Access のクエリ取り込み、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したサイトでの検索とページ分けの実行確認。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: Access query import, aruaru-db / MongoDB backends (need a real server or a crate), running search and paging in an exported site. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 Access のクエリを保存済み一覧にする / Access queries to saved views

**日本語**
- 追加: `access_query::to_view`。Access のクエリの SQL のうち、`SELECT … FROM 表 [WHERE 条件 AND 条件…] [ORDER BY 1 項目 [DESC]]` だけを、その表のアプリの保存済み一覧(絞り込み+並べ替え)にする。条件は `= <> > >= < <=` と `LIKE '*語*'`(部分一致)。`Access/Import` が表を取り込むとき、変換できたクエリを一覧として足し、できなかったものは理由つきで `notes` に残す(SQL は従来どおり `queries` に返す)。
- 取り込まないもの(理由を返す): 結合・集計(GROUP BY・HAVING)・UNION・DISTINCT・TOP・OR・括弧・複数の表・複数の並べ替え・`'a*'` のような前方一致の LIKE・SELECT 以外。取り込んでいない表や項目を使うクエリも一覧にしない。
- 実測: `cargo test` 成功(ライブラリ 13 件・api 24 件)。`to_view` は、変換できる形と、できない 6 通りの形を試験した。
- **未確認**: 本物の Access ファイルでの通し(ファイルが無い)。jetdb の `query_to_sql` が実際に出す SQL の書き方(括弧や名前の囲み)が、ここで想定した形と一致するかは確かめていない。一致しない場合は「取り込まない」側に倒れる。

**English**
- Added: `access_query::to_view`. Of the SQL in an Access query, only `SELECT … FROM table [WHERE cond AND cond …] [ORDER BY one column [DESC]]` becomes a saved view (filters plus sort) of that table's app. Conditions: `= <> > >= < <=` and `LIKE '*word*'` (contains). When `Access/Import` imports tables it adds convertible queries as views and records the others in `notes` with a reason (the SQL is still returned in `queries`).
- Not imported (with a reason): joins, aggregates (GROUP BY, HAVING), UNION, DISTINCT, TOP, OR, parentheses, several tables, several ORDER BY columns, prefix LIKE such as `'a*'`, anything but SELECT. Queries naming a table or column that was not imported are not turned into views.
- Measured: `cargo test` passes (13 library + 24 api tests). `to_view` is tested on one convertible form and six unsupported ones.
- **Unverified**: an end-to-end run on a real Access file (none available), and whether the SQL that jetdb's `query_to_sql` actually emits (brackets, quoting) matches the shapes assumed here. A mismatch falls on the "not imported" side.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、本物の Access ファイルでの `Access/Import` の実測(ファイルの用意が要る)、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したサイトでの検索とページ分けの実行確認、Access のフォーム・レポートの取り込み。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: measure `Access/Import` on a real Access file (needs a file), aruaru-db / MongoDB backends (need a real server or a crate), run search and paging in an exported site, import Access forms and reports. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 書き出したサイトの検索・ページ分けの確認 / Search and paging checked in the exported form

**日本語**
- 確認: 書き出したサイトの `db.js`(`DB_SCRIPT`、`bindDatabase` を文字列にしたもの)を、ビルダーとは別に評価し、45 行の表で試験した。20 行表示・「1 / 3(45)」、次へで `item21`、「item4」で絞ると 7 行で送り欄が隠れる。ビルダー内で関数を直接呼んだときと同じ結果。
- 制限: これは `db.js` の文字列を実ブラウザの同じページで評価した確認。書き出したフォルダーを別のサーバーで配信して開いた通しではない。書き出したサーバー(Rust・Go・FastAPI)からの一覧の取得とあわせた確認は未実施。

**English**
- Checked: the exported site's `db.js` (`DB_SCRIPT`, `bindDatabase` as a string) was evaluated on its own and run on a 45-row table: 20 rows shown with "1 / 3(45)", Next shows `item21`, and searching "item4" gives 7 rows with the pager hidden. Same result as calling the function directly in the builder.
- Limit: this evaluated the `db.js` string in a real browser page; it is not a full run of an exported folder served by another server. Combining it with list loading from the exported Rust, Go and FastAPI servers was not done.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾を読んでください。RACCESS は RKintone の別名です。期限は 2026-12-07 15:00。次は、本物の Access ファイルでの実測(ファイルの用意が要る)、aruaru-db・MongoDB の Backend(実サーバー・クレート追加の確認が要る)、書き出したフォルダーをサーバーで配信した通し、Access のフォーム・レポートの取り込み。実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md`. RACCESS is another name of RKintone. Deadline 2026-12-07 15:00. Next: a real Access file measurement (needs a file), aruaru-db / MongoDB backends (need a real server or a crate), a full run of an exported folder served by a server, Access forms and reports import. Verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 現状と完成予定(ループ停止時点) / Status and planned work at the loop stop

**日本語(現状・実測済み)**
- RKintone = RACCESS(同じリポジトリ、実行ファイル `rkintone`・`raccess`)。API は Connect のみ。
- 表(Excel 風・罫線 ON/OFF とそろえ)、アプリ・レコード・一覧・プロセス管理、WEB サイトビルダー(登録・編集・削除・検索・20 件ずつのページ分け。Rust・Go・FastAPI の書き出しと窓口)、データベース名の自動作成・変更・バックアップ・削除、Access 取り込み(表・単純なクエリ→保存済み一覧・VBA)、保存先の土台(`Backend` trait・`RKINTONE_STORAGE`)。`cargo test` 全件成功(13 + 24)。pl2pl は RKintone / Kintone と相互変換(`sql2kintone`・`rkintone2kintone` ほか)。
- 直近の CI: `18acfea` までの commit は成功。今回の docs commit の結果は未確認。VPS(`/root/repository/RKintone`)は最新へ fast-forward 済み(ソースのみ。ビルド・再起動はしていない)。

**完成予定(未了)**
1. 本物の Access ファイルでの `Access/Import` の実測(ファイルの用意が要る)。jetdb が出す SQL の形が `to_view` の想定と合うかも確認。
2. aruaru-db・MongoDB の `Backend`(実サーバー・クレート追加の確認が要る)。写真・動画の置き場所の切り替え。
3. 書き出したサイトを別のサーバーで配信した通し(Rust・Go・FastAPI の一覧取得と検索・ページ分けの組み合わせ)。版番号による衝突検出と認証。PHP の窓口(php-cli の導入許可が要る)。
4. Access のフォーム・レポート・マクロ・リレーションの取り込み、Access への書き出し。一覧の 500 件上限をなくす(サーバー側のページ分け)。
5. Rust+RPoRea / Poem+HTML5・CSS3・TypeScript・Bootstrap の画面構成の選択。

**English (status, measured)**
- RKintone = RACCESS (same repository; binaries `rkintone` and `raccess`). Connect-only API.
- Sheets (Excel-like, grid on/off and alignment), apps, records, views, process management, the website builder (add, edit, delete, search, 20-row paging; Rust, Go and FastAPI exports with a gate), automatic database name with rename, backup and clearing, Access import (tables, simple queries as saved views, VBA), the storage base (`Backend` trait, `RKINTONE_STORAGE`). `cargo test` all pass (13 + 24). pl2pl converts to and from RKintone / Kintone (`sql2kintone`, `rkintone2kintone` and more).
- CI: commits up to `18acfea` are green; the result of this docs commit is unchecked. The VPS clone (`/root/repository/RKintone`) is fast-forwarded (source only; nothing built or restarted).

**Planned (open)**
1. Measure `Access/Import` on a real Access file (needs a file); check that jetdb's SQL matches what `to_view` assumes.
2. aruaru-db and MongoDB backends (need a real server or a crate); switching where photos and videos live.
3. A full run of an exported site served by another server (list loading with search and paging against the Rust, Go and FastAPI servers); revision-conflict detection and authentication; the PHP gate (needs permission to install php-cli).
4. Import of Access forms, reports, macros and relationships, and export to Access; lifting the 500-record list cap (server-side paging).
5. Choosing the front end: Rust + RPoRea or Poem + HTML5, CSS3, TypeScript, Bootstrap.

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`github.com/aon-co-jp/pl2pl`・`RKintone`・`version-control`・`runo` を clone し、`runo/PORTING.md` の末尾と RKintone の README の「現状と完成予定」を読んでください。RACCESS は RKintone の別名です。上の「完成予定」を 1 から順に、実測してから完了、秘密は書かない、新しい REST は作らない、毎回日英で 4 文書を更新して commit・push・VPS 反映、返答は日本語のみ。
- English: Continuing. Clone `aon-co-jp/pl2pl`, `RKintone`, `version-control`, `runo`; read the end of `runo/PORTING.md` and RKintone's README "Status and planned work". RACCESS is another name of RKintone. Work through the planned items from 1, verify before claiming done, no secrets, no new REST, update the four docs in Japanese and English, commit, push and update the VPS each time, reply in Japanese.


## 2026-12-07 serde_json の脆弱性通知(31リポジトリ)と JSON 置き換え方針 / serde_json advisories and JSON replacement plan

**日本語**(調査のみ・コード変更なし・停止時点)
- 通知: RUSTSEC-2026-0649(RawValue が検証を飛ばす)・RUSTSEC-2026-0650(信頼できない Value の解析でスタック溢れ)。serde_json 1.0.157 以上で修正。ほかに url 2.5.9・cookie 0.18.3・curve25519-dalek 5.1.0・libsqlite3-sys 0.39、メジャー更新(base64 0.23.1・wgpu 31・russh 0.66.1・wasapi 0.28・eframe/egui 0.38・npm 各種)。
- ユーザー指示: serde_json をやめ、RJSON・Rust・Rust+RPoem など高セキュリティ・高速な方式へ全面的に置き換える。
- 調査結果: 手元の `F:\` の約50クローンの Cargo.lock が 1.0.150/151/154(RJSON 自身も 1.0.150、`full` 機能が serde_json に依存)。未コミット変更のあるクローン(RPoem・RPoRea・Reaxt・open-bar など)は触らない。aruaru-llm・aruaru.tokyo・open-gitea は遅れていて pull しない。
- 段階案: (1) 直ちに `cargo update -p serde_json` 等で 1.0.157 以上へ(各 `cargo test` 後に push)、(2) RJSON の `full` から serde_json 依存を外し sonic-rs(`parse_secure_sonic`)と `light` を主にする、(3) 各リポジトリを順に `parse_secure` / sonic-rs へ移行(信頼できない入力は必ず上限つき)。(4) 上げられないものは version-control の `holds.toml` に理由と期限を記録。
- 未了: 上の (1)〜(4) すべて(着手前に停止)。

**English** (survey only, no code changed, stopped here)
- Notice: RUSTSEC-2026-0649 and -0650 (serde_json; fixed in 1.0.157+), plus url, cookie, curve25519-dalek, libsqlite3-sys and several major bumps.
- User direction: move away from serde_json to RJSON / Rust / Rust+RPoem-style, higher-security and faster handling.
- Findings: about 50 local clones under `F:\` lock serde_json 1.0.150/151/154 (RJSON itself too; its `full` feature depends on serde_json). Clones with uncommitted changes are left alone; lagging clones (aruaru-llm, aruaru.tokyo, open-gitea) are not pulled.
- Plan: (1) bump to 1.0.157+ now, testing each; (2) drop serde_json from RJSON's `full`, favouring sonic-rs and `light`; (3) migrate repositories in stages with size/depth/duplicate-key limits; (4) record unraisable items in `holds.toml`.
- Open: all of the above (stopped before starting).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`F:\runo\PORTING.md` 末尾「serde_json の脆弱性通知」を読み、手元クローン(未コミット変更なし)から順に serde_json を 1.0.157 以上へ更新して `cargo test`・push し、その後 RJSON の serde_json 依存除去と各リポジトリの移行を進めてください。未コミット変更・遅れたクローンは触らない。実測してから完了、秘密は書かない、新RESTなし、返答は日本語のみ。
- English: Continuing. Read "serde_json の脆弱性通知" at the end of `F:\runo\PORTING.md`; bump serde_json to 1.0.157+ in clean local clones first (test, push), then remove RJSON's serde_json dependency and migrate repositories. Leave dirty or lagging clones alone. Verify before done, no secrets, no new REST, reply in Japanese.

## 2026-12-08 go2rust(Go→Rust) / go2rust
**日本語**: `pl2pl go2rust <dir> --out <dir>` を追加。簡単な Go(package main・関数・`:=`・`var`・for 3種・if/else・`a, b = b, a+b`・`fmt.Println/Printf/Print`・int/float64/string/bool・型変換・スライス(`[]T{}`・`len`・添字・`append`・`for range`)・複数戻り値・構造体・メソッド(`&self` / `&mut self`))を Rust へ変換。見本5本が WSL の本物の `go run` と出力一致。**未対応**: マップの range(順序不定のため TODO で報告)・ゴルーチン・チャネル・インターフェース・エラー戻り値(マップ・`v, ok := m[k]`・`delete`・要素代入は対応済み)(TODO 行で残し `PL2PL-REPORT.md` に載せる)。Go の整数は桁あふれで折り返すが、変換後の Rust は debug でパニックする。**変換できない文があっても、結果が違うままコンパイルが通る場合がある。必ずレポートを確認すること。**
**English**: Added `pl2pl go2rust <dir> --out <dir>`: simple Go (package main, functions, `:=`, `var`, three kinds of for, if/else, tuple assignment, `fmt.Println/Printf/Print`, int/float64/string/bool and conversions, slices, multiple returns, structs, methods as `&self` / `&mut self`) to Rust. Five samples match real `go run` in WSL. **Unsupported**: maps, goroutines, channels, interfaces, error returns (left as TODO lines and listed in `PL2PL-REPORT.md`). Go integers wrap but Rust panics in debug. **An unconverted statement can still compile into a program that behaves differently; always read the report.**
**追記 / Update (2026-12-08)**: マップ(`map[K]V{}`・`m[k] = v`・`m[k]++`・`v, ok := m[k]`・`delete`)とスライスの要素代入(`a[i] = x`・`a[i] += x`)に対応。見本6本が `go run` と出力一致、試験168件。*Maps (literals, assignment, `++`, comma-ok, `delete`) and slice element assignment are supported; six samples match `go run`; 168 tests pass. Range over a map is reported as TODO because Go's order is random.*

## 2026-12-08 cs2rust(C#→Rust) / cs2rust
**日本語**: `pl2pl cs2rust <dir> --out <dir>` を追加(最初の一歩)。簡単な C#(`static` メソッド・int/long/double/bool/string・`var`・for/while/if/else if/else・`Console.WriteLine/Write`・補間文字列 `$"x={x}"` と `{x:F2}`・キャスト・複合代入)を Rust へ変換。小数が絡む式の整数リテラルは `2.0` に直す。見本が本物の `dotnet run`(.NET 10)と出力一致。**未対応**: クラスのインスタンス・配列・List・LINQ・ジェネリクス・例外・async・配列・List・LINQ・ジェネリクス・例外・async(TODO で報告。`Console.WriteLine("a" + x)` の文字列連結は対応済み)。C# の int は桁あふれで折り返すが、変換後の Rust は debug でパニックする。**変換できない文があっても結果が違うまま通る場合がある。必ずレポートを確認すること。**
**English**: Added `pl2pl cs2rust <dir> --out <dir>` (first step). Converts simple C# (static methods, int/long/double/bool/string, `var`, for/while/if/else, `Console.WriteLine/Write`, interpolated strings with `{x:F2}`, casts, compound assignment) to Rust; integer literals in float expressions become `2.0`. The sample matches real `dotnet run` (.NET 10). **Unsupported**: instances, arrays, List, LINQ, generics, exceptions, async, string concatenation (reported as TODO). C# int wraps but Rust panics in debug. **Always read the report.**
**追記 / Update (cs2rust, 2026-12-08)**: `Console.Write/WriteLine` の文字列連結(`"n=" + n + " r"`)に対応。見本2本が `dotnet run` と出力一致(比較は改行コードを除く。`dotnet` は Windows で CRLF を出す)、試験171件。*String concatenation in `Console.Write/WriteLine` is supported; two samples match `dotnet run` (line endings aside: `dotnet` prints CRLF on Windows); 171 tests.*
**追記 / Update (cs2rust 3, 2026-12-08)**: 配列(`int[] a = {..}`・`new int[n]`)・`List<T>`(`new List<int>()`・初期化子・`Add`)・`foreach`・`.Length`/`.Count`・添字(読み書き・`+=`・`++`)・配列を引数に取る関数(`int[]` → `&[i32]`)に対応。見本3本が `dotnet run` と出力一致、試験172件。未対応: Dictionary・LINQ・ジェネリクス・例外・async・クラスのインスタンス。*Arrays, `List<T>`, `foreach`, `.Length`/`.Count`, indexing and array parameters are supported; three samples match `dotnet run`; 172 tests. Unsupported: Dictionary, LINQ, generics, exceptions, async, class instances.*
**追記 / Update (cs2rust 4, 2026-12-08)**: `Dictionary<K,V>`(初期化子・`d[k] = v`・`d[k]++`/`+=`・読み取り・`ContainsKey`・`Remove`・`Count`)に対応。キーがないときは C# の `KeyNotFoundException` に近いパニックになる。見本4本が `dotnet run` と出力一致、試験173件。**注意**: C# は bool を `True`/`False` と表示するが Rust は `true`/`false`(bool を直接表示する場合は結果が違う)。`foreach` での Dictionary の走査は未対応。*`Dictionary<K,V>` is supported (initialiser, set, `++`/`+=`, read, `ContainsKey`, `Remove`, `Count`); a missing key panics like `KeyNotFoundException`. Four samples match `dotnet run`; 173 tests. **Caution**: C# prints bool as `True`/`False` while Rust prints `true`/`false`. Iterating a Dictionary with `foreach` is unsupported.*
**追記 / Update (cs2rust 5, 2026-12-08)**: bool の表示を C# と同じ `True`/`False` にした(直接表示・文字列連結・補間文字列の穴・比較式・`ContainsKey`・bool を返す `static` メソッドの呼び出し)。見本5本が `dotnet run` と出力一致、試験174件。直前の注意(bool の表示が違う)は解消。bool を返す**インスタンス**メソッドやフィールドの bool は判定できない(未対応)。*bool is now shown as `True`/`False` like C# (direct, concatenation, interpolation holes, comparisons, `ContainsKey`, calls to bool-returning static methods). Five samples match `dotnet run`; 174 tests. The earlier caution is resolved; bools from instance methods or fields are not detected.*
**追記 / Update (cs2rust 6, 2026-12-08)**: `Math.Sqrt/Pow/Abs/Max/Min/Floor/Ceiling/PI` に対応。見本6本が `dotnet run` と出力一致、試験175件。**未対応**: `Math.Round`(C# は偶数丸め、Rust は四捨五入で結果が違うため TODO にする)。*Added `Math.Sqrt/Pow/Abs/Max/Min/Floor/Ceiling/PI`; six samples match `dotnet run`; 175 tests. `Math.Round` is not converted because C# rounds half to even and Rust rounds half away from zero.*
**追記 / Update (cs2rust 7, 2026-12-08)**: クラスのインスタンスに対応(フィールド・自動実装プロパティ・コンストラクター(代入だけ)・インスタンスメソッドを `struct` + `impl` に、`new C(..)` を `C::new(..)` に、フィールドを変えるメソッドは `&mut self`)。整数と小数の混在式の整数変数にも `as f64` を付ける。`.Count`/`.Length` は配列・List・Dictionary の変数にだけ使い、フィールドの `Count` と取り違えない。見本7本が `dotnet run` と出力一致、試験176件。**未対応**: クラスを引数・戻り値にすること、継承・インターフェース・static メンバー・プロパティの本体・コンストラクターの複雑な文。*Class instances are supported (fields, auto-properties, assignment-only constructors and instance methods as `struct` + `impl`; `new C(..)` becomes `C::new(..)`; methods that change fields take `&mut self`); int variables in float expressions get `as f64`; `.Count`/`.Length` apply only to arrays, Lists and Dictionaries, so a field named `Count` is no longer mistaken for a length. Seven samples match `dotnet run`; 176 tests. Unsupported: classes as parameters or return values, inheritance, interfaces, static members, property bodies, complex constructor statements.*
**追記 / Update (cs2rust 8, 2026-12-08)**: `do { } while (cond);` と文字列のメソッド(`.Length`・`ToUpper`・`ToLower`・`Contains`・`StartsWith`・`EndsWith`・`Trim`)に対応。`Contains` などの結果は bool として `True`/`False` で表示。見本8本が `dotnet run` と出力一致、試験177件。**注意**: do-while の中の `continue` は、C# では条件の判定に進むが変換後の Rust は判定を飛ばす(使わないこと)。`.Length` は Rust ではバイト数、C# は UTF-16 の単位数なので、日本語など ASCII 以外では値が違う。*`do { } while` and string methods are supported; results like `Contains` print as `True`/`False`. Eight samples match `dotnet run`; 177 tests. Cautions: `continue` inside do-while skips the condition in the converted Rust; `.Length` is bytes in Rust but UTF-16 units in C#, so non-ASCII text differs.*
**追記 / Update (cs2rust 9, 2026-12-08)**: `switch` を `match` に変換(`case 1: case 2:` の併記は `1 | 2 =>`、`default` は `_ =>`、`default` がなければ `_ => {}` を足す。`break;` か `return` で終わるアームに対応)。文字列を返す関数の戻り値型は `&'static str`。見本9本が `dotnet run` と出力一致、試験179件。**未対応**: 次のアームへ落ちる `case`(C# では禁止)、アームの途中の入れ子の `break`(`switch` の外へ出る意味になるので使えない)、`case` のパターン照合(`case int n when ...`)。*`switch` is converted to `match` (stacked cases become `1 | 2 =>`, `default` becomes `_ =>`, and `_ => {}` is added when there is no default). Functions returning string use `&'static str`. Nine samples match `dotnet run`; 179 tests. Unsupported: pattern cases (`case int n when ...`) and `break` nested inside an arm.*

## 2026-12-08 js2rust(JavaScript→Rust) / js2rust
**日本語**: `pl2pl js2rust <dir> --out <dir>` を追加(最初の一歩)。簡単な JavaScript(`let`/`const`/`var`・`function`・for/while/if/else・`console.log`・テンプレート文字列 `${x}`・文字列連結・`===`・`Math.sqrt/abs/floor/ceil/pow/max/min/PI`)を Rust へ変換。JavaScript の数値は全て f64 なので Rust でも f64 に統一し、整数リテラルは `2.0` にする。トップレベルの文は `fn main()` に集める。見本が **RNode.js(Rust 製、Boa)**の実行結果と一致(Node.js は検証に使っていない)。**未対応**: オブジェクト・配列・クロージャ・アロー関数・クラス・非同期・例外・文字列を返す関数・文字列変数への再代入(TODO で報告)。f64 の表示は大きな値(1e21 以上)や指数表記で JavaScript と違う。**変換できない文があっても結果が違うまま通る場合がある。必ずレポートを確認すること。**
**English**: Added `pl2pl js2rust <dir> --out <dir>` (first step). Converts simple JavaScript (`let`/`const`/`var`, `function`, for/while/if/else, `console.log`, template strings, string concatenation, `===`, `Math.*`) to Rust. All numbers become f64 and integer literals become `2.0`; top-level statements are gathered into `fn main()`. The sample matches **RNode.js (Rust, Boa)** output; Node.js is not used for verification. **Unsupported**: objects, arrays, closures, arrow functions, classes, async, exceptions, functions returning strings, reassigning string variables (reported as TODO). Very large numbers (1e21+) print differently. **Always read the report.**
**追記 / Update (js2rust 2, 2026-12-08)**: 配列に対応(`[1, 2]`・`push`・`.length`・添字の読み書き・`for (const v of a)`)。関数の中で `.length` や `[i]` を使う引数は配列(`&[f64]`)とみなし、呼び出しでは `&a` を渡す。見本2本が RNode.js(Boa)の出力と一致、試験182件。**未対応**: 文字列の配列・入れ子の配列・オブジェクト・`map`/`filter` などのメソッド。*Arrays are supported (literals, `push`, `.length`, indexing, `for (const v of a)`); parameters used with `.length` or `[i]` are treated as arrays (`&[f64]`). Two samples match RNode.js (Boa); 182 tests. Unsupported: string arrays, nested arrays, objects, `map`/`filter`.*
**追記 / Update (js2rust 3, 2026-12-08)**: アロー関数(`const f = (a, b) => a + b;`・`x => x * x`・`=> { }`)を普通の関数に直して変換。`Math.sqrt(f(a) + g(b))` のように引数の中に呼び出しがある `Math.*` も、括弧の対応を見て変換。見本3本が RNode.js(Boa)と出力一致、試験184件。*Arrow functions (expression and block bodies) are rewritten into plain functions, and `Math.*` calls with nested calls in their arguments are converted by matching parentheses. Three samples match RNode.js (Boa); 184 tests.*
**追記 / Update (js2rust 4, 2026-12-08)**: 文字列変数(`let s = "ab";`)を `String` にし、`s = s + "cd"`・`s += "x"`・`s = "lit"` と `s.length`(バイト数)を変換。見本が RNode.js と一致、試験185件。日本語など非 ASCII の `.length` は JS(UTF-16)と数え方が違う。*String variables become `String`; `s = s + "cd"`, `s += "x"`, `s = "lit"` and `s.length` (byte count) are converted. The sample matches RNode.js; 185 tests. `.length` of non-ASCII text differs from JS (UTF-16).*
**追記 / Update (js2rust 5, 2026-12-08)**: 三項演算子 `c ? a : b`(入れ子は else 側)と、1行の `if (c) { return x; }` を変換。BOM 付きの入力も読める。以前は1行 if が TODO になり、結果が黙って変わっていた。見本が RNode.js と一致、試験186件。*Ternaries (nested in the else side) and one-line `if (c) { return x; }` are converted, and BOM input is accepted. One-line ifs used to become TODOs that silently changed results. The sample matches RNode.js; 186 tests.*
**追記 / Update (js2rust 6, 2026-12-08)**: 数値だけのオブジェクト `{ x: 3, y: 4 }` を `struct` にし、`p.x = ..`・`p.y += ..` と読み出しを変換。見本が RNode.js と一致、試験187件。文字列やネストを含むオブジェクトは未対応(TODO)。*Numeric-only object literals become a `struct`, with field reads and writes (`p.x = ..`, `p.y += ..`) converted. The sample matches RNode.js; 187 tests. Objects with strings or nesting are still TODO.*
**追記 / Update (js2rust 7, 2026-12-08)**: オブジェクトに文字列の欄(`{ name: "ann", age: 30 }`)を持てるようにした(`&'static str` と `f64` の `struct`)。`u.name = "bob"` と `u.age += 1` も変換。見本が RNode.js と一致、試験188件。ネスト・配列・メソッドを含むオブジェクトは TODO。*Objects may now hold string fields (a `struct` of `&'static str` and `f64`); `u.name = "bob"` and `u.age += 1` are converted. The sample matches RNode.js; 188 tests. Nested objects, arrays and methods remain TODO.*
**追記 / Update (js2rust 8, 2026-12-08)**: `do { } while (c);` を `while (true) { ..; if (!(c)) { break; } }` にして変換(本体を先に1回実行)。見本が RNode.js と一致、試験189件。本体に `continue` があると条件の判定を飛ばすので未対応。`switch` は TODO のまま。*`do { } while (c);` becomes a `while (true)` loop with a trailing break test, so the body runs first. The sample matches RNode.js; 189 tests. A `continue` in the body would skip the test, so that is unsupported; `switch` is still TODO.*
**追記 / Update (js2rust 9, 2026-12-08)**: `switch (e) { case a: ..; case b: case c: ..; default: .. }` を `if / else if / else` に変換(case を並べた形も可)。見本が RNode.js と一致、試験190件。各 case が `break` か `return` で終わるものだけで、落ち込みや途中の `break` があれば元のまま残して TODO。*`switch` with stacked cases and `default` becomes an `if / else if / else` chain. The sample matches RNode.js; 190 tests. Only cases ending in `break` or `return` are converted; fall-through and mid-body `break` stay as TODO.*
**追記 / Update (cs2rust 10, 2026-12-08)**: C# の `throw new Exception("..")` を `panic!` に、`try { } catch (Exception e) { }` を `catch_unwind` に変換(`e.Message` は文字列の `e`)。`{` を同じ行に書く形も次の行に書く形も可。`dotnet run` と出力が一致(`2|caught zero`)、試験191件。**不具合も修正**: 1行の `if (c) { throw ..; }` が警告なしに消えて結果が変わっていた。try の中の `return`・`break`・`continue` と `finally` は未対応(TODO)。*C# `throw new Exception("..")` becomes `panic!`, and `try/catch` becomes `catch_unwind` (`e.Message` is the string `e`), with braces on the same or the next line. Output matches `dotnet run` (`2|caught zero`); 191 tests. **Bug fixed**: a one-line `if (c) { throw ..; }` was silently dropped and changed results. `return`/`break`/`continue` inside try, and `finally`, are unsupported (TODO).*
**追記 / Update (cs2rust 11, 2026-12-08)**: C# のクラスを関数の引数に渡せるようにした(`static void Bump(Counter c, int d)` → `c: &mut Counter`、呼び出しは `Bump(&mut c, 3)`)。`public void Add(int d) { N += d; }` のような1行のメソッド・コンストラクターも変換。`dotnet run` と出力一致(`8 16`)、試験192件。**不具合も修正**: クラスのメソッド `c.Add(d)` がリストの `push` に化けていた(リスト変数のときだけ `push`)。クラスを戻り値にする関数、継承、インターフェースは未対応。*Classes can now be function parameters (`c: &mut Counter`, called as `Bump(&mut c, 3)`), and one-line methods and constructors are expanded. Output matches `dotnet run` (`8 16`); 192 tests. **Bug fixed**: a class method `c.Add(d)` was turned into a list `push`; only list variables get `push` now. Returning classes, inheritance and interfaces are still unsupported.*
**追記 / Update (cs2rust 12, 2026-12-08)**: C# のクラスを戻り値にする関数(`static Counter Make(int n)` → `-> Counter`)に対応。`dotnet run` と出力一致(`8|10`)、試験193件。継承・インターフェース・`finally` は未対応。*Functions returning a class (`-> Counter`) are supported. Output matches `dotnet run` (`8|10`); 193 tests. Inheritance, interfaces and `finally` remain unsupported.*
**追記 / Update (cs2rust 13, 2026-12-08)**: C# の `finally` に対応(`catch` のあとに実行する。`{` が同じ行でも次の行でも可)。`dotnet run` と出力一致(`2|caught zero|done|4|done2`)、試験195件。`catch` の無い `try { } finally { }` は、例外を外へ渡す処理がまだ無いので TODO にして報告する。*C# `finally` is supported after a `catch` (braces on the same or the next line). Output matches `dotnet run` (`2|caught zero|done|4|done2`); 195 tests. `try { } finally { }` without `catch` is reported as TODO, because rethrowing is not implemented yet.*
**追記 / Update (go2rust 10, 2026-12-08)**: Go のインターフェースを `trait` に変換。メソッドをすべて(値レシーバーで)持つ構造体には `impl Trait for 構造体` を出し、インターフェース型の引数は `&dyn Trait`、呼び出しは `&r` にする。構造体リテラルの整数は float64 の欄で `2.0` にする(以前は rustc がエラー)。`go run` と出力一致(`6 16 22`)、試験196件。ポインターレシーバーで満たす場合(`func (r *R) M()`)・空のインターフェース・型アサーションは未対応。*Go interfaces become traits. Structs having every method (value receivers) get `impl Trait for Struct`; interface-typed parameters become `&dyn Trait` and callers pass `&r`. Integer literals in float64 struct fields become `2.0` (rustc used to reject them). Output matches `go run` (`6 16 22`); 196 tests. Pointer-receiver satisfaction, empty interfaces and type assertions are unsupported.*
**追記 / Update (go2rust 11, 2026-12-08)**: Go の `error` 戻り値を `Option<String>` で表して変換(`(int, error)` → `(i64, Option<String>)`、`errors.New("m")` → `Some(..)`、`nil` → `None`、`err != nil` → `err.is_some()`、出力は文字列)。`go run` と出力一致(`2|error: divide by zero`)、試験197件。`fmt.Errorf`・`err.Error()`・独自のエラー型・`errors.Is` は未対応。*Go `error` results are modelled as `Option<String>` (`(int, error)` becomes `(i64, Option<String>)`, `errors.New` becomes `Some`, `nil` becomes `None`, `err != nil` becomes `err.is_some()`, printing shows the message). Output matches `go run` (`2|error: divide by zero`); 197 tests. `fmt.Errorf`, `err.Error()`, custom error types and `errors.Is` are unsupported.*
**追記 / Update (go2rust 12, 2026-12-08)**: Go の `fmt.Errorf("..%d", n)` を `Some(format!(..))` に、`err.Error()` を文字列に変換。`go run` と出力一致(`got: bad value -3|ok`)、試験198件。`%w` での包み込み・独自のエラー型・`errors.Is` は未対応。*Go `fmt.Errorf("..%d", n)` becomes `Some(format!(..))` and `err.Error()` becomes the message string. Output matches `go run` (`got: bad value -3|ok`); 198 tests. `%w` wrapping, custom error types and `errors.Is` are unsupported.*
**追記 / Update (go2rust 13, 2026-12-08)**: Go のポインターに対応(`c *Counter` → `c: &mut Counter`、呼び出し `bump(&c, 3)` → `bump(&mut c, 3)`、`p := &Counter{N: 10}` は値の `Counter{N: 10}`)。`go run` と出力一致(`5 11`)、試験199件。**制限**: `&Name{}` を値にするので、同じポインターを複数の変数で共有する書き方は結果が変わる。ポインターを返す関数・`new(T)`・nil のポインターは未対応。*Go pointers: `c *Counter` becomes `c: &mut Counter`, calls `bump(&c, 3)` become `bump(&mut c, 3)`, and `p := &Counter{N: 10}` becomes a plain value. Output matches `go run` (`5 11`); 199 tests. **Limit**: `&Name{}` becomes a value, so code that shares one pointer between variables changes meaning. Functions returning pointers, `new(T)` and nil pointers are unsupported.*
**追記 / Update (cs2rust 14, 2026-12-08)**: C# のインターフェースを `trait` に変換(`interface IShape { double Area(); }`、`class Rect : IShape` には `impl IShape for Rect`、引数の `IShape a` は `a: &dyn IShape`)。`new Rect(2, 3)` の整数は float のコンストラクター引数で `2.0` にする。`dotnet run` と出力一致(`6 16 22`)、試験200件。クラスの継承(`class B : A`)・抽象クラス・`virtual`/`override` は未対応で、報告に出す。*C# interfaces become traits (`interface IShape`, `impl IShape for Rect`, parameters `a: &dyn IShape`). Integer literals in `new Rect(2, 3)` become `2.0` for float constructor parameters. Output matches `dotnet run` (`6 16 22`); 200 tests. Class inheritance (`class B : A`), abstract classes and `virtual`/`override` are unsupported and reported.*
**追記 / Update (js2rust 10, 2026-12-09)**: 配列の `a.map(x => e)`・`a.filter(x => c)`・`a.reduce((s, x) => e, init)` を、イテレーターの `map`・`filter`・`fold` に変換。RNode.js と出力一致(`4 2 10|16 4`)、試験201件。配列変数に対する呼び出しだけで、`forEach`・`find`・`some`・`every`・メソッドの連鎖は未対応(TODO)。*Array `a.map(x => e)`, `a.filter(x => c)` and `a.reduce((s, x) => e, init)` become iterator `map`, `filter` and `fold`. Output matches RNode.js (`4 2 10|16 4`); 201 tests. Only calls on array variables; `forEach`, `find`, `some`, `every` and method chains are still TODO.*
**追記 / Update (js2rust 11, 2026-12-09)**: 配列の `a.forEach(x => ..)`(1行も `=> {` で複数行も)を `for (const x of a)` に直して変換し、`a.some(..)`・`a.every(..)` を `any`・`all` に変換。RNode.js と出力一致(`1|2|3|2|4|6|true false`)、試験202件。`find`・`findIndex`・`includes`・`sort`・メソッドの連鎖は未対応(TODO)。*Array `forEach` (one-line or `=> {` block) becomes `for (const x of a)`, and `some`/`every` become `any`/`all`. Output matches RNode.js (`1|2|3|2|4|6|true false`); 202 tests. `find`, `findIndex`, `includes`, `sort` and chains are still TODO.*
**追記 / Update (js2rust 12, 2026-12-09)**: 配列の `a.sort((p, q) => p - q)`(昇順)・`q - p`(降順)を `sort_by` に、`a.includes(v)` を `contains` に変換。RNode.js と出力一致(`1 2 3|3 1 true false`)、試験203件。比較関数が `p - q` か `q - p` 以外のもの、引数なしの `sort()`(文字列順になる)は未対応(TODO)。*Array `a.sort((p, q) => p - q)` (ascending) and `q - p` (descending) become `sort_by`, and `a.includes(v)` becomes `contains`. Output matches RNode.js (`1 2 3|3 1 true false`); 203 tests. Other comparators and argument-less `sort()` (string order) remain TODO.*
**追記 / Update (js2rust 13, 2026-12-09)**: 配列の `a.indexOf(v)`(見つからなければ -1)・`a.join("-")`・`a.slice(1, 3)`(整数の範囲)を変換。RNode.js と出力一致(`2 -1 5-6-7-8 2 7 6 7`)、試験204件。`join()` の引数なし(区切りは `,`)、`slice` の変数や負の添字、`find`・`findIndex` は未対応(TODO)。*Array `a.indexOf(v)` (-1 when missing), `a.join("-")` and `a.slice(1, 3)` (integer range) are converted. Output matches RNode.js (`2 -1 5-6-7-8 2 7 6 7`); 204 tests. `join()` without an argument, `slice` with variables or negative indexes, `find` and `findIndex` remain TODO.*
**追記 / Update (js2rust 14, 2026-12-09)**: 配列の `a.push(3, 4)`(複数の引数)・`a.pop()`・`a.shift()`・`a.unshift(x)`・`a.reverse()` を変換し、`const f = a.shift()` のように取り出した値も受けられる。RNode.js と出力一致(`3 0 3 2 1`)、試験205件。以前は複数引数の `push` が rustc に弾かれ、`shift` の戻り値は存在しない関数を呼んでいた。空の配列から取ると JS は `undefined` だが、変換後は `NaN`。`splice` は未対応(TODO)。*Array `a.push(3, 4)` (several arguments), `a.pop()`, `a.shift()`, `a.unshift(x)` and `a.reverse()` are converted, and the removed value can be captured (`const f = a.shift()`). Output matches RNode.js (`3 0 3 2 1`); 205 tests. Multi-argument `push` used to be rejected by rustc and `shift` called a non-existent function. From an empty array JS gives `undefined`, the converted code gives `NaN`. `splice` remains TODO.*
**追記 / Update (go2rust 14, 2026-12-09)**: Go の `switch`(式あり `switch x {`・式なし `switch {`、`case a, b:`、`default:`)を `if / else if / else` に変換。文字列を返す関数の戻り値も `&'static str` にした(以前は rustc がエラー)。`go run` と出力一致(`0 A|1 B|2 C|4 250|two-fifty`)、試験206件。`fallthrough`・`switch x := f(); x {`・型 switch(`switch v := x.(type)`)は元のまま残して TODO。*Go `switch` (with or without a tag, `case a, b:`, `default:`) becomes an `if / else if / else` chain, and string return types become `&'static str` (rustc used to reject them). Output matches `go run` (`0 A|1 B|2 C|4 250|two-fifty`); 206 tests. `fallthrough`, `switch x := f(); x {` and type switches stay as TODO.*
**追記 / Update (go2rust 15, 2026-12-09)**: Go の `strings` パッケージ(`ToUpper`・`ToLower`・`Contains`・`HasPrefix`・`HasSuffix`・`Repeat`・`TrimSpace`・`ReplaceAll`)と、文字列に対する `for i, r := range s`(バイト位置と文字コード)を変換。`go run` と出力一致(`HELLO, GO hello, go|true true false|9 ababab|pad 3|0 97|1 98|2 99`)、試験207件。`Split`・`Join`・`Fields`・`Index`・`Builder` は未対応(TODO)。日本語など複数バイトの文字では、`len` はバイト数、`range` の位置はバイト位置で Go と同じ。*Go `strings` functions (`ToUpper`, `ToLower`, `Contains`, `HasPrefix`, `HasSuffix`, `Repeat`, `TrimSpace`, `ReplaceAll`) and `for i, r := range s` over strings (byte offset and rune value) are converted. Output matches `go run` (see above); 207 tests. `Split`, `Join`, `Fields`, `Index` and `Builder` remain TODO. For multi-byte text `len` counts bytes and `range` gives byte offsets, as in Go.*

## 2026-12-09 cs2rust: LINQ と Sort/Reverse

**日本語**: C# の `Sum` `Count(条件)` `Max` `Min` `Any` `All` `Where` `Select` を Rust のイテレーターに、`Sort()` `Reverse()` を `sort_by` `reverse` に変換。実測: 見本 o.cs の出力が `dotnet run` と一致、試験208件成功。制限: 複雑な LINQ(GroupBy・OrderBy・Join)は未対応。

**English**: cs2rust converts C# `Sum`, `Count(pred)`, `Max`, `Min`, `Any`, `All`, `Where`, `Select` into Rust iterators and `Sort()`/`Reverse()` into `sort_by`/`reverse`. Verified: the sample o.cs output matches `dotnet run`; 208 tests pass. Limits: GroupBy, OrderBy and Join are unsupported.


## 2026-12-09 go2rust: strings.Index/Count/TrimPrefix/TrimSuffix

**日本語**: Go の `strings.Index`(無ければ -1)・`Count`・`TrimPrefix`・`TrimSuffix` を Rust の文字列メソッドに変換。実測: `go run` と出力一致、試験208件成功。Split/Join/Fields と map の range は未対応。

**English**: go2rust now converts `strings.Index` (-1 when absent), `Count`, `TrimPrefix` and `TrimSuffix`. Verified against `go run`; 208 tests pass. Split/Join/Fields and map range are still unsupported.


## 2026-12-09 cs2rust: IndexOf/Substring/Replace

**日本語**: C# の `IndexOf`(無ければ -1)・`Substring(a)`・`Substring(a, n)`・`Replace` を Rust の `find`・`get`・`replace` に変換。実測: `dotnet run` と出力一致、試験208件成功。制限: バイト位置で数えるため、日本語など非 ASCII では C#(UTF-16)と位置が違う。範囲外の Substring は例外でなく空文字。

**English**: cs2rust converts C# `IndexOf` (-1 when absent), `Substring(a)`, `Substring(a, n)` and `Replace` to `find`, `get` and `replace`. Verified against `dotnet run`; 208 tests pass. Limits: positions are byte offsets, so they differ from C# (UTF-16) for non-ASCII text; an out-of-range Substring yields an empty string instead of throwing.


## 2026-12-09 js2rust: 文字列メソッドと console.log の呼び出し引数

**日本語**: JavaScript の `toUpperCase` `toLowerCase` `includes` `startsWith` `endsWith` `indexOf`(無ければ -1)`slice` `substring` `replace`(最初の1件)`replaceAll` `charAt` `repeat` を Rust に変換。引用符を含む呼び出しを `console.log` の引数にできない不具合も直した(以前は TODO になっていた)。実測: RNode.js の出力と一致、試験208件成功。制限: 位置はバイト単位(非 ASCII では JS の UTF-16 と異なる)、`substring(a, b)` の a>b の入れ替えと負の位置は未対応、文字列リテラルの中に同じ形の文字列があると書き換える。

**English**: js2rust converts `toUpperCase`, `toLowerCase`, `includes`, `startsWith`, `endsWith`, `indexOf` (-1 when absent), `slice`, `substring`, `replace` (first match), `replaceAll`, `charAt` and `repeat` to Rust, and call arguments containing quotes can now be passed to `console.log` (they used to become a TODO). Verified against RNode.js; 208 tests pass. Limits: byte offsets (differ from JS UTF-16 for non-ASCII), no swapping of `substring(a, b)` when a>b and no negative positions, and text that looks like these calls inside a string literal is rewritten too.


## 2026-12-09 go2rust: strings.Fields/Split/Join と range

**日本語**: Go の `strings.Fields`・`Split`・`Join` を Rust に変換し、`for _, w := range strings.Split(..)` のように呼び出しを直接 range できるようにした。実測: `go run` と出力一致(`3|x|y|z|a-b-c`)、試験208件成功。未対応: map の range、`strings.SplitN`、`Join` の対象が文字列以外のスライスの場合。

**English**: go2rust converts `strings.Fields`, `Split` and `Join` and allows ranging directly over such a call (`for _, w := range strings.Split(..)`). Verified against `go run` (`3|x|y|z|a-b-c`); 208 tests pass. Unsupported: map range, `strings.SplitN` and `Join` over non-string slices.


## 2026-12-09 js2rust: findIndex

**日本語**: JavaScript の `配列.findIndex(x => 条件)` を Rust の `iter().position` に変換(無ければ -1)。式の中や `console.log` の引数でも使える。実測: RNode.js の出力と一致(`1 -1 3`)、試験208件成功。未対応: `find`(undefined を返す)、`split` で作る文字列の配列、`for (const p of ..)`、`splice`。

**English**: js2rust converts `array.findIndex(x => cond)` to `iter().position` (-1 when absent), also inside expressions and `console.log` arguments. Verified against RNode.js (`1 -1 3`); 208 tests pass. Unsupported: `find` (returns undefined), arrays of strings made by `split`, `for (const p of ..)` and `splice`.


## 2026-12-09 js2rust: split(文字列の配列)

**日本語**: JavaScript の `const parts = s.split(",")` を `Vec<&str>` にし、`parts.length`・`parts.join(..)`・`for (const p of parts)` を使えるようにした。実測: RNode.js の出力と一致(`3 a-b-c|a|b|c`)、試験208件成功。制限: 区切りは文字列リテラル1つだけ(空文字や正規表現は未対応)、`split` の結果に `push` などで数値を足す使い方は未確認。

**English**: js2rust turns `const parts = s.split(",")` into a `Vec<&str>` and supports `parts.length`, `parts.join(..)` and `for (const p of parts)`. Verified against RNode.js (`3 a-b-c|a|b|c`); 208 tests pass. Limits: only a single string-literal separator (no empty string or regex); mixing numbers into the result with `push` is unverified.


## 2026-12-09 go2rust: map の range

**日本語**: Go の `for k, v := range m`(`_` を含む形も)を、HashMap の反復に変換(以前は TODO)。Go の map の反復順は不定なので、順序に頼らない処理(合計・存在確認など)だけが一致する。実測: `go run` と出力一致(`has b|12 3`)、試験208件成功(旧試験は「変換される」に更新)。順序に頼る処理は、キーを並べ替えてから回す書き方に直す必要がある。

**English**: go2rust converts `for k, v := range m` (including `_` forms) to a HashMap iteration (it used to be a TODO). Go's map iteration order is unspecified, so only order-independent code (sums, lookups) matches. Verified against `go run` (`has b|12 3`); 208 tests pass (the old test now expects conversion). Order-dependent code must sort the keys first.


## 2026-12-09 go2rust: append の複数引数・sort・スライスの表示

**日本語**: 3件の不具合を直した。(1) `xs = append(xs, 1, 7)` の複数引数が不正な `push(1, 7)` になっていた → 1つずつ `push`。(2) `sort.Ints`・`sort.Strings`・`sort.Float64s` が変換されず残っていた → `sort()` / `sort_by`。(3) `fmt.Println` にスライスを渡すと Rust でビルドできなかった → Go と同じ `[1 2 5]` 形式で表示。実測: `go run` と出力一致(`[1 2 5 7 9] 5 [a b c]|a|b|c`)、試験208件成功。未対応: 構造体のスライスの表示、`sort.Slice`、`append(a, b...)`。

**English**: Fixed three bugs in go2rust: (1) multi-argument `append(xs, 1, 7)` produced an invalid `push(1, 7)`; it now pushes one by one. (2) `sort.Ints`, `sort.Strings` and `sort.Float64s` were left unconverted; they become `sort()` / `sort_by`. (3) passing a slice to `fmt.Println` did not build; it now prints in Go's `[1 2 5]` form. Verified against `go run` (`[1 2 5 7 9] 5 [a b c]|a|b|c`); 208 tests pass. Unsupported: printing slices of structs, `sort.Slice` and `append(a, b...)`.


## 2026-12-09 go2rust: append(a, b...)

**日本語**: Go の `a = append(a, b...)`(スライスを展開して追加)を `extend` に変換。以前は不正な `push(b...)` になっていた。実測: `go run` と出力一致(`[1 2 3 4 5] 5`)、試験208件成功。未対応: `append(x, y...)` で代入先が違う変数、`sort.Slice`。

**English**: go2rust converts `a = append(a, b...)` (spread) to `extend`; it used to emit an invalid `push(b...)`. Verified against `go run` (`[1 2 3 4 5] 5`); 208 tests pass. Unsupported: appends assigned to a different variable, and `sort.Slice`.


## 2026-12-09 go2rust: sort.Slice(1行形式)

**日本語**: Go の `sort.Slice(xs, func(i, j int) bool { return 条件 })` を `sort_by` に変換(`xs[i]`/`xs[j]` を比較の2要素にし、逆向きの条件も作って Less/Greater/Equal を決める)。条件内の `len(xs[i])` も対応。実測: `go run` と出力一致(`[9 5 2 1]|[fig pear apple]`)、試験208件成功。制限: 1行に書いた形だけ(複数行の関数本体は未対応)、安定でない並べ替えで同順位の並びは Go と異なることがある(Rust の `sort_by` は安定、Go は不安定)。

**English**: go2rust converts one-line `sort.Slice(xs, func(i, j int) bool { return cond })` to `sort_by` (`xs[i]`/`xs[j]` become the two elements and the reversed condition decides Greater/Equal); `len(xs[i])` inside the condition works. Verified against `go run` (`[9 5 2 1]|[fig pear apple]`); 208 tests pass. Limits: one-line form only (multi-line bodies unsupported); ties may order differently from Go because Rust's `sort_by` is stable while Go's `sort.Slice` is not.


## 2026-12-09 js2rust: find

**日本語**: JavaScript の `配列.find(x => 条件)` を `iter().find` に変換し、見つからないときは文字列 `undefined` を返す(`console.log` の表示用)。実測: RNode.js の出力と一致(`8 undefined 1`)、試験208件成功。制限: 結果は文字列として扱うので、見つけた値を数値として計算に使う書き方は未対応(`find` の結果に `+` など)。`splice` は未対応。

**English**: js2rust converts `array.find(x => cond)` to `iter().find` and yields the string `undefined` when nothing matches (for `console.log` output). Verified against RNode.js (`8 undefined 1`); 208 tests pass. Limit: the result is a string, so using the found value in arithmetic is unsupported. `splice` is unsupported.


## 2026-12-09 js2rust: splice(削除)

**日本語**: JavaScript の `配列.splice(開始, 個数)`(要素の削除)を `drain` に変換。範囲が配列の長さを超えても JS と同じく切り詰める。実測: RNode.js の出力と一致(`3 1 4 5|2 4`)、試験208件成功。制限: 負の開始位置、要素を差し込む3引数以上の形、戻り値(削除した要素)を使う形は未対応。

**English**: js2rust converts `array.splice(start, count)` (removal) to `drain`, clamping to the array length as JS does. Verified against RNode.js (`3 1 4 5|2 4`); 208 tests pass. Unsupported: negative start, the insertion form with 3 or more arguments, and using the returned removed elements.


## 2026-12-09 cs2rust: クラスの継承(基底のメンバーを写して平らにする)と文字列を返すメソッド

**日本語**: C# の `class D : B` を、基底クラスのフィールド・メソッド・コンストラクターを派生クラスへ写して変換(`virtual`/`override` は外し、オーバーライドされたメソッドは派生側を採用、`: base(..)` の引数は基底コンストラクターの本体へ代入)。あわせて既存の不具合を修正: 文字列を返すメソッドが `&'static str` を返し `\"a\" + x` を不正な Rust にしていた → `String` を返し `format!` で連結。実測: `dotnet run` と出力一致(`I am Rex Woof`)、試験209件成功(回帰試験1件追加)。制限: 基底型の変数に派生を入れる多態(`Animal a = new Dog()`)・`base.Method()` 呼び出し・複数段より先の抽象クラスの細部は未対応。インターフェースの実装は従来どおり trait。

**English**: cs2rust converts C# `class D : B` by copying the base class's fields, methods and constructor into the derived class (`virtual`/`override` are dropped, overridden methods use the derived version, `: base(..)` arguments are substituted into the base constructor body). Also fixed an existing bug: string-returning methods returned `&'static str` and turned `\"a\" + x` into invalid Rust; they now return `String` and concatenate with `format!`. Verified against `dotnet run` (`I am Rex Woof`); 209 tests pass (one regression test added). Limits: polymorphism through a base-typed variable (`Animal a = new Dog()`), `base.Method()` calls and abstract-class details are unsupported. Interface implementation still becomes a trait.


## 2026-12-09 cs2rust: クラス内の自分のメソッド呼び出し

**日本語**: C# のクラスのメソッドから同じクラスのメソッドを `Area()` のように呼ぶ書き方が、Rust で `self.Area()` にならずビルドできなかった不具合を修正。継承で派生側がオーバーライドしたメソッドを基底由来のメソッドが呼ぶ場合も、派生側が呼ばれる(平らにしているため)。実測: `dotnet run` と出力一致(`12|area=12`)、試験209件成功。制限: 基底型の変数を通した多態は未対応のまま。

**English**: Fixed cs2rust so a class method calling another method of the same class as `Area()` becomes `self.Area()` instead of invalid Rust. With inheritance, an inherited method calling an overridden one reaches the derived version (the classes are flattened). Verified against `dotnet run` (`12|area=12`); 209 tests pass. Polymorphism through a base-typed variable is still unsupported.


## 2026-12-09 cs2rust: base.Method() とフィールドのないクラス

**日本語**: C# の `base.Speak()`(オーバーライドの中から基底の実装を呼ぶ)に対応。基底のメソッドを `base_Speak` の名前で派生側に残し、`base.Speak(` をそれへ置き換える。あわせて、フィールドもコンストラクターもないクラスに `new` が作られずビルドできなかった不具合を修正。実測: `dotnet run` と出力一致(`...Woof`)、試験209件成功。制限: 基底型の変数を通した多態は未対応のまま。

**English**: cs2rust supports C# `base.Speak()` (calling the base implementation from an override): the base method is kept in the derived class as `base_Speak` and `base.Speak(` is rewritten to it. Also fixed classes with neither fields nor a constructor, which got no `new` and did not build. Verified against `dotnet run` (`...Woof`); 209 tests pass. Polymorphism through a base-typed variable is still unsupported.


## 2026-12-09 js2rust: splice(差し込み・置換)

**日本語**: JavaScript の `配列.splice(開始, 個数, 要素...)`(要素を差し込む・置き換える形)を Rust の `splice` に変換。個数を 0 にすれば差し込み。実測: RNode.js の出力と一致(`6 9 8 2|5 7 8`)、試験209件成功。制限: 負の開始位置、戻り値(削除した要素)を使う形は未対応。

**English**: js2rust converts `array.splice(start, count, items...)` (insertion and replacement) to Rust's `splice`; count 0 inserts. Verified against RNode.js (`6 9 8 2|5 7 8`); 209 tests pass. Unsupported: negative start and using the removed elements returned.


## 2026-12-09 js2rust: 文字列の slice(-N)

**日本語**: JavaScript の文字列 `s.slice(-5)`(末尾から数える形)を `get(len.saturating_sub(5)..)` に変換。実測: RNode.js の出力と一致(`World llo World ell`)、試験209件成功。制限: 負の数が変数の場合、`slice(a, -b)`、配列の `splice` の負の位置は未対応。

**English**: js2rust converts string `s.slice(-5)` (counting from the end) to `get(len.saturating_sub(5)..)`. Verified against RNode.js (`World llo World ell`); 209 tests pass. Unsupported: negative values held in variables, `slice(a, -b)` and negative positions in array `splice`.


## 2026-12-09 go2rust: Sprintf・構造体のスライス・位置指定の構造体リテラル

**日本語**: 3件を直した。(1) `x := fmt.Sprintf(..)` を `format!` に変換(以前は `fmt.Sprintf` のまま残りビルド不可)。(2) 要素の型を省いた構造体スライス `[]Item{{..}, {..}}` を `vec![Item{..}, ..]` に変換。(3) 位置指定の構造体リテラル `Item{"pen", 1.5, 4}` をフィールド名つきにし、文字列フィールドへ `.to_string()`、小数フィールドの整数リテラルへ `.0` を付ける。`for _, it := range items` は構造体でも動くよう `cloned` にした。実測: `go run` と出力一致(`PEN: 6.00|INK: 6.50|total=12.50`)、試験209件成功。未対応: ネストした構造体のリテラル、`%v` の構造体表示。

**English**: Fixed three things in go2rust. (1) `x := fmt.Sprintf(..)` becomes `format!` (it used to stay as `fmt.Sprintf` and not build). (2) Struct slices with elided element types `[]Item{{..}, {..}}` become `vec![Item{..}, ..]`. (3) Positional struct literals `Item{"pen", 1.5, 4}` get field names, `.to_string()` for string fields and `.0` for integer literals in float fields. `for _, it := range items` now clones so it works for structs. Verified against `go run` (`PEN: 6.00|INK: 6.50|total=12.50`); 209 tests pass. Unsupported: nested struct literals and `%v` of structs.


## 2026-12-09 go2rust: 変数1つの range

**日本語**: Go の `for k := range m`(map はキー、スライスは添字、整数 `range 5` は 0 から)を変換(以前は TODO のうえ本体が残り、変数 `k` が未定義でビルド不可)。語数を数える見本(map + Fields + sort.Strings)が `go run` と一致(`and 2|bat 1|cat 1|hat 1|the 3`)、試験209件成功。制限: map のキーの反復順は不定(順序が要る場合は sort が必要)。

**English**: go2rust converts one-variable `for k := range m` (map keys, slice indexes, and `range 5` from 0). It used to emit a TODO yet keep the body, leaving `k` undefined so the code did not build. A word-count sample (map + Fields + sort.Strings) matches `go run` (`and 2|bat 1|cat 1|hat 1|the 3`); 209 tests pass. Limit: map key order is unspecified (sort when order matters).


## 2026-12-09 cs2rust: Dictionary の foreach(Key/Value)

**日本語**: C# の `foreach (var kv in dict)` と `kv.Key`・`kv.Value` を変換(以前は `dict.iter().copied()` のままでビルド不可)。タプルに複製して回し、`.Key`→`.0`、`.Value`→`.1` にする。実測: `dotnet run` と出力一致(`8 2 True 6`)、試験209件成功。制限: 反復の順序は C# の挿入順と異なる(HashMap のため。合計など順序に頼らない処理だけ一致)、`KeyValuePair` 型の明示や `.Keys`/`.Values` の列挙は未対応。

**English**: cs2rust converts C# `foreach (var kv in dict)` with `kv.Key`/`kv.Value` (it used to leave `dict.iter().copied()` and not build): entries are cloned into tuples and `.Key`/`.Value` become `.0`/`.1`. Verified against `dotnet run` (`8 2 True 6`); 209 tests pass. Limits: iteration order differs from C#'s insertion order (HashMap; order-independent code like sums matches), and explicit `KeyValuePair` types and `.Keys`/`.Values` enumeration are unsupported.


## 2026-12-09 cs2rust: Dictionary の .Keys/.Values と文字列の .Length

**日本語**: C# の `foreach (var k in dict.Keys)`・`dict.Values` を `keys().cloned()`・`values().cloned()` に変換。あわせて、型が分からない変数の `.Length`(ループ変数など)が Rust のフィールド参照のまま残りビルド不可だった不具合を、`(x.len() as i32)` にして修正。実測: `dotnet run` と出力一致(`10 2`)、試験209件成功。制限: 反復順は C# と異なる、`.Length` はバイト数(非 ASCII は C# の UTF-16 と異なる)。

**English**: cs2rust converts `foreach (var k in dict.Keys)` / `dict.Values` to `keys().cloned()` / `values().cloned()`. Also fixed `.Length` on variables of unknown type (such as loop variables), which stayed as a field access and did not build; it is now `(x.len() as i32)`. Verified against `dotnet run` (`10 2`); 209 tests pass. Limits: iteration order differs from C#, and `.Length` counts bytes (differs from C# UTF-16 for non-ASCII text).


## 2026-12-09 js2rust: 文字列の slice(a, -b)

**日本語**: JavaScript の `s.slice(1, -1)`(終わりを末尾から数える形)を `get(1..len.saturating_sub(1))` に変換。実測: RNode.js の出力と一致(`ello Worl Hello World`)、試験209件成功。制限: 開始位置・終了位置が変数の場合、開始が負の2引数形は未対応。

**English**: js2rust converts string `s.slice(1, -1)` (end counted from the back) to `get(1..len.saturating_sub(1))`. Verified against RNode.js (`ello Worl Hello World`); 209 tests pass. Unsupported: start or end held in variables, and the two-argument form with a negative start.


## 2026-12-09 js2rust: JavaScript の class → struct + impl

**日本語**: JavaScript の `class`(`constructor`・メソッド)を Rust の `struct` と `impl` に変換し、`new C(..)` を `C::new(..)`、`obj.method(..);` をメソッド呼び出し文にした。以前は全行が TODO だった。型は推論で決める: フィールドと引数は `f64`、呼び出し側が最初に渡す文字列リテラルの引数と、それを代入するフィールドは `String`(引数は `&str`)、比較を返すメソッドは `bool`、`this.f` を書き換えるメソッドは `&mut self`。実測: RNode.js の出力と一致(`7`、`120|true|125`)、試験210件成功(回帰試験1件追加)。制限: 型推論は上の規則だけ(配列・オブジェクト・真偽値のフィールド、複数の呼び出しで型が違う場合は未対応)、`static`・getter/setter・継承(`extends`)は未対応。

**English**: js2rust converts JavaScript `class` (`constructor` and methods) to a Rust `struct` and `impl`, `new C(..)` to `C::new(..)` and `obj.method(..);` to a method-call statement; before, every line was a TODO. Types are inferred: fields and parameters are `f64`; string-literal arguments in the first call site, and fields assigned from them, are `String` (parameters `&str`); methods returning a comparison return `bool`; methods that assign `this.f` take `&mut self`. Verified against RNode.js (`7` and `120|true|125`); 210 tests pass (one regression test added). Limits: only those inference rules (no array, object or boolean fields; calls with differing types are unsupported), and `static`, getters/setters and `extends` are unsupported.


## 2026-12-09 js2rust: クラスの真偽値フィールドとフィールドを返すメソッド

**日本語**: JavaScript のクラスで、`this.done = false` のように `true`/`false` で初期化したフィールドを `bool` にし、`return this.フィールド;` だけを返すメソッドの戻り値の型をそのフィールドの型(`bool`/`String`)にした。実測: RNode.js の出力と一致(`false|true 1`)、試験210件成功。制限: 文字列の連結を返すメソッド(`this.title + "!"`)、配列・オブジェクトのフィールド、`extends` は未対応。

**English**: In js2rust classes, fields initialised with `true`/`false` (`this.done = false`) are now `bool`, and a method that only returns `this.field;` takes that field's type (`bool`/`String`). Verified against RNode.js (`false|true 1`); 210 tests pass. Unsupported: methods returning string concatenation (`this.title + "!"`), array and object fields, and `extends`.


## 2026-12-09 js2rust: 文字列を返す関数・メソッド

**日本語**: JavaScript の関数・クラスのメソッドで `return "Hello, " + name + "!";` のように文字列の連結や文字列リテラルを返す場合を、戻り値の型 `String` と `format!` に変換(以前は `return` が TODO で、戻り値は `f64` のまま型が合わずビルド不可)。実測: RNode.js の出力と一致(`Hello, Ann!|Ann!!`)、試験210件成功。制限: テンプレート文字列(バッククォート)を返す `return`、文字列と数値が混ざる分岐は未対応。

**English**: js2rust converts functions and class methods that return a string concatenation or literal (`return "Hello, " + name + "!";`) to return type `String` with `format!`; before, the `return` was a TODO and the `f64` return type did not match, so it did not build. Verified against RNode.js (`Hello, Ann!|Ann!!`); 210 tests pass. Unsupported: `return` of template literals (backticks) and branches mixing strings and numbers.


## 2026-12-09 js2rust: テンプレート文字列を返す return と文字列引数の推定

**日本語**: JavaScript の `return 名前: ${name} ` のようなテンプレート文字列を返す関数・メソッドを `format!` と戻り値 `String` に変換。あわせて、最初の呼び出しで文字列リテラルを渡す引数を `&str` にする(以前は `f64` でビルド不可)。実測: RNode.js の出力と一致(`cart has 8 items|box of width 3`)、試験210件成功。制限: 型の推定は最初の呼び出しだけ(別の呼び出しで型が違うと合わない)、文字列を返さない分岐との混在は未対応。

**English**: js2rust converts functions and methods that return a template literal to `format!` with return type `String`. Parameters that receive a string literal in the first call are now `&str` (they were `f64` and did not build). Verified against RNode.js (`cart has 8 items|box of width 3`); 210 tests pass. Limits: types are inferred from the first call only, and branches mixing string and non-string returns are unsupported.


## 2026-12-09 js2rust: クラスの継承(extends)

**日本語**: JavaScript の `class B extends A`(`super(..)`)を、基底クラスのフィールドとメソッドを派生クラスへ写して変換(オーバーライドは派生側、`super(a)` は基底のコンストラクター本体へ展開、文字列の引数に由来するフィールドは `String`)。実測: RNode.js の出力と一致(`2 2 2`)、試験211件成功(回帰試験1件追加)。制限: `super.method()`、基底型の変数を通した多態、`static`・getter/setter は未対応。

**English**: js2rust converts `class B extends A` with `super(..)` by copying the base class's fields and methods into the derived class (overrides use the derived version, `super(a)` expands to the base constructor body, and fields coming from string arguments become `String`). Verified against RNode.js (`2 2 2`); 211 tests pass (one regression test added). Unsupported: `super.method()`, polymorphism through base-typed variables, `static` and getters/setters.


## 2026-12-09 js2rust: super.method()

**日本語**: JavaScript の `super.area()`(オーバーライドの中から基底の実装を呼ぶ)に対応。基底のメソッドを `base_area` の名前で派生側に残し、`super.area(` を `self.base_area(` に置き換える。実測: RNode.js の出力と一致(`18`)、試験211件成功。制限: 基底型の変数を通した多態、`static`・getter/setter、配列フィールドは未対応。

**English**: js2rust supports `super.area()` (calling the base implementation from an override): the base method is kept in the derived class as `base_area` and `super.area(` becomes `self.base_area(`. Verified against RNode.js (`18`); 211 tests pass. Unsupported: polymorphism through base-typed variables, `static`, getters/setters and array fields.


## 2026-12-09 js2rust: getter

**日本語**: JavaScript のクラスの `get area() { .. }` をメソッドにし、`obj.area`(括弧なしの参照)を `obj.area()` に書き換える(クラスの中の `this.area` も同様)。実測: RNode.js の出力と一致(`6|24 4`)、試験211件成功。制限: setter(`set x(v)`)、`static`、配列フィールドは未対応。getter と同じ名前のフィールドがあると誤って書き換える。

**English**: js2rust turns class `get area() { .. }` into a method and rewrites `obj.area` (no parentheses) to `obj.area()`, including `this.area` inside the class. Verified against RNode.js (`6|24 4`); 211 tests pass. Unsupported: setters (`set x(v)`), `static` and array fields. A field with the same name as a getter is rewritten by mistake.


## 2026-12-09 js2rust: static メソッド

**日本語**: JavaScript のクラスの `static square(x) { .. }` を `self` なしの関数にし、`MathUtil.square(5)` を `MathUtil::square(5.0)` に書き換える。実測: RNode.js の出力と一致(`25 8`)、試験211件成功。制限: setter、配列フィールド、`static` のフィールドは未対応。

**English**: js2rust turns class `static square(x) { .. }` into a function without `self` and rewrites `MathUtil.square(5)` to `MathUtil::square(5.0)`. Verified against RNode.js (`25 8`); 211 tests pass. Unsupported: setters, array fields and static fields.


## 2026-12-09 go2rust: 複数行の sort.Slice

**日本語**: Go の `sort.Slice(xs, func(i, j int) bool { .. })` で関数本体が複数行(`if` と `return` を含む)の形を変換。比較用の閉包 `less(i, j)` を作り、添字の並びを `sort_by` で並べ替えてから `xs` を作り直す(比較の中の `xs[i]`・`xs[j]` は元のスライスをそのまま読む)。実測: `go run` と出力一致(`bob 30|cy 30|ann 25`)、試験211件成功。制限: 同順位の並びは Go(不安定)と Rust(安定)で異なることがある。比較関数の中で `xs` を書き換える形は未対応。

**English**: go2rust converts the multi-line form of `sort.Slice(xs, func(i, j int) bool { .. })` (bodies with `if` and `return`). It builds a `less(i, j)` closure, sorts an index permutation with `sort_by` and rebuilds `xs` (`xs[i]`/`xs[j]` inside the comparison read the original slice). Verified against `go run` (`bob 30|cy 30|ann 25`); 211 tests pass. Limits: ties may order differently from Go (unstable) because Rust's sort is stable, and writing to `xs` inside the comparison is unsupported.


## 2026-12-09 js2rust: クラスの配列フィールド

**日本語**: JavaScript のクラスで `this.items = [];` を `Vec<f64>` フィールド(初期値 `Vec::new()`)にし、メソッドの中の `this.items.push(x)`・`.pop()`・`.length`・添字参照を使えるようにした。実測: RNode.js の出力と一致(`2 2`)、試験212件成功(回帰試験1件追加)。原因の修正: 関数ごとに配列の表をリセットする処理が、クラスの配列フィールドの登録を消していた。制限: 初期値が `[]` のフィールドだけ(`[1, 2]` で初期化した配列、文字列の配列、オブジェクトの配列は未対応)。

**English**: In js2rust classes, `this.items = [];` becomes a `Vec<f64>` field (initialised with `Vec::new()`) and `this.items.push(x)`, `.pop()`, `.length` and indexing work inside methods. Verified against RNode.js (`2 2`); 212 tests pass (one regression test added). Root cause fixed: the per-function reset of the array table was erasing the registered class array fields. Limits: only fields initialised with `[]` (arrays initialised with `[1, 2]`, string arrays and object arrays are unsupported).


## 2026-12-09 js2rust: 数値の配列で初期化するクラスのフィールド

**日本語**: JavaScript のクラスの `this.items = [3, 5];` のように数値の配列で初期化するフィールドも `Vec<f64>` にし、コンストラクターの最後で `self_.items = vec![3.0, 5.0];` を設定。実測: RNode.js の出力と一致(`3 3`)、試験212件成功。制限: 数値以外(文字列・オブジェクト・変数)の要素を持つ配列の初期化は未対応。

**English**: js2rust also turns class fields initialised with a numeric array (`this.items = [3, 5];`) into `Vec<f64>` and sets `self_.items = vec![3.0, 5.0];` at the end of the constructor. Verified against RNode.js (`3 3`); 212 tests pass. Unsupported: arrays whose elements are not numeric literals (strings, objects, variables).


## 2026-12-09 go2rust: 構造体の表示(Println / %v)

**日本語**: Go の構造体ごとに、`fmt.Println(p)` や `%v` と同じ `{bob 30 1.5}` の形で表示する `Display` を生成する(構造体のスライスは `[{ann 25 2} {cy 41 0.25}]`)。以前は構造体を `Println` するとビルドできなかった。実測: `go run` と出力一致(`{bob 30 1.5}|[{ann 25 2} {cy 41 0.25}]|{bob 30 1.5} and 2`)、試験212件成功。制限: `%+v`(フィールド名つき)、ネストした構造体のポインター、フィールドが配列・map の構造体は未対応(フィールド型が `Display` を持たないとビルドエラー)。

**English**: go2rust generates a `Display` impl for every Go struct that prints the same `{bob 30 1.5}` form as `fmt.Println(p)` and `%v` (slices of structs print as `[{ann 25 2} {cy 41 0.25}]`). Printing a struct used to fail to build. Verified against `go run` (`{bob 30 1.5}|[{ann 25 2} {cy 41 0.25}]|{bob 30 1.5} and 2`); 212 tests pass. Limits: `%+v` (with field names), pointers to nested structs, and structs with array or map fields (a field type without `Display` fails to build).


## 2026-12-09 js2rust: クラスの setter

**日本語**: JavaScript のクラスの `set value(v) { .. }` を `fn set_value(&mut self, v: f64)` にし、呼び出し側の `a.value = 5;` を `a.set_value(5.0);` に書き換える(getter は従来どおり `a.value()`)。以前は setter が「対応外のメンバー」として捨てられ、代入が壊れていた。実測: RNode.js の出力と一致(`10`)、試験213件成功(回帰試験1件追加)。制限: 代入の行だけを書き換える(`a.value += 1` や式の途中の代入は未対応)、setter の引数は1つの数値のみ。

**English**: js2rust turns a class `set value(v) { .. }` into `fn set_value(&mut self, v: f64)` and rewrites `a.value = 5;` to `a.set_value(5.0);` (getters stay `a.value()`). Setters used to be dropped as unsupported members, which broke the assignment. Verified against RNode.js (`10`); 213 tests pass (one regression test added). Limits: only whole-line assignments are rewritten (not `a.value += 1` or assignments inside expressions), and the setter takes one numeric argument.


## 2026-12-09 go2rust: %+v(フィールド名つきの構造体表示)

**日本語**: Go の `%+v` を `{:#}` に変換し、構造体の `Display` が代替表示のときだけ `{Name:bob Age:30 W:1.5}` の形で出す(通常は `{bob 30 1.5}`)。実測: `go run` と出力一致(`{Name:bob Age:30 W:1.5}|{bob 30 1.5}|7|{bob 30 1.5}`)、試験213件成功。制限: 構造体のスライスの `%+v`、ネストした構造体、`%#v` は未対応。

**English**: go2rust maps Go's `%+v` to `{:#}`; the struct `Display` prints `{Name:bob Age:30 W:1.5}` only in alternate mode (plain mode stays `{bob 30 1.5}`). Verified against `go run` (`{Name:bob Age:30 W:1.5}|{bob 30 1.5}|7|{bob 30 1.5}`); 213 tests pass. Limits: `%+v` of slices of structs, nested structs and `%#v` are unsupported.


## 2026-12-09 js2rust: setter への複合代入

**日本語**: `a.value += 3;`(`-=`・`*=`・`/=` も)を `a.set_value(a.value() + (3.0));` に変換。JS の意味どおり、getter で読んでから setter で書く。実測: RNode.js の出力と一致(`10|26|50`)、試験213件成功(回帰試験を拡張)。制限: 行全体の代入文だけ。`a.value++` や式の途中は未対応。

**English**: js2rust converts compound assignments to setters (`a.value += 3;`, also `-=`, `*=`, `/=`) to `a.set_value(a.value() + (3.0));`: read through the getter, then write through the setter, as in JS. Verified against RNode.js (`10|26|50`); 213 tests pass (regression test extended). Limits: whole-line statements only; `a.value++` and mid-expression forms are unsupported.


## 2026-12-09 go2rust: 入れ子の構造体

**日本語**: Go の構造体のフィールドに別の構造体を持てるようにした(`A Pt` → `A: Pt`)。位置指定の入れ子リテラル `Seg{Pt{1, 2}, "ab"}` も `Seg{A: Pt{X: 1, Y: 2}, Name: "ab".to_string()}` になり、`Println`・`%v`・`%+v`(入れ子も `{A:{X:1 Y:2} ..}`)が Go と同じ表示になる。内側が Copy でなければ外側も Copy にしない。実測: `go run` と出力一致(`{{1 2} {3 4} ab}|{A:{X:1 Y:2} B:{X:3 Y:4} Name:ab}|5`)、試験214件成功(回帰試験1件追加)。制限: 入れ子は1段のリテラルまで、ポインターのフィールド(`*Pt`)・スライスのフィールドは未対応。

**English**: go2rust now supports struct fields whose type is another struct (`A Pt` becomes `A: Pt`). Positional nested literals `Seg{Pt{1, 2}, "ab"}` become `Seg{A: Pt{X: 1, Y: 2}, Name: "ab".to_string()}`, and `Println`, `%v` and `%+v` (including nested `{A:{X:1 Y:2} ..}`) match Go. An outer struct is not `Copy` if an inner one is not. Verified against `go run` (`{{1 2} {3 4} ab}|{A:{X:1 Y:2} B:{X:3 Y:4} Name:ab}|5`); 214 tests pass (one regression test added). Limits: literals nested one level deep only; pointer (`*Pt`) and slice fields are unsupported.


## 2026-12-09 js2rust: setter への ++ / --

**日本語**: `a.value++`・`a.value--`・`--a.value`・`++a.value` を `a.set_value(a.value() + 1.0);`(`- 1.0`)に変換。以前は TODO になりレポートが3項目出ていた。実測: RNode.js の出力と一致(`22|82`)、レポート0項目、試験214件成功(回帰試験を拡張)。制限: 行全体の文だけ。式の中の `a.value++` は JS の「古い値を返す」意味を再現しない(未対応)。

**English**: js2rust converts `a.value++`, `a.value--`, `--a.value` and `++a.value` on setters to `a.set_value(a.value() + 1.0);` (`- 1.0`). They used to stay as TODOs with three report items. Verified against RNode.js (`22|82`), zero report items, 214 tests pass (regression test extended). Limits: whole-line statements only; `a.value++` inside an expression (which yields the old value in JS) is unsupported.


## 2026-12-09 go2rust: 構造体のスライスのフィールド

**日本語**: Go の構造体の `Items []int`(`int`・`int64`・`float64`・`bool`)を `Items: Vec<i64>` にし、`b.Items = append(b.Items, 3)`・`len(b.Items)`・`for _, v := range b.Items`・`b.Items[0]`・表示(`{x [1 2 3]}`、`%+v` も)を変換する。スライスを持つ構造体は `Copy` にしない。実測: `go run` と出力一致(`3 6 1|{x [1 2 3]}`)、試験215件成功(回帰試験1件追加)。制限: 文字列のスライスのフィールド、スライスの初期リテラルでの整数→小数の補正(`[]float64{1}`)、ポインターのフィールドは未対応。

**English**: go2rust turns struct fields like `Items []int` (`int`, `int64`, `float64`, `bool`) into `Items: Vec<i64>` and converts `b.Items = append(b.Items, 3)`, `len(b.Items)`, `for _, v := range b.Items`, `b.Items[0]` and printing (`{x [1 2 3]}`, also `%+v`). Structs holding slices are not `Copy`. Verified against `go run` (`3 6 1|{x [1 2 3]}`); 215 tests pass (one regression test added). Limits: string slice fields, int-to-float fixes inside slice literals (`[]float64{1}`) and pointer fields are unsupported.


## 2026-12-09 go2rust: スライスのリテラルの型の補正

**日本語**: `[]float64{1, 2.5, 3}` の整数を `1.0` にし、`[]string{"a"}` の文字列に `.to_string()` を付ける(構造体のフィールドの初期値でも同様)。以前は `vec![1, 2.5, 3]` で型エラーになっていた。実測: `go run` と出力一致(`15.5 2|{[4 5]}`)、試験215件成功。制限: 変数や式の要素は補正しない(整数の変数を `[]float64` に入れる形は未対応)。

**English**: go2rust writes integers in `[]float64{1, 2.5, 3}` as `1.0` and adds `.to_string()` to strings in `[]string{"a"}` (also for struct field initialisers). Before, `vec![1, 2.5, 3]` failed to type-check. Verified against `go run` (`15.5 2|{[4 5]}`); 215 tests pass. Limits: variable or expression elements are not adjusted (putting an integer variable into a `[]float64` is unsupported).


## 2026-12-09 js2rust: クラスの static フィールド(とパニックの修正)

**日本語**: `static total = 0;` を `static mut Counter_total: f64 = 0.0;` にし、`Counter.total += n;` は `unsafe { Counter_total += n; }`、読み取りは `(unsafe { Counter_total })` に変換する。以前は波括弧のないクラスメンバー(フィールド宣言)でパニックして変換が止まっていたため、波括弧のないメンバーは行として扱い、対応外は報告に出す。実測: RNode.js の出力と一致(`7 7`)、試験216件成功(回帰試験1件追加)。制限: 数値の static フィールドだけ(文字列・オブジェクトは報告)、単独スレッド前提(`static mut`)、`Counter.total++` は未対応。インスタンスの `name = 0;` 形式のフィールドも未対応(報告に出る)。

**English**: js2rust turns `static total = 0;` into `static mut Counter_total: f64 = 0.0;`, `Counter.total += n;` into `unsafe { Counter_total += n; }` and reads into `(unsafe { Counter_total })`. Previously a class member without braces (a field declaration) made the converter panic; such members are now handled line by line and unsupported ones are reported. Verified against RNode.js (`7 7`); 216 tests pass (one regression test added). Limits: numeric static fields only (strings and objects are reported), single-thread assumption (`static mut`), `Counter.total++` is unsupported, and instance fields written as `name = 0;` are reported.


## 2026-12-09 js2rust: インスタンスフィールドの宣言

**日本語**: クラス本体の `count = 0;`(コンストラクターの外のフィールド宣言)を、コンストラクターの先頭の `this.count = 0;` に移してから変換する(コンストラクターが無ければ作る。`static` は対象外)。以前は報告に出るだけで、フィールドが落ちていた。実測: RNode.js の出力と一致(`4 4`)、試験217件成功(回帰試験1件追加)。制限: 波括弧を含む初期値(オブジェクト・関数)、`#private` フィールドは未対応。

**English**: js2rust moves field declarations in a class body (`count = 0;` outside the constructor) to the start of the constructor as `this.count = 0;` before converting (creating a constructor when none exists; `static` is left alone). Before, they were only reported and the fields were lost. Verified against RNode.js (`4 4`); 217 tests pass (one regression test added). Limits: initialisers containing braces (objects, functions) and `#private` fields are unsupported.


## 2026-12-09 js2rust: #private フィールド

**日本語**: クラスの `#n = 1;`・`this.#n` を `priv_n` という名前のフィールドとして変換する(`#label = "k";` のような文字列の private も同様)。以前は `#` を解釈できず変換に失敗していた。実測: RNode.js の出力と一致(`5`)、試験218件成功(回帰試験1件追加)。制限: `#private` のメソッド(`#helper() {}`)と `#x in obj` は未対応。クラス外の `#` を含む文字列は、行頭が `#名前` または `this.#名前` の形のときだけ書き換える。

**English**: js2rust converts class `#n = 1;` and `this.#n` into a field named `priv_n` (string privates such as `#label = "k";` too). Before, `#` was not understood and conversion failed. Verified against RNode.js (`5`); 218 tests pass (one regression test added). Limits: `#private` methods (`#helper() {}`) and `#x in obj` are unsupported. Only line-leading `#name` and `this.#name` are rewritten, so `#` inside strings is left alone.


## 2026-12-09 js2rust: #private メソッドと推移的な &mut self

**日本語**: `#bump(k) {}` と `this.#bump(4)` は `priv_bump` というメソッドとして変換される(前回の `#` の書き換えで対応済みであることを確認)。あわせて、フィールドを書き換えるメソッドを呼ぶだけのメソッドも `&mut self` にする(推移的に決める)。以前は `self.priv_bump(..)` を呼ぶ `run` が `&self` のままで借用エラーになっていた。実測: RNode.js の出力と一致(`7`)、試験219件成功(回帰試験1件追加)。制限: 再帰や相互呼び出しの循環は収束まで回すだけで、`&mut` が不要でも付く場合がある。

**English**: `#bump(k) {}` and `this.#bump(4)` convert to a method named `priv_bump` (confirmed to work through last round's `#` rewrite). Methods that merely call a field-mutating method now also take `&mut self` (decided transitively). Before, `run` calling `self.priv_bump(..)` stayed `&self` and failed with a borrow error. Verified against RNode.js (`7`); 219 tests pass (one regression test added). Limits: cycles are iterated to a fixed point, and `&mut` may be added where it is not strictly needed.


## 2026-12-09 cs2rust: double メソッドの整数 return と基底型の変数

**日本語**: C# の `Shape a = new Sq(3);` のように基底型で宣言した変数は、`new` の型(`Sq`)で `let mut a = Sq::new(3.0);` になり、継承の「平坦化」により `a.Area()` は実際の型のメソッドが呼ばれる(静的に決まる多態)ことを確認。実バグだった `double Area() { return 0; }` の `return 0;` を `return 0.0;` に直した(以前は型エラー)。実測: `dotnet run`(net10.0)と出力一致(`9|10`)、試験220件成功(回帰試験1件追加)。制限: 変数の型が実行時に変わる場合(`Shape a = cond ? new Sq(1) : new Rect(1, 2);`)や、基底型のリスト・引数に入れた多態は未対応(トレイトオブジェクト化が必要)。

**English**: In C#, a variable declared with a base type, as in `Shape a = new Sq(3);`, becomes `let mut a = Sq::new(3.0);` using the type of the `new` expression; with inheritance flattening, `a.Area()` calls the real type's method (statically resolved polymorphism). Fixed a real bug: `return 0;` in a `double` method is now `return 0.0;` (it was a type error). Verified against `dotnet run` (net10.0), `9|10`; 220 tests pass (one regression test added). Limits: variables whose type changes at run time (`Shape a = cond ? new Sq(1) : new Rect(1, 2);`) and polymorphism through lists or parameters of the base type are unsupported (would need trait objects).


## 2026-12-09 cs2rust: インターフェース型の変数と、引数への new の直接渡し

**日本語**: C# の `IShape a = new Sq(3);` を `let mut a = Sq::new(3.0);` に、`Show(a)` を `Show(&mut a)`、`Show(new Rect(2, 5))` を `Show(&mut Rect::new(2.0, 5.0))` に変換する(`Show(IShape x)` は `&dyn IShape`)。以前は宣言が TODO になり、変数が未定義・`new` の直渡しが型エラーだった。実測: `dotnet run`(net10.0)と出力一致(`9|10`)、試験221件成功(回帰試験1件追加)。内部の修正: クラス・インターフェース型の引数を持つ関数の表(`REFFNS`)を、メソッド本体の変換で空に上書きしないようにした。制限: 実行時に型が変わる変数、基底型のリスト(`List<IShape>`)は未対応。

**English**: C# `IShape a = new Sq(3);` becomes `let mut a = Sq::new(3.0);`, `Show(a)` becomes `Show(&mut a)` and `Show(new Rect(2, 5))` becomes `Show(&mut Rect::new(2.0, 5.0))` (`Show(IShape x)` takes `&dyn IShape`). Before, the declaration became a TODO, the variable was undefined and a direct `new` argument was a type error. Verified against `dotnet run` (net10.0): `9|10`; 221 tests pass (one regression test added). Internal fix: the table of functions taking class or interface parameters (`REFFNS`) is no longer overwritten with an empty one by the conversion of method bodies. Limits: variables whose type changes at run time and lists of the base type (`List<IShape>`) are unsupported.


## 2026-12-09 go2rust: 関数を引数に渡す・関数リテラル

**日本語**: Go の `f func(int) int` 引数を `f: impl Fn(i64) -> i64` に、`double := func(x int) int { return x * 2 }` を `let double = |x: i64| -> i64 { x * 2 };` に変換する。あわせて、float64 の引数を持つ関数への整数リテラルの引数(`scale(5, half)`)と、float64 のクロージャの本体の整数リテラル(`v / 2`)を小数にする(Go の型なし定数の挙動)。以前は `func` を含む行が対応外になり、波括弧が崩れてビルドできなかった。実測: `go run` と出力一致(`12|3.5`)、試験222件成功(回帰試験1件追加)。制限: 1行で `return` だけのクロージャ、引数と戻り値が基本型のものだけ。複数行のクロージャ、外の変数を書き換えるクロージャ、スライスを返す関数、`defer` は未対応。

**English**: go2rust turns Go `f func(int) int` parameters into `f: impl Fn(i64) -> i64` and `double := func(x int) int { return x * 2 }` into `let double = |x: i64| -> i64 { x * 2 };`. It also makes integer literals float where Go's untyped constants would: arguments to float64 parameters (`scale(5, half)`) and literals in float64 closure bodies (`v / 2`). Before, lines containing `func` were unsupported and broke the braces, so the output did not build. Verified against `go run` (`12|3.5`); 222 tests pass (one regression test added). Limits: only one-line closures consisting of a single `return` with basic-type parameters and results. Multi-line closures, closures that modify outer variables, functions returning slices, and `defer` are unsupported.


## 2026-12-09 go2rust: defer

**日本語**: 関数の本体の直下にある1行の `defer 文` を、関数の最後(最後が `return` ならその直前)へ逆順に並べ直して変換する。以前は `defer` が TODO になり実行されなかった。実測: `go run` と出力一致(`working 4|cleanup 2|cleanup 1|8|main done`)、試験223件成功(回帰試験1件追加)。制限: 途中の `return`・パニックでは実行されない(近似)、`defer func() { .. }()` のような複数行、ループや `if` の中の `defer` は未対応(元のまま TODO)。`return` の式が defer で変わる値(名前付き戻り値)も未対応。

**English**: go2rust now handles one-line `defer` statements directly in a function body by moving them to the end of the function in reverse order (just before a final `return`). Before, `defer` became a TODO and never ran. Verified against `go run` (`working 4|cleanup 2|cleanup 1|8|main done`); 223 tests pass (one regression test added). Limits: defers do not run on early `return` or panic (an approximation); multi-line forms such as `defer func() { .. }()` and defers inside loops or `if` stay TODO; named results modified by a defer are unsupported.


## 2026-12-09 go2rust: スライスを返す関数

**日本語**: Go の `func squares(n int) []int` を `fn squares(n: i64) -> Vec<i64>` に変換し、`s := squares(4)` の `s` をスライスとして扱い(表示 `[1 4 9 16]`・`len(s)`・`sum(&s)`)、`sum(squares(3))` のように結果を直接スライス引数へ渡す場合は `&` を付ける。以前は戻り値の型 `[]int` を解釈できず、関数全体が対応外になって波括弧が崩れていた。実測: `go run` と出力一致(`[1 4 9 16] 4 30|14`)、試験224件成功(回帰試験1件追加)。制限: 戻り値は int・float64・bool のスライスだけ(文字列のスライスは未対応)、複数戻り値の中のスライスも未対応。

**English**: go2rust converts `func squares(n int) []int` to `fn squares(n: i64) -> Vec<i64>`, treats `s := squares(4)` as a slice (printing `[1 4 9 16]`, `len(s)`, `sum(&s)`) and adds `&` when a call result is passed straight into a slice parameter, as in `sum(squares(3))`. Before, the return type `[]int` was not understood, the whole function became unsupported and the braces broke. Verified against `go run` (`[1 4 9 16] 4 30|14`); 224 tests pass (one regression test added). Limits: only slices of int, float64 and bool are returned (string slices are unsupported), and slices inside multiple return values are unsupported.


## 2026-12-09 cs2rust: インターフェースのリスト(List<IShape>)

**日本語**: C# の `List<IShape> shapes = new List<IShape>();` を `Vec<Box<dyn IShape>>` に、`shapes.Add(new Sq(3));` を `shapes.push(Box::new(Sq::new(3.0)));` に、`foreach (IShape s in shapes)` を `for s in shapes.iter()` に変換する(トレイトオブジェクトの多態)。あわせて `double total = 0;` を `let mut total: f64 = 0.0;` に直した(以前は型エラー)。実測: `dotnet run`(net10.0)と出力一致(`19|2`)、試験225件成功(回帰試験1件追加)。制限: インターフェース型のリストだけ(基底クラスのリストは、継承をインターフェースにしていないため未対応)、リストの初期化子 `{ new Sq(1), .. }`・要素の更新は未対応。

**English**: C# `List<IShape> shapes = new List<IShape>();` becomes `Vec<Box<dyn IShape>>`, `shapes.Add(new Sq(3));` becomes `shapes.push(Box::new(Sq::new(3.0)));` and `foreach (IShape s in shapes)` becomes `for s in shapes.iter()` (trait-object polymorphism). Also `double total = 0;` is now `let mut total: f64 = 0.0;` (it was a type error). Verified against `dotnet run` (net10.0): `19|2`; 225 tests pass (one regression test added). Limits: interface-typed lists only (lists of a base class are unsupported because inheritance is flattened, not turned into interfaces), and list initialisers `{ new Sq(1), .. }` and element updates are unsupported.


## 2026-12-09 cs2rust: インターフェースのリストの初期化子

**日本語**: `new List<IShape> { new Sq(1), new Rect(1, 4) }` を `vec![Box::new(Sq::new(1.0)), Box::new(Rect::new(1.0, 4.0))]`(`Vec<Box<dyn IShape>>`)に変換する。実測: `dotnet run`(net10.0)と出力一致(`24|4`)、試験225件成功(回帰試験を拡張)。制限: 初期化子の要素が `new X(..)` のような式のときだけ。要素の更新・削除、基底クラスのリストは未対応。

**English**: `new List<IShape> { new Sq(1), new Rect(1, 4) }` converts to `vec![Box::new(Sq::new(1.0)), Box::new(Rect::new(1.0, 4.0))]` (`Vec<Box<dyn IShape>>`). Verified against `dotnet run` (net10.0): `24|4`; 225 tests pass (regression test extended). Limits: elements must be expressions such as `new X(..)`; element updates and removals, and lists of a base class, are unsupported.


## 2026-12-09 go2rust: 複数行のクロージャ

**日本語**: Go の `add := func(n int) int { .. }`(本体が複数行、`if` や `return` を含む)を `let mut add = |n: i64| -> i64 { .. };` に変換する。外の変数を書き換えるクロージャ(`count += n`)も動く(`let mut` にするため)。実測: `go run` と出力一致(`7|0 1 7`)、試験226件成功(回帰試験1件追加)。制限: 引数と戻り値が基本型のものだけ。複数行のクロージャの本体では整数リテラルを小数に直さない(`float64` を返すものは自分で `.0` を確認)。外の変数を書き換えるクロージャは `impl Fn` の引数には渡せない(`FnMut`)。`defer func() { .. }()` は未対応。

**English**: go2rust converts Go `add := func(n int) int { .. }` with a multi-line body (including `if` and `return`) to `let mut add = |n: i64| -> i64 { .. };`. Closures that modify outer variables (`count += n`) work because the binding is `let mut`. Verified against `go run` (`7|0 1 7`); 226 tests pass (one regression test added). Limits: basic-type parameters and results only; integer literals in multi-line closure bodies are not turned into floats (check `.0` yourself for `float64` results); a closure that modifies outer variables cannot be passed to an `impl Fn` parameter (it is `FnMut`); `defer func() { .. }()` is unsupported.


## 2026-12-09 go2rust: defer func() { .. }()

**日本語**: 関数の本体の直下にある複数行の `defer func() { .. }()` を、本体を `if true { .. }` のブロックにして関数の最後へ(1行の `defer` と合わせて逆順に)並べ直す。実測: `go run` と出力一致(`body|first-registered-last-run|bye|really`)、試験227件成功(回帰試験1件追加)。制限: 引数つきの `defer func(x int) { .. }(v)`、`recover()` を使う形、途中の `return`・パニックでは実行されない近似は変わらない。

**English**: go2rust moves a multi-line `defer func() { .. }()` directly in a function body to the end of the function as an `if true { .. }` block, in reverse order together with one-line defers. Verified against `go run` (`body|first-registered-last-run|bye|really`); 227 tests pass (one regression test added). Limits: `defer func(x int) { .. }(v)` with arguments and `recover()` are unsupported, and the approximation that defers do not run on early `return` or panic is unchanged.


## 2026-12-09 js2rust: async / await(同期化)と関数名 main の衝突

**日本語**: `async function` と `await` を同期の関数・呼び出しに直す(Promise を使わない単純な逐次の async だけ)。変換時に「実行順が変わる場合がある」旨を報告に出す。`new Promise`・`Promise.`・`.then(` を含むものは対応外として報告し、変換しない。あわせて、JS の関数名 `main` を `js_main` に改名する(以前は Rust の `fn main` と衝突して自己再帰し、スタックあふれで落ちた)。実測: RNode.js の出力と一致(`4 8`)、試験228件成功(回帰試験1件追加)。制限: 本物の async では `await` のたびに他の処理へ制御が移るので、`await` していない同期コードとの実行順が変わる場合がある(例: `main(); console.log("after")` の順序)。`Promise.all`・`setTimeout`・イベントループは未対応。

**English**: js2rust turns `async function` and `await` into plain synchronous functions and calls (only simple sequential async code without Promises) and reports that execution order may change. Code using `new Promise`, `Promise.` or `.then(` is reported as unsupported and left unconverted. Also, a JS function named `main` is renamed `js_main` (it used to collide with Rust's `fn main`, recurse into itself and overflow the stack). Verified against RNode.js (`4 8`); 228 tests pass (one regression test added). Limits: in real async code every `await` yields to other work, so the order relative to synchronous code that does not await can differ (for example `main(); console.log("after")`). `Promise.all`, `setTimeout` and the event loop are unsupported.


## 2026-12-09 cs2rust: 基底クラス型の変数・引数・リスト

**日本語**: C# で基底クラス型の変数・引数・リスト(`List<Shape>`・`Show(Shape x)`・`foreach (Shape s in ..)`)が使われているとき、基底クラスの `virtual`/`abstract` メソッドからインターフェース `IShape` を自動で作り、基底クラスと派生クラスに実装させ、型の使用箇所を `IShape` に置き換える(あとは前回までのインターフェースの変換で `Vec<Box<dyn IShape>>`・`&dyn IShape` になる)。実測: `dotnet run`(net10.0)と出力一致(`19|4`)、試験229件成功(回帰試験1件追加)。制限: 基底クラスのフィールドを外から読む・書く使い方、基底クラス型の戻り値・フィールド、`virtual` でない(隠す)メソッド、多段の継承での中間クラス型の変数は未対応。

**English**: When C# code uses a base class type for variables, parameters or lists (`List<Shape>`, `Show(Shape x)`, `foreach (Shape s in ..)`), cs2rust now builds an interface `IShape` from the base class's `virtual`/`abstract` methods, makes the base and derived classes implement it, and rewrites the type uses to `IShape` (the earlier interface support then yields `Vec<Box<dyn IShape>>` and `&dyn IShape`). Verified against `dotnet run` (net10.0): `19|4`; 229 tests pass (one regression test added). Limits: reading or writing base-class fields from outside, base-class return types and fields, non-virtual (hidden) methods, and variables typed as an intermediate class in multi-level hierarchies are unsupported.


## 2026-12-09 go2rust: strconv・strings.Builder・min/max

**日本語**: Go の `n, err := strconv.Atoi(s)` を `match s.parse::<i64>() { Ok(v) => (v, None), Err(e) => (0, Some(e.to_string())) }` に、`strconv.Itoa(x)` を `(x).to_string()` に、`var sb strings.Builder` を `let mut sb = String::new();`(`sb.WriteString(x)` → `push_str`、`sb.String()` → `clone()`、`sb.Len()`)に、組み込みの `min(a, b)`・`max(a, b)` を `std::cmp::min`・`max` に変換する。実測: `go run` と出力一致(`43 2|xxx|3 7`)、試験230件成功(回帰試験1件追加)。制限: `Atoi` のエラーメッセージは Go と文言が違う(`err` を表示すると差が出る)、`strconv.ParseFloat`・`Quote`・`bufio`・`os.Args` は未対応、`min`/`max` は整数・同じ型の引数だけ(小数は `f64::min` が必要)。

**English**: go2rust converts `n, err := strconv.Atoi(s)` to a `match s.parse::<i64>()` returning `(v, None)` or `(0, Some(msg))`, `strconv.Itoa(x)` to `(x).to_string()`, `var sb strings.Builder` to `let mut sb = String::new();` (`WriteString` to `push_str`, `String()` to `clone()`, `Len()`), and the built-in `min`/`max` to `std::cmp::min`/`max`. Verified against `go run` (`43 2|xxx|3 7`); 230 tests pass (one regression test added). Limits: the `Atoi` error text differs from Go's (printing `err` shows the difference); `strconv.ParseFloat`, `Quote`, `bufio` and `os.Args` are unsupported; `min`/`max` work for integers of one type only (floats need `f64::min`).


## 2026-12-09 go2rust: strconv.ParseFloat と float 変数の整数リテラル

**日本語**: Go の `f, err := strconv.ParseFloat(s, 64)` を `match s.parse::<f64>()`(成功なら `(v, None)`、失敗なら `(0.0, Some(msg))`)に変換し、`f` を float64 の変数として覚えて、`f*2` の整数リテラルを `f*2.0` にする(Go の型なし定数の挙動)。以前は `f64 * {integer}` の型エラーだった。実測: `go run` と出力一致(`5 0 true`)、試験231件成功(回帰試験1件追加)。制限: 小数と見なす変数は `ParseFloat` の結果だけ(`var x float64` や `x := 1.5` からの登録は未対応)、`ParseFloat` の第2引数は 64 だけ、エラーメッセージは Go と文言が違う。

**English**: go2rust converts `f, err := strconv.ParseFloat(s, 64)` to a `match s.parse::<f64>()` giving `(v, None)` or `(0.0, Some(msg))`, remembers `f` as a float64 variable and turns integer literals next to it into floats (`f*2` becomes `f*2.0`, matching Go's untyped constants). Before, `f64 * {integer}` was a type error. Verified against `go run` (`5 0 true`); 231 tests pass (one regression test added). Limits: only `ParseFloat` results are tracked as floats (`var x float64` and `x := 1.5` are not registered yet), only bit size 64 is handled, and the error text differs from Go's.


## 2026-12-09 go2rust: float64 変数の登録(整数リテラルを小数にする)

**日本語**: `var a float64`・`b := 1.5`・`b := float64(..)`・float64 の引数・`ParseFloat` の結果を float64 の変数として関数ごとに覚え、`a = 3` を `a = 3.0`、`a*2 + b*4` を `a*2.0 + b*4.0`、`x / 2` を `x / 2.0` にする(Go の型なし定数の挙動)。関数ごとに表を空にするので、別の関数の同名の変数には影響しない(最初の実装では引数 `x` が別の関数の `x * 2` に漏れて壊れ、既存の試験で見つけて直した)。実測: `go run` と出力一致(`12 4.5`)、試験232件成功(回帰試験1件追加)。制限: 式の中の変数どうしの型推論はしない(`float64(n) * 2` のような型変換の式、構造体のフィールドの float64 は未対応)、クロージャの中で同名の整数引数を使う場合は区別できない。

**English**: go2rust now remembers, per function, variables of type float64 (`var a float64`, `b := 1.5`, `b := float64(..)`, float64 parameters and `ParseFloat` results) and turns integer literals next to them into floats: `a = 3` becomes `a = 3.0`, `a*2 + b*4` becomes `a*2.0 + b*4.0` and `x / 2` becomes `x / 2.0` (Go's untyped-constant behaviour). The table is cleared at every function, so a same-named variable in another function is unaffected (the first implementation leaked parameter `x` into another function's `x * 2`; an existing test caught it and it is fixed). Verified against `go run` (`12 4.5`); 232 tests pass (one regression test added). Limits: no type inference across expressions (`float64(n) * 2` conversions, float64 struct fields), and a same-named integer parameter inside a closure cannot be told apart.


## 2026-12-09 go2rust: 構造体の float64 フィールドの整数リテラル

**日本語**: 構造体の `W float64` のようなフィールドについて、`a.W = 4` を `a.W = 4.0`、`a.W * 2` を `a.W * 2.0`、`3 + a.W` を `3.0 + a.W` にする(フィールド名で判定するため、別の構造体の同名の整数フィールドがあると誤って小数にする可能性がある)。実測: `go run` と出力一致(`4 8 7 4`)、試験233件成功(回帰試験1件追加)。制限: 同名で型が違うフィールド、入れ子の構造体のフィールド、ポインター経由の代入は未対応。

**English**: For struct fields such as `W float64`, go2rust turns `a.W = 4` into `a.W = 4.0`, `a.W * 2` into `a.W * 2.0` and `3 + a.W` into `3.0 + a.W`. The decision is made by field name, so a same-named integer field in another struct could be mistaken for a float. Verified against `go run` (`4 8 7 4`); 233 tests pass (one regression test added). Limits: same-named fields of different types, fields of nested structs and assignments through pointers are unsupported.


## 2026-12-09 go2rust: bufio.Scanner(標準入力)と os.Args

**日本語**: Go の `sc := bufio.NewScanner(os.Stdin)` と `for sc.Scan() { ... sc.Text() ... }` を `for __line in std::io::stdin().lines()...`(`sc.Text()` は `__line.as_str()`)に、`len(os.Args)` を `(std::env::args().count() as i64)`、`os.Args[1]` を `std::env::args().nth(1).unwrap_or_default()` に変換する。実測: 3行の標準入力と引数 `hello` で `go run` と出力一致(`2|hello|1 a|2 b|3 c`)、試験234件成功(回帰試験1件追加)。直した点: `for sc.Scan() {` が汎用の `for 条件 {`(while)に先に取られていたため、スキャナー用の分岐を前へ移した。制限: `sc.Err()`・`sc.Buffer()`・`bufio.NewReader`・`fmt.Scan`・`os.Args[1:]` は未対応、複数のスキャナーは区別せず同じ標準入力として扱う。

**English**: go2rust converts `sc := bufio.NewScanner(os.Stdin)` with `for sc.Scan() { ... sc.Text() ... }` into `for __line in std::io::stdin().lines()...` (`sc.Text()` becomes `__line.as_str()`), `len(os.Args)` into `(std::env::args().count() as i64)` and `os.Args[1]` into `std::env::args().nth(1).unwrap_or_default()`. Verified with three lines on stdin and the argument `hello`: identical to `go run` (`2|hello|1 a|2 b|3 c`); 234 tests pass (one regression test added). Fixed on the way: `for sc.Scan() {` was first taken by the generic `for cond {` (while) branch, so the scanner branch was moved earlier. Limits: `sc.Err()`, `sc.Buffer()`, `bufio.NewReader`, `fmt.Scan` and `os.Args[1:]` are unsupported, and several scanners are all treated as the same stdin.


## 2026-12-09 go2rust: fmt.Scan と os.Args[1:]

**日本語**: Go の `fmt.Scan(&n, &x)` を `n = __scan(); x = __scan();` に変換し、空白区切りの標準入力から1語ずつ読む補助関数 `__scan<T: FromStr>()` を出力の末尾へ付ける(使われたときだけ)。文字列の変数(`var name string`)は `&str` で表しているので、読んだ文字列を `Box::leak` して借用にする(小さい入力向けの近似)。`os.Args[1:]` は `std::env::args().skip(1).collect::<Vec<String>>()`。実測: `go run` と出力一致(`42 3 bob`、入力 `21 1.5` と `bob`)、試験235件成功(回帰試験1件追加)。**検証の注意**: PowerShell のパイプで標準入力を渡すと先頭に BOM が付いて数値の解析に失敗する。標準入力を渡す試験は `cmd /c "exe < in.txt"` か、BOM なしのファイルのリダイレクトを使う。制限: 読み込みに失敗すると `expect` でパニックする(Go は 0 を返す)、`fmt.Scanln`・`fmt.Scanf`・`bufio.NewReader` は未対応。

**English**: go2rust converts `fmt.Scan(&n, &x)` to `n = __scan(); x = __scan();` and appends, only when used, a helper `__scan<T: FromStr>()` that reads whitespace-separated tokens from stdin. String variables (`var name string`) are represented as `&str`, so the token is `Box::leak`ed into a borrow (an approximation fine for small inputs). `os.Args[1:]` becomes `std::env::args().skip(1).collect::<Vec<String>>()`. Verified against `go run` (`42 3 bob` for input `21 1.5` and `bob`); 235 tests pass (one regression test added). **Testing note**: piping stdin through PowerShell prepends a BOM and breaks number parsing; use `cmd /c "exe < in.txt"` or a redirected file without BOM. Limits: a read failure panics through `expect` (Go leaves 0), and `fmt.Scanln`, `fmt.Scanf` and `bufio.NewReader` are unsupported.


## 2026-12-09 cs2rust: Console.ReadLine・int.Parse・Main の args

**日本語**: C# の `Console.ReadLine()` を `__read_line().unwrap_or_default()`(標準入力の1行、末尾の改行を除く)に、`int.Parse(x)`・`long.Parse`・`double.Parse`・`float.Parse` を `(x).trim().parse::<i32>().unwrap()` などに、`while ((line = Console.ReadLine()) != null)` を `while let Some(line) = __read_line()` に、`static void Main(string[] args)` の `args` を `std::env::args().skip(1)` に変換する。`string line = Console.ReadLine();` は `String` で宣言する。補助関数 `__read_line` は使われたときだけ出力の末尾へ付く。実測: `dotnet run`(net10.0)と出力一致(`0|42|3|first|second`、標準入力は `cmd /c` のリダイレクト)、試験236件成功(回帰試験1件追加)。制限: `int.TryParse`・`Convert.ToInt32`・`Console.Read`・`Console.In` は未対応、不正な数値は Rust ではパニックする(C# は例外)。

**English**: cs2rust converts `Console.ReadLine()` to `__read_line().unwrap_or_default()` (one stdin line without the trailing newline), `int.Parse(x)`, `long.Parse`, `double.Parse` and `float.Parse` to `(x).trim().parse::<i32>().unwrap()` and so on, `while ((line = Console.ReadLine()) != null)` to `while let Some(line) = __read_line()`, and the `args` of `static void Main(string[] args)` to `std::env::args().skip(1)`. `string line = Console.ReadLine();` is declared as `String`. The helper `__read_line` is appended only when used. Verified against `dotnet run` (net10.0): `0|42|3|first|second` with stdin redirected through `cmd /c`; 236 tests pass (one regression test added). Limits: `int.TryParse`, `Convert.ToInt32`, `Console.Read` and `Console.In` are unsupported, and an invalid number panics in Rust (C# throws).


## 2026-12-09 cs2rust: int.TryParse と K&R 形式の else

**日本語**: C# の `if (int.TryParse(s, out int n)) { .. } else { .. }` を `if let Ok(n) = (s).trim().parse::<i32>() { .. } else { .. }`(`long`・`double`・`float` も)に変換し、`n` の型(整数・小数)を覚える。あわせて、K&R 形式の `} else {`・`} else if (c) {` を `}`・`else`・`{` の3行に分けてから変換するようにした(以前は `} else {` の行が丸ごと TODO になっていた。Allman 形式のソースだけが動いていた)。実測: `dotnet run`(net10.0)と出力一致(`13|5|bad b`)、試験237件成功(回帰試験1件追加)。制限: `n` は `if let` の中でだけ使える(C# では if の後でも見える)、`!int.TryParse(..)`・`&&` との組み合わせ・`out var` は未対応。

**English**: cs2rust converts C# `if (int.TryParse(s, out int n)) { .. } else { .. }` to `if let Ok(n) = (s).trim().parse::<i32>() { .. } else { .. }` (also `long`, `double`, `float`) and remembers the type of `n`. It also splits K&R `} else {` and `} else if (c) {` into `}`, `else` and `{` lines before converting (before, the whole `} else {` line became a TODO and only Allman-style sources worked). Verified against `dotnet run` (net10.0): `13|5|bad b`; 237 tests pass (one regression test added). Limits: `n` is usable only inside the `if let` (C# keeps it in scope after the `if`), and `!int.TryParse(..)`, combinations with `&&` and `out var` are unsupported.


## 2026-12-09 cs2rust: Convert.ToInt32 / ToInt64 / ToDouble / ToString

**日本語**: C# の `Convert.ToInt32(x)` を、文字列(リテラル・文字列変数・`Console.ReadLine()`)なら `(x).trim().parse::<i32>().unwrap()`、小数の変数・リテラルなら C# と同じ偶数丸めの `((x).round_ties_even() as i32)`、それ以外は `((x) as i32)` に変換する(`ToInt64`・`ToDouble`・`ToString` も)。実測: `dotnet run`(net10.0)と出力一致(`47|1.5|41`、`2.5→2`・`3.5→4` の偶数丸めを含む)、試験238件成功(回帰試験1件追加)。制限: 型が分からない式(メソッドの戻り値など)は整数として扱う(小数だと切り捨てになり C# と違う)、`Convert.ToInt32(s, 16)` の基数指定・`ToBoolean` は未対応。

**English**: cs2rust converts `Convert.ToInt32(x)` to `(x).trim().parse::<i32>().unwrap()` for strings (literals, string variables, `Console.ReadLine()`), to `((x).round_ties_even() as i32)` for float variables and literals (the same banker's rounding as C#), and to `((x) as i32)` otherwise; `ToInt64`, `ToDouble` and `ToString` likewise. Verified against `dotnet run` (net10.0): `47|1.5|41` including the banker's rounding `2.5 to 2` and `3.5 to 4`; 238 tests pass (one regression test added). Limits: expressions of unknown type (such as method return values) are treated as integers (a float would be truncated, unlike C#), and radix forms such as `Convert.ToInt32(s, 16)` and `ToBoolean` are unsupported.


## 2026-12-09 cs2rust: Math.Round / Math.Truncate

**日本語**: C# の `Math.Round(x)`(偶数丸め)を `(x as f64).round_ties_even()`、`Math.Truncate(x)` を `.trunc()` に変換する。実測: `dotnet run`(net10.0)と出力一致(`2|4|-2|-3`)、試験238件成功。制限: 桁数つきの `Math.Round(x, 2)` は未対応(`2.675` を C# は `2.68` にするが、2進小数のままだと `2.67` になり結果が違うため、あえて TODO のまま)。

**English**: cs2rust converts `Math.Round(x)` (banker's rounding) to `(x as f64).round_ties_even()` and `Math.Truncate(x)` to `.trunc()`. Verified against `dotnet run` (net10.0): `2|4|-2|-3`; 238 tests pass. Limit: `Math.Round(x, 2)` with digits is left as a TODO on purpose (C# gives `2.68` for `2.675` while binary scaling gives `2.67`).


## 2026-12-09 go2rust: fmt.Scanln

**日本語**: Go の `fmt.Scanln(&a, &b)` を `fmt.Scan` と同じく空白区切りの読み取り(`__scan`)に変換する。実測: `go run` と出力一致(`6 2`)。制限: 行末で止まる Scanln の厳密な動作(足りない入力でのエラー)は再現せず、戻り値(`n, err := fmt.Scanln`)は未対応。

**English**: `fmt.Scanln(&a, &b)` is converted like `fmt.Scan` (whitespace-separated `__scan`). Verified against `go run` (`6 2`). Limit: Scanln's strict end-of-line behaviour (errors on missing input) is not reproduced, and return values (`n, err := fmt.Scanln`) are unsupported.


## 2026-12-09 cs2rust: !int.TryParse と for 内の continue

**日本語**: C# の `if (!int.TryParse(s, out int n)) { ...; continue; }` を、`n` を先に宣言して `if !(match parse { Ok(v) => { n = v; true } Err(_) => false })` に変換する(以降のコードで `n` を使える)。あわせて既存の不具合を修正: `for` を `while` にした出力で `continue` がカウンターの更新を飛ばし、無限ループになっていた。`continue` の前に `i += 1` を入れる(`{ i += 1; continue; }`、内側の `while` / `foreach` の `continue` はそのまま)。実測: `dotnet run`(net10.0)と出力一致(`bad x` / `19`)、試験239件成功(回帰試験1件追加)。制限: `else` つきの `!TryParse`、`out var` は未対応。

**English**: cs2rust converts `if (!int.TryParse(s, out int n)) { ...; continue; }` by declaring `n` first and using `if !(match parse { Ok(v) => { n = v; true } Err(_) => false })`, so `n` is usable afterwards. It also fixes an existing bug: in `for` loops emitted as `while`, `continue` skipped the counter update and looped forever; it now emits `{ i += 1; continue; }` (`continue` in inner `while` / `foreach` is unchanged). Verified against `dotnet run` (net10.0): `bad x` / `19`; 239 tests pass (one regression test added). Limits: `!TryParse` with `else` and `out var` are unsupported.


## 2026-12-09 go2rust / js2rust: for 内の continue の無限ループ修正

**日本語**: Go と JavaScript の C 形式 `for`(`for i := 0; i < n; i++`)を `while` にした出力では、`continue` がカウンターの更新を飛ばして無限ループになっていた(巡回で発見)。更新を条件の評価の側(`while { if !__first { i += 1; } __first = false; i < n } { ... }`)に移し、`continue` でも必ず進むようにした。内側の別のループの `continue` にも影響しない。実測: Go(`go run`)・JavaScript(RNode.js)と出力一致(どちらも `9`)、試験240件成功(回帰試験1件追加、既存3件の期待値を更新)。cs2rust は前の巡回で `continue` の前に更新を入れる方式で修正済み。

**English**: In go2rust and js2rust, C-style `for` loops emitted as `while` skipped the counter update on `continue` and looped forever (found during patrol). The update now lives in the condition (`while { if !__first { i += 1; } __first = false; i < n } { ... }`), so `continue` always advances and loops nested inside are unaffected. Verified against Go (`go run`) and JavaScript (RNode.js): both print `9`; 240 tests pass (one regression test added, three expectations updated). cs2rust was fixed earlier by emitting the update before `continue`.


## 2026-12-09 go2rust: bufio.NewReader / ReadString

**日本語**: Go の `r := bufio.NewReader(os.Stdin)` と `line, err := r.ReadString('\n')` を、標準入力の1行読み(改行を含む。`__read_line_nl`)に変換する。`err` は行が空のとき `Some("EOF")`。実測: `go run` と出力一致(`got: hello world 11`、`strings.TrimSpace` つき)、試験241件成功(回帰試験1件追加)。制限: 区切りは `'\n'` のみ、`ReadRune` などは未対応、最終行に改行がない場合の EOF エラーは Go と違う(入力があれば `err` は `None`)。

**English**: go2rust converts `r := bufio.NewReader(os.Stdin)` and `line, err := r.ReadString('\n')` to a one-line stdin read that keeps the newline (`__read_line_nl`); `err` is `Some("EOF")` only when the line is empty. Verified against `go run` (`got: hello world 11` with `strings.TrimSpace`); 241 tests pass (one regression test added). Limits: only the `'\n'` delimiter, `ReadRune` and others unsupported, and the EOF error for a last line without a newline differs from Go (`err` stays `None` when there is input).

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は js2rust のジェネレーター、C# の基底クラス型の戻り値・フィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: js2rust generators, C# base-class return types and fields.


## 2026-12-09 pl2pl 依存の更新(Cargo.lock のみ)

**日本語**: `cargo update`(互換範囲)で serde 系 1.0.230(旧 1.0.229 は yanked)・ureq 3.6.0 などを更新し、`cargo audit` の yanked 警告が消えた(serde_json は 1.0.157 のまま)。`cargo test --locked` 241件成功。ソースの変更なし。

**English**: `cargo update` (compatible range) moved the serde family to 1.0.230 (1.0.229 was yanked) and ureq to 3.6.0, clearing the yanked warning in `cargo audit` (serde_json stays at 1.0.157). `cargo test --locked`: 241 pass. No source changes.


## 2026-12-09 cs2rust: 基底クラス型の戻り値(`static Animal Make()`)

**日本語**: C# で基底クラス(`virtual` つき)を戻り値の型にするメソッドを、`-> Box<dyn IAnimal>` と `return Box::new(Dog::new(..))` に変換する。あわせてインターフェースの `string` 戻り値が `&str` のため `String` を返す実装と食い違い、ビルドできなかった不具合を修正(トレイトと実装の両方を `String` に)。さらに、基底型の使用の判定が行頭の複数行に効いていなかったので `(?m)` を付けた。実測: `dotnet run`(net10.0)と出力一致(`Rex barks` / `Cat makes a sound`)、試験242件成功(回帰試験1件追加)。制限: 基底型の変数経由のフィールド参照(`a.Legs`)は未対応(フィールドはトレイトに出ないためビルドエラーになる)。

**English**: cs2rust converts methods whose return type is a base class with `virtual` members to `-> Box<dyn IAnimal>` with `return Box::new(Dog::new(..))`. It also fixes a build failure where interface `string` returns were `&str` in the trait but `String` in implementations (both now `String`), and adds `(?m)` so base-type usage is detected on any line. Verified against `dotnet run` (net10.0): `Rex barks` / `Cat makes a sound`; 242 tests pass (one regression test added). Limit: reading a field through a base-typed variable (`a.Legs`) is unsupported (fields are not in the trait, so it fails to build).

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の基底型経由のフィールド参照(トレイトにゲッターを足す)、js2rust のジェネレーター(状態機械に変換、まず `function*` + `yield` の単純形)。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: field access through base-typed variables (add getters to the trait) and js2rust generators (state machine, simple `function*` + `yield` first).


## 2026-12-09 js2rust: ジェネレーター(function*)と配列を返す関数

**日本語**: JavaScript の `function* g() { yield a; }` を、`yield` の値を `Vec<f64>` に集めて返す関数にする(`yield e;` → `__y.push(e);`)。あわせて、ローカルの配列(`const out = []`)を `return` する普通の関数も `-> Vec<f64>` で変換できるようにし、`const r = g(..)` と `for (const x of g(..))` を扱う。実測: RNode.js と出力一致(`22`)、試験243件成功(回帰試験1件追加)。制限: 遅延評価ではなく先に全部集めるので、無限のジェネレーター・`yield` の戻り値の利用・`yield*`・副作用の実行順(`yield` と消費側の交互実行)は未対応・不一致になる。

**English**: js2rust turns `function* g() { yield a; }` into a function that collects the yielded values into a `Vec<f64>` (`yield e;` becomes `__y.push(e);`). Ordinary functions that `return` a local array (`const out = []`) now convert with `-> Vec<f64>` too, and `const r = g(..)` and `for (const x of g(..))` are handled. Verified against RNode.js (`22`); 243 tests pass (one regression test added). Limits: values are collected eagerly rather than lazily, so infinite generators, using the value of `yield`, `yield*` and the interleaving of side effects between the generator and its consumer are unsupported or differ.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の基底型経由のフィールド参照(トレイトにゲッターを足す)、js2rust の `[...g()]` と配列を返す関数の引数渡し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: C# field access through base-typed variables (getters in the trait), js2rust `[...g()]` and passing returned arrays.


## 2026-12-09 cs2rust: 基底型の変数からのフィールド参照(`a.Legs`)

**日本語**: 基底クラスの公開フィールド(`public int Legs;`)を、トレイトに出せないため各クラスにゲッターのメソッド(`Get_Legs`)として足し、基底型の変数からの `a.Legs` を `a.Get_Legs()` にする。文字列を返すゲッターで `return self.Name;` が `&self` から移動できない問題は `.clone()` で解決。実測: `dotnet run`(net10.0)と出力一致(`Rex barks` / `4` / `Cat makes a sound`)、試験244件成功(回帰試験1件追加)。制限: 基底型の変数への代入(`a.Legs = 5`)、プロパティ(`{ get; set; }`)、基底型の `List` 要素のフィールドは未対応。

**English**: Public base-class fields (`public int Legs;`) cannot appear in a trait, so each class gets a getter method (`Get_Legs`) and `a.Legs` on a base-typed variable becomes `a.Get_Legs()`. String getters that returned `self.Name` from `&self` now use `.clone()`. Verified against `dotnet run` (net10.0): `Rex barks` / `4` / `Cat makes a sound`; 244 tests pass (one regression test added). Limits: assigning through a base-typed variable (`a.Legs = 5`), properties (`{ get; set; }`) and fields of base-typed `List` elements are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は js2rust の `[...g()]`、C# の基底型変数への代入とプロパティ、他の変換器の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: js2rust `[...g()]`, C# assignment through base-typed variables and properties.


## 2026-12-09 cs2rust: 基底型の変数へのフィールド代入(`a.Legs = 7`)と自動プロパティの確認

**日本語**: 基底型の変数への `a.Legs = expr;` を `a.Set_Legs(expr);` に変換する(各クラスに `Set_Legs` を足し、トレイトでは `&mut self`)。メソッド内で `self.X = 文字列の引数` を `.to_string()` で所有する文字列にするようにもした。また、自動プロパティ(`public int Count { get; set; }`)は既に変換できることを実測で確認した(`hits:7` / `7`、変更なし)。実測: `dotnet run`(net10.0)と出力一致(`Rex barks` / `6` / `Cat makes a sound`)、試験245件成功(回帰試験1件追加)。制限: `a.Legs += 1` のような複合代入、基底型の `List` の要素のフィールドは未対応。

**English**: Assignments through a base-typed variable (`a.Legs = expr;`) become `a.Set_Legs(expr);` (each class gets `Set_Legs`; the trait takes `&mut self`). Inside methods, `self.X = <string variable>` now uses `.to_string()`. Auto-properties (`public int Count { get; set; }`) were also confirmed to convert already (`hits:7` / `7`, no change). Verified against `dotnet run` (net10.0): `Rex barks` / `6` / `Cat makes a sound`; 245 tests pass (one regression test added). Limits: compound assignments such as `a.Legs += 1` and fields of base-typed `List` elements are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は js2rust の `[...g()]`、C# の `a.Legs += 1`(複合代入)と基底型の `List` 要素のフィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: js2rust `[...g()]`, C# compound assignment through base-typed variables and fields of base-typed list elements.


## 2026-12-09 cs2rust: 基底型の変数への複合代入(`a.Legs += 3`)

**日本語**: 基底型の変数への `a.Legs += expr;`(`+= -= *= /= %=`)を `a.Set_Legs(a.Get_Legs() + (expr));` に変換する。実測: `dotnet run`(net10.0)と出力一致(`(4+2+3)*2` で `18`)、試験245件成功(既存の回帰試験に確認を追加)。制限: `a.Legs++`、基底型の `List` の要素のフィールドは未対応。

**English**: Compound assignments through a base-typed variable (`a.Legs += expr;` with `+= -= *= /= %=`) become `a.Set_Legs(a.Get_Legs() + (expr));`. Verified against `dotnet run` (net10.0): `18` for `(4+2+3)*2`; 245 tests pass (extra check added to the existing regression test). Limits: `a.Legs++` and fields of base-typed `List` elements are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は js2rust の `[...g()]`、C# の `a.Legs++` と基底型の `List` 要素のフィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: js2rust `[...g()]`, C# `a.Legs++` and fields of base-typed list elements.


## 2026-12-09 js2rust: `[...g()]`(ジェネレーターの展開)

**日本語**: `const a = [...g()];` を、ジェネレーターを集めた `Vec<f64>` をそのまま受ける `let mut a: Vec<f64> = g();` に変換する。実測: RNode.js と出力一致(`10 3`)、試験245件成功(既存の回帰試験に確認を追加)。制限: 展開できるのは引数つきを含む `function*` の呼び出し1つだけ(`[...a, ...b]` や配列の展開は未対応)。

**English**: `const a = [...g()];` becomes `let mut a: Vec<f64> = g();` using the collected generator values. Verified against RNode.js (`10 3`); 245 tests pass (extra check added to the existing regression test). Limit: only a single `function*` call can be spread (`[...a, ...b]` and spreading plain arrays are unsupported).

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の `a.Legs++` と基底型の `List` 要素のフィールド、js2rust の `[...a, ...b]`。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: C# `a.Legs++`, fields of base-typed list elements, js2rust `[...a, ...b]`.


## 2026-12-09 cs2rust: 基底型の変数への ++ / --(`a.Legs++`)

**日本語**: 基底型の変数の `a.Legs++;` / `a.Legs--;` を `a.Set_Legs(a.Get_Legs() + 1);` に変換する。実測: `dotnet run`(net10.0)と出力一致(`19`)、試験245件成功(既存の回帰試験に確認を追加)。制限: 式の中の `a.Legs++`(`x = a.Legs++`)、基底型の `List` の要素のフィールドは未対応。

**English**: `a.Legs++;` / `a.Legs--;` on a base-typed variable become `a.Set_Legs(a.Get_Legs() + 1);`. Verified against `dotnet run` (net10.0): `19`; 245 tests pass (extra check added to the existing regression test). Limits: `a.Legs++` inside an expression (`x = a.Legs++`) and fields of base-typed `List` elements are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の基底型の `List` 要素のフィールド、js2rust の `[...a, ...b]`、他の変換器の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: fields of base-typed list elements, js2rust `[...a, ...b]`, review of other converters.


## 2026-12-09 js2rust: 配列の展開(`[...a, 10, ...b]`)

**日本語**: `const c = [...a, 10, ...b];` のように、既知の数値配列の展開と数値の要素を混ぜた配列リテラルを、`Vec::new()` + `extend` / `push` に変換する。実測: RNode.js と出力一致(`16 4`)、試験246件成功(回帰試験1件追加)。制限: 数値だけ(文字列・入れ子・オブジェクトは対象外)、展開できるのは配列変数のみ(ジェネレーターは `[...g()]` の単独形だけ)。

**English**: Array literals that mix spreads of known numeric arrays with numeric elements (`const c = [...a, 10, ...b];`) become `Vec::new()` plus `extend` / `push`. Verified against RNode.js (`16 4`); 246 tests pass (one regression test added). Limits: numbers only (no strings, nesting or objects) and only array variables can be spread (generators only in the single `[...g()]` form).

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の基底型の `List` 要素のフィールド、他の変換器(rust2c・rust2f・vba)の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: fields of base-typed list elements and review of rust2c, rust2f and vba.


## 2026-12-09 cs2rust: 基底型の `List` の要素のフィールド(確認と回帰試験)

**日本語**: `List<Animal>` を `foreach (Animal z in zoo)` で回して `z.Legs` を読む書き方は、前の巡回のゲッター(`Get_Legs`)で既に変換できることを実測で確認した。`dotnet run`(net10.0)と出力一致(`A barks` / `B makes a sound` / `6`)。回帰試験を1件追加(試験247件)。制限: インデックスでの要素アクセス(`zoo[0].Legs`)は未確認。

**English**: Reading `z.Legs` in `foreach (Animal z in zoo)` over a `List<Animal>` already converts through the earlier getters (`Get_Legs`); verified against `dotnet run` (net10.0): `A barks` / `B makes a sound` / `6`. One regression test added (247 tests). Limit: index access (`zoo[0].Legs`) is unverified.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は C# の `zoo[0].Legs`、2RPoRea・2RFastAPI の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: C# `zoo[0].Legs` and review of 2RPoRea and 2RFastAPI.


## 2026-12-09 cs2rust: 基底型の List のインデックス参照(`zoo[0].Legs`)

**日本語**: `List<Animal>` の要素をインデックスで読む `zoo[1].Legs + zoo[0].Legs` を `zoo[(1) as usize].Get_Legs() + ...` に変換する(読み取りのみ)。実測: `dotnet run`(net10.0)と出力一致(`6` / `B makes a sound`)、試験247件成功(既存の回帰試験に確認を追加)。制限: `zoo[0].Legs = 5` のような代入・複合代入は未対応(読み取りだけ)。

**English**: Reading a field of a `List<Animal>` element by index (`zoo[1].Legs + zoo[0].Legs`) becomes `zoo[(1) as usize].Get_Legs() + ...` (read only). Verified against `dotnet run` (net10.0): `6` / `B makes a sound`; 247 tests pass (extra check added to the existing regression test). Limit: assignments and compound assignments such as `zoo[0].Legs = 5` are unsupported (reads only).

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は 2RPoRea・2RFastAPI の見直し、C# の `zoo[0].Legs = 5`。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: review 2RPoRea and 2RFastAPI, and C# `zoo[0].Legs = 5`.


## 2026-12-09 cs2rust: 基底型の List の要素への代入(`zoo[0].Legs = 5`)

**日本語**: `zoo[0].Legs = 10;` を `zoo[(0) as usize].Set_Legs(10);` に、`zoo[1].Legs += 5;`(`+= -= *= /= %=`)を `Get_` で読んだ値を一時変数に入れてから `Set_` する2文に変換する(Rust の借用の衝突を避けるため)。あわせて、`zoo[0].Set_Legs(..);` のような添字つきの呼び出し文を文として受けるようにした。実測: `dotnet run`(net10.0)と出力一致(`6` / `17` / `B makes a sound`)、試験247件成功(既存の回帰試験に確認を追加)。制限: `zoo[0].Legs++`、添字の中に `[]` を含む式は未対応。

**English**: `zoo[0].Legs = 10;` becomes `zoo[(0) as usize].Set_Legs(10);` and `zoo[1].Legs += 5;` (`+= -= *= /= %=`) becomes two statements that read through `Get_` into a temporary and then `Set_` (to avoid a Rust borrow conflict). Call statements with an index such as `zoo[0].Set_Legs(..);` are now accepted as statements. Verified against `dotnet run` (net10.0): `6` / `17` / `B makes a sound`; 247 tests pass (extra check added to the existing regression test). Limits: `zoo[0].Legs++` and index expressions that contain `[]` are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は 2RFastAPI の `validate()`・リレーション、C# の `zoo[0].Legs++`。2RFastAPI の試験は WSL の手順で。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: 2RFastAPI `validate()` and relations, C# `zoo[0].Legs++`; run 2RFastAPI tests with the WSL recipe.


## 2026-12-09 cs2rust: 基底型の List の要素の ++ / --(`zoo[0].Legs++`)

**日本語**: `zoo[0].Legs++;` / `zoo[1].Legs--;` を、`Get_` で読んだ値に1を足し引きして一時変数に入れ、`Set_` する2文に変換する。実測: `dotnet run`(net10.0)と出力一致(`6` / `18`)、試験247件成功(既存の回帰試験に確認を追加)。これで基底型の変数と `List` の要素のフィールドの読み・代入・複合代入・`++`/`--` がそろった。制限: 式の中の `x = zoo[0].Legs++` は未対応。

**English**: `zoo[0].Legs++;` / `zoo[1].Legs--;` become two statements that read through `Get_`, add or subtract 1 into a temporary and `Set_` it. Verified against `dotnet run` (net10.0): `6` / `18`; 247 tests pass (extra check added to the existing regression test). Reading, assignment, compound assignment and `++`/`--` of fields through base-typed variables and `List` elements are now all covered. Limit: `x = zoo[0].Legs++` inside an expression is unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は 2RFastAPI の `validate()`・リレーション(試験は WSL の手順で)、他の言語(Java・Kotlin など)の継承と基底型の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: 2RFastAPI `validate()` and relations (tests via the WSL recipe) and inheritance in other languages (Java, Kotlin).


## 2026-12-09 py2rust: `super().__init__` の展開・単引用符・注釈なしの str 引数

**日本語**: Python の `class Dog(Animal)` で `super().__init__(name, 4)` を、親の `__init__` の本体(引数を実引数で置き換えたもの)に展開して Dog のフィールドに含める。単引用符の文字列(`'Rex'`)を二重引用符にそろえる(コメント・三連引用符・二重引用符の中は触らない)。型注釈がなくても、`Dog('Rex')` のように文字列リテラルを渡している `__init__` の引数は str とみなし、`super().__init__` へそのまま渡す親の引数にも伝える。実測: `python` と出力一致(`Rex barks` / `4`)、試験248件成功(回帰試験1件追加)。制限: 文字列の変数だけを渡す呼び出し、`super().method()`(`__init__` 以外)、多重継承は未対応。

**English**: In Python `class Dog(Animal)`, `super().__init__(name, 4)` is inlined from the parent's `__init__` body (parameters replaced by the actual arguments) so Dog gets the fields. Single-quoted strings (`'Rex'`) are normalised to double quotes (comments, triple quotes and double-quoted text are untouched). Without type hints, `__init__` parameters that receive string literals at `Dog('Rex')` are treated as str, and this propagates to the parent parameters passed straight through `super().__init__`. Verified against `python`: `Rex barks` / `4`; 248 tests pass (one regression test added). Limits: calls that pass only string variables, `super().method()` other than `__init__`, and multiple inheritance are unsupported.

**再開メッセージ / Resume**: 前の続きです。PORTING.md 末尾を読み、次は py2rust の `super().method()`、フィールドの型(float・list)の推定、他言語の継承の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust `super().method()`, field type inference (float, list), inheritance in other languages.


## 2026-12-09 py2rust: `super().method()`(親のメソッドの呼び出し)

**日本語**: Python の `super().describe()` を、親の `describe` の写しを別名 `__sup_describe` で子に書き写し、`self.__sup_describe()` を呼ぶ形に変換する。`super().__init__('square', tag)` のように文字列リテラルを親へ直接渡す場合も、親の引数を str として扱う。実測: `python` と出力一致(`square scaled!` / `t1`)、試験249件成功(回帰試験1件追加)。制限: 親のメソッドが親のさらに親を `super()` で呼ぶ多段、フィールドが小数・リストの場合(クラスのフィールドの型は文字列と整数だけ)は未対応。

**English**: Python `super().describe()` is converted by copying the parent's `describe` into the child under the alias `__sup_describe` and calling `self.__sup_describe()`. String literals passed straight to the parent in `super().__init__('square', tag)` also make the parent parameter a str. Verified against `python`: `square scaled!` / `t1`; 249 tests pass (one regression test added). Limits: multi-level chains where the parent's method calls `super()` again, and fields that are floats or lists (class field types are string and integer only) are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust のクラスのフィールドの型(小数・リスト・bool)の推定。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust class field types (float, list, bool).


## 2026-12-09 py2rust: クラスの小数フィールド

**日本語**: 型注釈がなくても、`Square(3.0)` や `super().__init__('square', 1.5)` のように小数リテラルを渡している `__init__` の引数を f64 とみなし(`super()` を通した親の引数にも伝える)、それを入れるフィールド(`self.scale = scale`、`self.scale = 1.5`)を `f64` にする。メソッド内の `self.x` も小数として扱うので、`area` の戻り値も `f64` になる。実測: `python` と出力一致(`square scaled!` / `13.5`)、試験250件成功(回帰試験1件追加)。制限: 小数リテラルを渡さない(変数だけを渡す)呼び出し、フィールド名が別のクラスと重複して型が違う場合、リスト・bool のフィールドは未対応。

**English**: Without type hints, `__init__` parameters that receive float literals at `Square(3.0)` or `super().__init__('square', 1.5)` are treated as f64 (including parent parameters reached through `super()`), and the fields they initialise (`self.scale = scale`, `self.scale = 1.5`) become `f64`. `self.x` inside methods is treated as a float too, so `area` returns `f64`. Verified against `python`: `square scaled!` / `13.5`; 250 tests pass (one regression test added). Limits: calls that pass only variables instead of float literals, field names shared by classes with different types, and list or bool fields are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust のリスト・bool フィールド、他言語の継承の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust list and bool fields, inheritance in other languages.


## 2026-12-09 py2rust: クラスの bool フィールド

**日本語**: `self.on = False` / `True` で初期化するフィールドを `bool` にし、初期値を Rust の `false` / `true` で出す(以前は `i64` 型・`False` のままでビルドできなかった)。`self.on = not self.on` の反転や `if self.on:` もそのまま通る。実測: `python` と出力一致(`desk on` / `desk on` / `3`)、試験251件成功(回帰試験1件追加)。制限: bool を引数で受けるフィールド、リストのフィールドは未対応。

**English**: Fields initialised with `self.on = False` / `True` become `bool` with Rust `false` / `true` initial values (before, they were `i64` with a literal `False` and did not build). `self.on = not self.on` and `if self.on:` pass through. Verified against `python`: `desk on` / `desk on` / `3`; 251 tests pass (one regression test added). Limits: bool fields received as parameters and list fields are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust のリストのフィールド、bool の引数のフィールド、他言語の継承の見直し。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust list fields, bool parameter fields, inheritance in other languages.


## 2026-12-09 py2rust: クラスのリストフィールド

**日本語**: `self.items = []`(または `[1, 2]`)で初期化するフィールドを `Vec<i64>`(小数が入るなら `Vec<f64>`)にし、メソッド内の `self.items.append(x)` → `push`、`for v in self.items:` → `for &v in self.items.iter()`、`len(self.items)` → `(self.items.len() as i64)` に変換する。実測: `python` と出力一致(`7` / `2`)、試験252件成功(回帰試験1件追加)。制限: 文字列のリスト、リストを引数で受け取るフィールド、`self.items[i]` の代入、`self.items.pop()` などは未対応。

**English**: Fields initialised with `self.items = []` (or `[1, 2]`) become `Vec<i64>` (`Vec<f64>` when floats are involved), and inside methods `self.items.append(x)` becomes `push`, `for v in self.items:` becomes `for &v in self.items.iter()` and `len(self.items)` becomes `(self.items.len() as i64)`. Verified against `python`: `7` / `2`; 252 tests pass (one regression test added). Limits: lists of strings, list fields received as parameters, assignment to `self.items[i]` and `self.items.pop()` and similar are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust の `self.items[i]`・`pop`・文字列リスト、bool の引数のフィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust `self.items[i]`, `pop`, string lists and bool parameter fields.


## 2026-12-09 py2rust: リストフィールドの添字代入と pop

**日本語**: `self.cells[i] = v`(`+=` などの複合も)を `self.cells[(i) as usize] = v;` に、`self.cells.pop()` を `.pop().unwrap()` に変換する(リスト・リストの変数にも効く)。実測: `python` と出力一致(`5` / `7` / `5`)、試験253件成功(回帰試験1件追加)。制限: 空のリストの `pop()` は Python の例外ではなく Rust の panic になる、文字列のリスト・`pop(i)`・`insert` は未対応。

**English**: `self.cells[i] = v` (and compound forms such as `+=`) become `self.cells[(i) as usize] = v;` and `self.cells.pop()` becomes `.pop().unwrap()` (this also applies to plain list variables). Verified against `python`: `5` / `7` / `5`; 253 tests pass (one regression test added). Limits: `pop()` on an empty list is a Rust panic instead of a Python exception, and lists of strings, `pop(i)` and `insert` are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust の文字列リスト、`pop(i)`・`insert`、bool の引数のフィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust string lists, `pop(i)`, `insert` and bool parameter fields.


## 2026-12-09 py2rust: bool の引数から作るフィールド

**日本語**: `Lamp('desk', True)` や `super().__init__('x', False)` のように `True` / `False` を渡している `__init__` の引数を `bool` とみなし(`super()` を通した親の引数にも伝える)、`self.on = on` のフィールドと `new` の引数を `bool` にする。実測: `python` と出力一致(`desk on` / `desk off` / `hall off`)、試験254件成功(回帰試験1件追加)。制限: 変数だけを渡す呼び出し、比較の結果(`x > 3`)を渡す呼び出し、bool のリストは未対応。

**English**: `__init__` parameters that receive `True` / `False` at calls such as `Lamp('desk', True)` or `super().__init__('x', False)` are treated as `bool` (including parent parameters reached through `super()`), making the `self.on = on` field and the `new` parameter `bool`. Verified against `python`: `desk on` / `desk off` / `hall off`; 254 tests pass (one regression test added). Limits: calls that pass only variables, comparison results (`x > 3`) and lists of bools are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust の文字列リスト、`pop(i)`・`insert`。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust string lists, `pop(i)` and `insert`.


## 2026-12-09 py2rust: リストのメソッド(insert / remove / reverse / sort / pop(i))と `in`

**日本語**: 数値のリストの `xs.insert(i, v)`・`xs.remove(v)`・`xs.reverse()`・`xs.sort()`(小数は `partial_cmp`)・`xs.pop(i)`(→ `remove`)と、`9 in xs` / `9 not in xs`(→ `contains`。`print` では `True` / `False` と出す)を変換する。`self.items` のフィールドにも効く。実測: `python` と出力一致(`5` / `3` / `15` / `6` / `6` / `True`)、試験255件成功(回帰試験1件追加)。制限: `remove` の対象が無いときの `ValueError` は再現しない(何もしない)、`pop(i)` の範囲外は Rust の panic、文字列のリストは未対応。

**English**: For numeric lists, `xs.insert(i, v)`, `xs.remove(v)`, `xs.reverse()`, `xs.sort()` (`partial_cmp` for floats), `xs.pop(i)` (becomes `remove`) and `9 in xs` / `9 not in xs` (becomes `contains`; `print` shows `True` / `False`) are converted. They work on `self.items` fields too. Verified against `python`: `5` / `3` / `15` / `6` / `6` / `True`; 255 tests pass (one regression test added). Limits: the `ValueError` of `remove` on a missing value is not reproduced (it does nothing), an out-of-range `pop(i)` is a Rust panic, and lists of strings are unsupported.

**再開メッセージ / Resume**: 前の巡回の続きです。PORTING.md 末尾を読み、次は py2rust の文字列リスト(`Vec<String>` のメソッド)、辞書のフィールド。実測してから完了、秘密なし、新RESTなし、日本語のみ。 / Continuing: py2rust string lists (`Vec<String>` methods) and dict fields.


## 2026-12-09 py2rust: 文字列リストの `'b' in names`(途中) / string-list membership (partial)
**日本語**: 文字列リテラルの `in` をリストの `contains(&"b".to_string())` に変換する正規表現を追加(試験255件成功)。**未完**: `print('b' in names)` の出力、`names.insert(0, 'z')` の `.to_string()`、`', '.join(names)` を含む `print` はまだビルドできない(`F:\_work_fresh\pytest2\i.py`)。
**English**: Added a rule turning a string-literal `in` into `contains(&"b".to_string())` for lists (255 tests pass). **Unfinished**: `print('b' in names)`, `.to_string()` for `names.insert(0, 'z')` and a `print` with `', '.join(names)` still fail to build (`F:\_work_fresh\pytest2\i.py`).

## 2026-12-10 fs2rust・vcpp2rust・net-run(C#/F#/VC++ → Rust と元の実行) / fs2rust, vcpp2rust, net-run
**日本語**: `pl2pl fs2rust`(単純な F#: `let` 関数・`let mutable`・`<-`・`for i in a .. b do`・`while .. do`・`if/elif/else`・`printfn`/`printf`・`[<EntryPoint>]`、インデントでブロック判定。型のない引数は i32、判別共用体・match・`|>` は TODO)と `pl2pl vcpp2rust`(VC++ 固有の `stdafx.h`/`pch.h`・`_tmain`/`wmain`・`_T("..")`・`printf_s`/`_tprintf` を標準 C++ に直して c2rust へ。ワイド文字・TCHAR は TODO)を追加。C# は既存の `cs2rust`。`pl2pl net-run <file>` は元を実行する橋渡し: C# は `dotnet run --file`(.NET 10)、F# は作業フォルダーに最小の `.fsproj` を作って `dotnet run`、VC++ は互換ヘッダー(`stdafx.h`・`tchar.h`)を置いて g++ でビルド・実行。`pl2pl web` は `.cs`・`.fs`・VC++ 風の `.cpp` を見つけると、変換(cs2rust/fs2rust/vcpp2rust)と `net-run` の仕事を組む。見本 `tests/samples/net/`(hello.cs・hello.fs・hello_vc.cpp)と通し試験 `tests/net_e2e.rs`。**実測**: Windows で dotnet SDK 10.0.301 の C#・F# の出力と変換後 Rust の出力が一致(改行コードを除く)。WSL Ubuntu-24.04 で VC++ を g++ と rustc で比べて一致(下の結果を参照)。WSL には dotnet が無く(導入は所有者の許可が要る)、WSL での C#/F# 比較は**未確認**(飛ばす)。
**English**: Added `pl2pl fs2rust` (simple F#: `let` functions, `let mutable`, `<-`, `for i in a .. b do`, `while .. do`, `if/elif/else`, `printfn`/`printf`, `[<EntryPoint>]`; blocks by indentation; untyped parameters are i32; unions, match and `|>` stay TODO) and `pl2pl vcpp2rust` (rewrites VC++-specific `stdafx.h`/`pch.h`, `_tmain`/`wmain`, `_T("..")`, `printf_s`/`_tprintf` into standard C++ and hands it to c2rust; wide chars/TCHAR stay TODO). C# uses the existing `cs2rust`. `pl2pl net-run <file>` runs the original: C# via `dotnet run --file` (.NET 10), F# via a minimal `.fsproj` in a work folder and `dotnet run`, VC++ via g++ with shim headers (`stdafx.h`, `tchar.h`). `pl2pl web` now plans conversion plus `net-run` jobs when it finds `.cs`, `.fs` or VC++-style `.cpp`. Samples in `tests/samples/net/`, end-to-end test `tests/net_e2e.rs`. **Measured**: on Windows with dotnet SDK 10.0.301 the C# and F# output equals the converted Rust output (line endings aside); in WSL Ubuntu-24.04 VC++ via g++ equals rustc output. WSL has no dotnet (installing needs the owner's permission), so the C#/F# comparison in WSL is **unverified** (skipped).

- **2026-12-10 fs2rust: パイプ `|>` / pipe**: `x |> f a` を `f(a, x)` に変換(括弧の外の `|>` を左から順に、括弧の中も可)。見本 `tests/samples/net/pipe.fs` が Windows の dotnet 10 と出力一致、Windows の `cargo test` 全件成功。未対応: match・判別共用体・レコード・リスト。*`x |> f a` becomes `f(a, x)`; `pipe.fs` matches dotnet 10 on Windows; Windows `cargo test` passes. Not yet: match, unions, records, lists.*

- **2026-12-10 fs2rust: match・unit 関数 / match and unit functions**: 1行の腕の `match x with | 0 -> 文 | 1 | 2 -> 文 | x when 条件 -> 文 | _ -> 文` を Rust の `match` に変換。値を返さない関数(最後が文)は戻り値の型を付けない。見本 `tests/samples/net/match.fs` が Windows の dotnet 10 と出力一致、Windows の `cargo test` 全件成功、WSL の単体 258 件と net_e2e 成功(WSL は dotnet が無く C#/F# 比較は未確認、VC++ は g++ と一致)。未対応: 複数行の腕・値を返す match・判別共用体・レコード・リスト。*Single-line-arm `match` (literals, `|` alternatives, `when` guards, `_`) becomes Rust `match`; functions ending in a statement get no return type. `match.fs` matches dotnet 10 on Windows; Windows `cargo test` passes; in WSL 258 unit tests and net_e2e pass (C#/F# skipped there, VC++ matches g++). Not yet: multi-line arms, match as a value, unions, records, lists.*

- **2026-12-10 vcpp2rust: ワイド文字・TCHAR / wide strings and TCHAR**: 中身が ASCII の `L"..."` を普通の文字列に、`_TCHAR`/`TCHAR`/`wchar_t` を char に、`wcout`・`wcslen`/`_tcslen`・`wcscmp`/`_tcscmp` を通常版に直して c2rust へ渡す(ASCII 以外のワイド文字列は UTF-16 と UTF-8 の違いがあるため TODO として報告)。見本 `tests/samples/net/wide_vc.cpp` が WSL の g++ と出力一致。**注意**: Linux の glibc では同じ stdout に printf と wprintf を混ぜると後から来た側が出力されない(VC++ は混ぜられる)ため、見本はワイド出力だけで書いた。Windows・WSL とも `cargo test` 全件成功(WSL の C#/F# は dotnet が無く未確認)。*ASCII-only `L"..."`, `_TCHAR`/`TCHAR`/`wchar_t`, `wcout`, `wcslen`/`_tcslen`, `wcscmp`/`_tcscmp` are narrowed before c2rust (non-ASCII wide strings are reported as TODO). `wide_vc.cpp` matches g++ in WSL. Note: glibc drops output when printf and wprintf are mixed on one stdout (VC++ allows it), so the sample uses wide output only. `cargo test` passes on Windows and WSL (C#/F# in WSL unverified, no dotnet).*

- **2026-12-10 fs2rust: リスト / lists**: `[1; 2; 3]` を `vec![..]` に、`for x in xs do` を走査に、`List.sum`・`List.length`・`List.max`・`List.min` を Rust の反復子に変換。見本 `tests/samples/net/list.fs` が Windows の dotnet 10 と出力一致、Windows の `cargo test` 全件成功。未対応: List.map/filter など高階関数、判別共用体・レコード。*`[1; 2; 3]` becomes `vec![..]`, `for x in xs do` iterates, and `List.sum/length/max/min` map to iterators. `list.fs` matches dotnet 10 on Windows; Windows `cargo test` passes. Not yet: List.map/filter, unions, records.*

- **2026-12-10 WSL でも C#/F# の出力一致 / C#/F# verified in WSL**: 所有者の許可を得て、WSL Ubuntu-24.04 に Microsoft 公式の `dotnet-install.sh`(https://dot.net/v1/dotnet-install.sh 、`--channel 10.0 --install-dir $HOME/.dotnet`、sudo なし・システムには入れない)で .NET SDK 10.0.405 を導入。`PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet` で `cargo test --test net_e2e` を実行し、C#(hello.cs)・F#(hello.fs・pipe.fs・match.fs・list.fs)・VC++(hello_vc.cpp・wide_vc.cpp)の全見本が元と変換後で出力一致(「未確認」の表示なし)。これまで「WSL の C#/F# は未確認」としていた点は解消。*With the owner's permission, .NET SDK 10.0.405 was installed in WSL Ubuntu-24.04 via the official `dotnet-install.sh` (`--channel 10.0 --install-dir $HOME/.dotnet`, no sudo, nothing system-wide). With `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`, `cargo test --test net_e2e` passes: every C#, F# and VC++ sample matches between original and converted output. The earlier "C#/F# unverified in WSL" is resolved.*

- **2026-12-10 fs2rust: レコード / records**: 1行の `type P = { X: int; Y: int }` を `#[derive(Clone, Copy, Debug, PartialEq)] struct`(文字列の欄があれば Copy なし)に、`{ X = 1; Y = 2 }` を `P { X: 1, Y: 2 }` に、更新式 `{ p with X = 3 }` を `P { X: 3, ..p.clone() }` に、等価 `a = { .. }` を `==` に変換。レコード型の引数・戻り値にも対応。見本 `tests/samples/net/record.fs` が Windows と WSL(.NET SDK 10)の dotnet と出力一致、両方で `cargo test` 成功。未対応: 複数行の type・入れ子の更新(F# 7 の `A.B = 1`)・`%A` 表示。*One-line records become derived structs, record literals and `{ p with X = 3 }` map to struct literals and `..p.clone()`, structural `=` becomes `==`. `record.fs` matches dotnet on Windows and WSL; `cargo test` passes on both. Not yet: multi-line types, nested update (F# 7 `A.B = 1`), `%A`.*

- **2026-12-10 fs2rust: 判別共用体 / discriminated unions**: 複数行の `type S = | A of int | B of int * int | C` を `enum`(数値だけなら Copy つき、`use S::*`)に、`A 2`・`B (3, 4)` を構築に、腕 `| A r ->`・`| B (w, h) when w = h ->` をパターンに、値を返す `match` を戻り値に変換。型のない引数は本体の `match x with` の腕から共用体の型を推定。見本 `tests/samples/net/union.fs` が Windows と WSL の dotnet と出力一致(total=49)、両方で `cargo test` 成功。**注意**: F# は網羅していない match を警告で通すが、Rust はエラーになる。未対応: 名前つきの値・入れ子のパターン・ジェネリックな共用体(Option など)。*Multi-line unions become enums (Copy when numeric, `use S::*`); constructors, case patterns with guards and value-returning `match` are converted; an untyped parameter gets the union type from its `match` arms. `union.fs` matches dotnet on Windows and WSL; `cargo test` passes on both. Note: F# only warns on incomplete matches, Rust rejects them. Not yet: named fields, nested patterns, generic unions.*

- **2026-12-10 fs2rust: List.map・List.filter・ラムダ / List.map, List.filter, lambdas**: `List.map f xs`・`List.map (fun x -> 式) xs`・`xs |> List.filter (fun x -> 条件)` を Rust の `iter().map(..).collect()`・`iter().copied().filter(..).collect()` に変換。見本 `tests/samples/net/listfn.fs` が Windows と WSL の dotnet と出力一致、両方で `cargo test` 成功。未対応: List.fold・List.iter・入れ子のラムダ・2引数のラムダ。*`List.map`/`List.filter` with function names or `fun` lambdas (also via `|>`) become iterator chains. `listfn.fs` matches dotnet on Windows and WSL; `cargo test` passes on both. Not yet: List.fold/iter, nested or two-argument lambdas.*

- **2026-12-11 fs2rust: List.fold・List.iter / List.fold and List.iter**: `List.fold (fun acc x -> 式) 初期値 xs` を `xs.iter().fold(初期値, |acc, &x| 式)` に、`List.iter (fun x -> printfn ..) xs` を `for_each` に変換。ラムダ本体の `printfn` も対応。`|>` の分割で文字列の中の `|>` を無視するようにし、文字列を含む連鎖(`xs |> List.map .. |> List.iter (fun x -> printfn "..")`)も通るよう修正。見本 `tests/samples/net/fold.fs` が Windows と WSL の dotnet と出力一致、両方で `cargo test` 成功。**メモ**: Windows で rustc が増分ビルドの途中で異常終了(0xc0000409)したため `CARGO_INCREMENTAL=0` で再実行して成功。*`List.fold` and `List.iter` (with `printfn` in lambdas) are converted; pipe splitting now skips string literals so chains with strings work. `fold.fs` matches dotnet on Windows and WSL; `cargo test` passes on both. Note: rustc crashed (0xc0000409) during an incremental build on Windows; rerunning with `CARGO_INCREMENTAL=0` passed.*

- **2026-12-11 fs2rust: Option**: `Some 式`・`None` を Rust の `Option` に、腕 `| Some v when 条件 ->`・`| None ->` をパターンに変換。本体が Some/None を返す関数の戻り値、本体で Some/None を match する引数を `Option<i32>` と推定。見本 `tests/samples/net/option.fs` が Windows と WSL の dotnet と出力一致、両方で `cargo test` 成功。未対応: `Option.map`・`Option.defaultValue`・`ValueOption`・整数以外の中身。*`Some`/`None` construction and patterns (with guards) map to Rust `Option`; return and parameter types are inferred as `Option<i32>`. `option.fs` matches dotnet on Windows and WSL; `cargo test` passes on both. Not yet: Option.map/defaultValue, ValueOption, non-int payloads.*

- **2026-12-11 fs2rust: Option.map・Option.defaultValue・List.foldBack**: `Option.map (fun v -> 式) o` を `o.map(|v| 式)`、`Option.defaultValue d o` を `o.unwrap_or(d)`(`|>` 経由、負の数 `-1` も可)、`List.foldBack (fun x acc -> 式) xs 初期値` を `xs.iter().rev().fold(初期値, |acc, &x| 式)` に変換(F# の foldBack は右から畳むため `.rev()`。Microsoft Learn の List.foldBack の定義どおり)。見本 `optmap.fs` が Windows・WSL の dotnet と一致(foldBack=321 fold=123)。メモ: Windows の net_e2e が一度だけ失敗し、再実行で成功(原因未特定、dotnet の初回起動の時間切れと推定・未確認)。*`Option.map`, `Option.defaultValue` (also via pipes and with negative literals) and `List.foldBack` (right fold, so `.rev()`) are converted. `optmap.fs` matches dotnet on Windows and WSL. Note: net_e2e failed once on Windows and passed on rerun (cause not identified; possibly a first-run dotnet timeout, unverified).*

- **2026-12-11 fs2rust: 複数行の腕・入れ子の更新式 / vcpp2rust: 日本語のワイド文字列**: (1) `| パターン ->` の後ろが空で、本体が次の行から字下げされている腕を `パターン => { ... }` に変換(`when` つきも)。見本 `arms.fs`。(2) F# 8 の入れ子の更新 `{ s with At.X = 5; Hp = 7 }` を `Ship { Hp: 7, At: Pos { X: 5, ..s.At.clone() }, ..s.clone() }` に変換。あわせて、レコードの欄の型が別のレコードのとき i32 になっていた不具合、`{ ... }` の中の `;` で入れ子のリテラルが割れて無限再帰していた不具合、`string` 欄への文字列リテラルに `.to_string()` が付かない不具合を直した。見本 `nested.fs`。**注意**: F# では欄名と型名が同じ(`Pos: Pos`)だと `Pos.X` が型修飾と解釈されてビルドできない(dotnet で実測)。(3) VC++ の ASCII 以外のワイド文字列(`L"こんにちは"`)を UTF-8 の文字列にし、`%ls` を `%s` に、`setlocale`/`_setmode` の行を削除(Rust は常に UTF-8 で出すため)。c2rust のバイト文字列 `b"..."` が日本語を受け付けない問題は、ASCII 以外を `\xNN` にして解決。長さ(`wcslen`)や添字を使う行は UTF-16 と UTF-8 で数が違うため TODO として報告する。見本 `wide_jp_vc.cpp`(g++ 側は `setlocale(LC_ALL, "C.UTF-8")`)。**実測**: Windows(dotnet 10.0.301、g++ 無しで VC++ は未確認)と WSL(dotnet 10.0.405・g++)で net_e2e 成功、WSL の c2rust_e2e も成功、Windows の cargo test 全件成功。**未確認**: 本物の MSVC で `"C.UTF-8"` ロケールが使えるか(MSVC は `".UTF8"` が一般的)。*(1) Multi-line match arms (`| pat ->` with an indented body, guards too) become `pat => { ... }` (`arms.fs`). (2) F# 8 nested copy-and-update `{ s with At.X = 5; Hp = 7 }` becomes a nested struct update; fixed record fields of record type becoming i32, nested literals split at inner `;` (infinite recursion), and missing `.to_string()` for string fields (`nested.fs`). Note: in F# a field named like its type (`Pos: Pos`) makes `Pos.X` a type qualifier and fails to build (measured). (3) Non-ASCII VC++ wide strings become UTF-8, `%ls` becomes `%s`, and `setlocale`/`_setmode` lines are dropped; c2rust byte literals now escape non-ASCII as `\xNN`; lines using `wcslen` or indexing on such strings are reported as TODO (`wide_jp_vc.cpp`). Measured: net_e2e passes on Windows (VC++ skipped, no g++) and WSL; WSL c2rust_e2e and Windows cargo test pass. Unverified: whether real MSVC accepts the `"C.UTF-8"` locale (`".UTF8"` is the usual MSVC form).*

- **2026-12-11 fs2rust: Option.bind・Option.iter・複数行のラムダ / vcpp2rust: wcslen を UTF-16 で数える**: (1) `Option.bind (fun v -> 式) o` を `o.and_then(|v| 式)`、`Option.iter (fun v -> 文) o` を `if let Some(v) = o { 文; }` に変換(`|>` の連鎖も)。見本 `optbind.fs`。(2) 括弧が閉じないまま続く行(複数行のラムダ)を1行にまとめ、本体の `let` の行は F# と同じ意味の `let ... in` としてつなぎ、`{ let y = ..; 式 }` に変換。`List.fold`・`List.foldBack` で確認(見本 `foldml.fs`、foldBack=753)。(3) VC++ の `wcslen`/`_tcslen` は UTF-8 にする前に UTF-16 の単位数を確定させる: 直書きの `wcslen(L"..")` と、一度だけ文字列で初期化されて書き換えられない変数。あわせて `char* name` を c2rust が読める `char *name` にそろえた。見本 `wlen_vc.cpp`。**実測で分かった違い**: Linux の g++ は wchar_t が UTF-32 なので BMP 外の文字(𝄞)の `wcslen` は 1、VC++(Windows)は UTF-16 で 2。変換は VC++ の値に合わせ(単体テストで確認)、g++ と比べる見本は BMP 内の文字だけにした。Windows・WSL で cargo test・net_e2e、WSL の c2rust_e2e が成功。**未対応**: 書き換えられる変数・関数の引数として渡された文字列の `wcslen`(TODO で報告)。*(1) `Option.bind` becomes `and_then`, `Option.iter` becomes `if let Some`. (2) Lines with unclosed parentheses (multi-line lambdas) are joined; `let` lines in the body become `let ... in`, emitted as a Rust block. (3) `wcslen` is fixed to UTF-16 units before converting to UTF-8, for literals and never-reassigned variables; `char* name` is normalized to `char *name`. Measured: Linux g++ uses UTF-32 wchar_t, so a non-BMP character counts 1 there but 2 on VC++; the conversion follows VC++ (unit test), and the g++ comparison sample uses BMP characters only. All tests pass on Windows and WSL. Not yet: `wcslen` on reassigned variables or parameters (reported as TODO).*

- **2026-12-11 fs2rust: 判別共用体を返す関数・1行の if 式・文字列関数 / vcpp2rust: wstring・wcout の日本語**: (1) 本体の値が判別共用体の場合(`then Rect (..)`・`else Circle n`)の関数は戻り値をその共用体型と推定。`if 条件 then 値` の次の行が `else 値` なら1行の if 式にまとめ、Rust の `if c { a } else { b }` にして値を返す。(2) `String.length`(.NET と同じ UTF-16 の単位数)・`String.replicate`・`.ToUpper()`・`.ToLower()`・`.Trim()`・`.Length`・`.Contains`・`.StartsWith`・`.Substring(a, n)`(文字単位)を変換。見本 `unionret.fs`。(3) VC++ の `std::locale::global(..)`・`.imbue(..)` の行を削除し、読むだけの `std::wstring s = L"..";` は宣言を消して使う所へ文字列を置き、`s.size()`/`s.length()` を UTF-16 の単位数にする。見本 `wstring_vc.cpp`(`日本語 3`)。Windows・WSL で cargo test と net_e2e が成功(VC++ の比較は WSL の g++ のみ)。**未対応**: 書き換える wstring(`+=`・`append` など)、BMP 外の文字の `Substring`(.NET は UTF-16 単位、変換は文字単位で違う)。*(1) Functions whose value is a union case get the union as return type; `if .. then a` followed by `else b` becomes a Rust if expression. (2) String.length (UTF-16 units like .NET), String.replicate, ToUpper/ToLower/Trim/Length/Contains/StartsWith/Substring are converted (`unionret.fs`). (3) VC++ locale setup lines are dropped; read-only `std::wstring` is inlined as its literal and `size()`/`length()` become UTF-16 counts (`wstring_vc.cpp`). Tests pass on Windows and WSL (VC++ compared with g++ in WSL only). Not yet: mutated wstring, Substring over non-BMP characters (.NET counts UTF-16 units, the conversion counts chars).*

- **2026-12-11 fs2rust: String.concat・Split / vcpp2rust: wstring の += / cs2rust: LINQ の並べ替え・Take・ToList・First**: (1) F# の `String.concat "区切り" xs` を `xs.join(..)`、`s.Split(',')` を `split(..).collect::<Vec<&str>>()`、`Array.length`・`List.length` を `len()` に。見本 `strsplit.fs`。(2) VC++ の `std::wstring` で、`s += L".."` だけで書き換え、使う行がすべて宣言と同じ深さ(分岐・繰り返しの外)なら、上から順に今の値を文字列として置き、`size()`/`length()` も UTF-16 の数にする。分岐・繰り返しの中の変更などは TODO で報告。見本 `wstring_vc.cpp`(`東京都タワー 6`)。(3) C# の LINQ に `OrderBy`・`OrderByDescending`(安定な並べ替え、LINQ と同じく同じ値の順序を保つ)・`Take`・`Skip`・`ToList`・`ToArray`・`First`(該当なしは C# は例外、Rust は停止)と、`List<int> x = ...ToList();` の宣言、`string.Join` を追加。見本 `linq.cs`。Windows・WSL で cargo test と net_e2e が成功。**未対応**: int 以外の要素の LINQ、`ThenBy`・`GroupBy`・`Distinct`、分岐の中で書き換える wstring。*(1) F# String.concat, Split and Array/List.length (`strsplit.fs`). (2) VC++ `std::wstring` modified only by `+= L".."` at the declaration depth is folded line by line, with UTF-16 `size()`; other mutations are reported as TODO (`wstring_vc.cpp`). (3) C# LINQ gains stable OrderBy/OrderByDescending, Take, Skip, ToList, ToArray, First, list declarations from LINQ, and string.Join (`linq.cs`). Tests pass on Windows and WSL. Not yet: non-int LINQ elements, ThenBy/GroupBy/Distinct, wstring mutated inside branches.*

- **2026-12-11 fs2rust: List.sortBy・List.distinct など / cs2rust: LINQ の Distinct・ThenBy**: (1) F# の `List.sortBy`・`List.sortByDescending`(安定)・`List.sort`・`List.distinct`(最初に出た順を保つ)・`List.rev` を変換。見本 `sortby.fs`(`3 3 1 5 8 8 2` など、dotnet と一致)。(2) C# の LINQ に `Distinct`(最初に出た順)と `ThenBy`・`ThenByDescending` を追加。`OrderBy`〜`ThenBy` のキーをためて、次の別の呼び出しの前に `sort_by(..then_with..)` で1回だけ安定に並べ替える。見本 `linq.cs` に追加(`9 7 7 4 4 1 2 2`・`dsum=20`)。Windows・WSL で cargo test・net_e2e が成功。**未対応**: 文字列など int 以外の要素の LINQ(要素型が i32 前提のまま)、`GroupBy`。*(1) F# List.sortBy/sortByDescending (stable), sort, distinct (first-occurrence order) and rev (`sortby.fs`). (2) C# LINQ Distinct and ThenBy/ThenByDescending: keys from OrderBy..ThenBy are collected and applied once with a stable `sort_by(..then_with..)` (`linq.cs`). Tests pass on Windows and WSL. Not yet: LINQ over non-int elements (still assumes i32), GroupBy.*

- **2026-12-11 cs2rust: LINQ の要素型を宣言から決める・GroupBy**: (1) LINQ の要素型を変数の宣言(`double[] ds`・`List<string> xs` など)から決める(従来は常に i32)。並べ替えは小数も比べられるよう `partial_cmp`、キーは閉包ではなくブロックで求める(`&str` を返す閉包は寿命の推論が通らないため)。`Distinct` は Hash の無い f64 でも動くよう、出た値の Vec で判定(最初に出た順)。`List<string> x = ...ToList();` の宣言も受け付ける。(2) `foreach (var g in xs.GroupBy(x => キー))` を、キーが最初に出た順の `(キー, 要素の Vec)` の列にし、`g.Key`・`g.Count()`・`g.Sum()`・`g.Max()`・`g.Min()` を変換。見本 `linqty.cs`(`key=1 n=2 sum=11 max=7` など、dotnet と一致)。Windows・WSL で cargo test・net_e2e が成功。**未対応**: NaN を含む小数の並べ替え(C# と順序が違う可能性)、foreach 以外の場所の GroupBy、グループ内の LINQ(`g.Where(..)` など)。*(1) LINQ element types now come from declarations (double[], List<string>, ...); sorting uses `partial_cmp` with block-computed keys; Distinct uses a Vec of seen values (works for f64); `List<string>` targets are accepted. (2) `foreach (var g in xs.GroupBy(..))` becomes first-occurrence-ordered (key, Vec) groups with g.Key/Count/Sum/Max/Min (`linqty.cs`, matches dotnet). Tests pass on Windows and WSL. Not yet: NaN ordering, GroupBy outside foreach, LINQ inside a group.*

- **2026-12-11 py2rust: 文字列リストの残り / string lists completed**: 前回「途中」だった `print('b' in names)`・`names.insert(0, 'z')`・`names.remove('a')`・`', '.join(names)` を含む見本が Rust でビルドでき、Windows の python と出力が一致。`cargo test` 全件成功(Windows)。未対応: 文字列リストの `pop(i)` の戻り値を使う形などは未確認。*The previously unfinished string-list sample (`'b' in names` in print, insert, remove, join) now builds as Rust and matches python on Windows; `cargo test` passes. Unverified: forms such as using the value of `pop(i)` on string lists.*
- **2026-12-11 cs2rust: LINQ の並べ替えで NaN を最小に**: `OrderBy`・`ThenBy` 等の小数キーで NaN があると停止(unwrap)していたのを、C# の `Double.CompareTo` と同じく NaN を全ての値より小さいとして並べるようにした(降順では最後)。`double.NaN` は `f64::NAN` に変換。見本 `linqty.cs` に `{3, NaN, -1, 2, NaN}` を加え、昇順 `NaN,NaN,-1,2,3`・降順 `3,2,-1,NaN,NaN` が dotnet と一致。出典: https://learn.microsoft.com/dotnet/api/system.double.compareto (NaN は他のどの値よりも小さい)。採用: partial_cmp が None のときだけ NaN 判定で補う(Rust の total_cmp は -0.0<0.0 や NaN の符号で C# と順が変わるので不採用)。Windows・WSL で cargo test・net_e2e 成功。*LINQ float sorting no longer panics on NaN: NaN sorts smallest like C# Double.CompareTo (last when descending); `double.NaN` → `f64::NAN`; linqty.cs matches dotnet. total_cmp rejected (differs from C# for -0.0 and NaN sign). Tests pass on Windows and WSL.*


## 2026-12-12 追記: Mojo から Reaxt のページ(rporea_page) / Reaxt SSR pages from Mojo

**日本語**
- RMojo の試験を最新の `origin/main`(別の作業コピー)で再実行: Rust 16件成功、変換器 `test_py2mojo.py` は WSL で13件(1件は飛ばし)成功。F:\RMojo 本体は別セッションが編集中のため触っていません。
- RPoRea の C ABI に `rporea_page(builder, path, tree_json)` を追加。Mojo・Python・C から、Reaxt のサーバー側描画のページを登録できる。木は文字列=テキスト、`["tag",{属性},子…]`=要素。テキストと属性値はエスケープされ、`on*` 属性と不正な名前は出力しない。JSON は RJSON の軽量版(serde_json 不使用、1MiB・深さ64・重複キー拒否)。不正な入力は `RPOREA_E_ARG`(-5)。
- 実測(WSL Ubuntu-24.04、Mojo 1.2.0): `rporea-ffi` の Rust 試験3件成功。Mojo の `test_page.mojo`(`<Mojo>` が `&lt;Mojo&gt;` で返り200)、`test_rporea.mojo`、`test_callback.mojo` すべて ALL OK。
- 未了: RMojo(Python 構文)から `rporea_page` を呼ぶ見本、状態を持つ部品、COBOL・C・C#・F#・Perl・PHP・Ruby などとの相互変換の拡充(各変換器の PORTING.md の「次」を参照)。

**English**
- Re-ran RMojo's tests on a fresh copy of `origin/main`: 16 Rust tests pass and the converter's `test_py2mojo.py` passes 13 tests on WSL (1 skipped). F:\RMojo itself is being edited by another session and was not touched.
- RPoRea's C ABI gained `rporea_page(builder, path, tree_json)`: Mojo, Python and C can register Reaxt server-side-rendered pages. A tree is a string (text) or `["tag",{attrs},children…]` (element). Text and attribute values are escaped; `on*` attributes and invalid names are not emitted. JSON is read with RJSON's light parser (no serde_json; 1 MiB, depth 64, duplicate keys rejected). Bad input returns `RPOREA_E_ARG` (-5).
- Measured (WSL Ubuntu-24.04, Mojo 1.2.0): 3 Rust tests of `rporea-ffi` pass; Mojo `test_page.mojo` (`<Mojo>` comes back as `&lt;Mojo&gt;`, 200), `test_rporea.mojo` and `test_callback.mojo` all print ALL OK.
- Open: a sample calling `rporea_page` from RMojo (Python syntax), stateful components, and wider conversions among COBOL, C, C#, F#, Perl, PHP, Ruby and others (see the "next" items in each converter's PORTING.md).

**引っ越し可能な再開メッセージ / Portable resume message**
- 日本語: 前の続きです。`F:\runo\PORTING.md` 末尾「Mojo から Reaxt のページ」を読み、RMojo から `rporea_page` を呼ぶ見本と、各変換器(RMojo・pl2pl・2RPoRea・2RFastAPI・RKintone)の「次」を確認なしで進めてください。F:\RMojo は別セッションが編集中なので、`git status` が汚れていれば触らず別の作業コピーで。実測してから完了、秘密は書かない、新RESTなし、返答は日本語のみ。
- English: Continuing. Read "Reaxt SSR pages from Mojo" at the end of `F:\runo\PORTING.md`; do a sample calling `rporea_page` from RMojo and the "next" items of each converter without asking. F:\RMojo may be edited by another session: if `git status` is dirty, use a separate working copy. Verify before done, no secrets, no new REST, reply in Japanese.

## 2026-12-13 「5時間の上限に達しました」がすぐ出る原因と対処 / Why the 5-hour limit was hit almost instantly
**日本語**: 原因は `CLAUDE.md`(1,147,700 バイト)。実測で「Memory files」が約 459,000 トークンになり、200,000 の文脈窓を超えた内容が毎回の要求に載っていた。`/autocompact` では減らない。対処: 全文を `docs/history/CLAUDE-archive-2026-12-13.md` に保存し、`CLAUDE.md` は今も有効な決まりだけの約 24KB にした。圧縮(`/compact`)後の同じセッションで実測すると「Memory files」は 12,204 トークンに下がった。作業記録は今後 `CLAUDE.md` に足さない。
**English**: The cause was `CLAUDE.md` (1,147,700 bytes). Measured "Memory files" were about 459,000 tokens, more than the 200,000 context window, and were sent with every request; `/autocompact` cannot reduce them. Fix: the full text is kept in `docs/history/CLAUDE-archive-2026-12-13.md`, and `CLAUDE.md` now holds only rules still in force (about 24 KB). Measured after `/compact` in the same session: "Memory files" fell to 12,204 tokens. Do not append work logs to `CLAUDE.md` again.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで pl2pl の続きを進める。大きな文書は全文を読まない。実測してから完了、秘密を書かない、新しい REST なし、`.tmp-*` は add しない、日本語で返答。/ Read the end of `F:\pl2pl\PORTING.md` and continue pl2pl; never read the large documents whole; verify before "done", no secrets, no new REST, reply in Japanese.

## 2026-12-13 py2rust: 数値リストの `pop` を確認 / Numeric list `pop` checked
**日本語**: 前回未確認だった、宣言済みの変数へ数値リストの `pop(0)`・`pop()` を代入する形を実測。python と変換後の Rust(rustc)の出力はともに `11`・`0` で一致し、修正は不要。型が違う値を入れ直す場合(文字列変数へ数値の pop など)は未確認。
**English**: Checked the previously unverified case: assigning numeric-list `pop(0)`/`pop()` to an already declared variable. python and the converted Rust (rustc) both print `11` and `0`; no fix needed. Reassigning a value of a different type is still unverified.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 型が変わる代入を報告 / Report type-changing assignment
**日本語**: 文字列の変数へ数値(または数値リストの `pop`)を代入すると、レポート0件のままビルドできない Rust を出していた。`TODO(py2rust)` を残してレポートに載せるようにした。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 数値の変数へ文字列を代入する向き、関数呼び出しの戻り値で型が変わる形。
**English**: Assigning a number (or a numeric-list `pop`) to a string variable emitted non-compiling Rust with 0 report items. It now leaves `TODO(py2rust)` and reports it. Verified: 1 report item on the sample; all `cargo test` pass. Unverified: string into a numeric variable, and type changes via function return values.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 数値変数への文字列代入も報告 / Also report string into numeric variable
**日本語**: 数値の変数へ文字列リテラルを代入する向きも `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 関数の戻り値や文字列式で型が変わる形。
**English**: Assigning a string literal to a numeric variable now also leaves `TODO(py2rust)` and is reported. Verified: 1 report item on the sample; all `cargo test` pass. Unverified: type changes via return values or string expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列を返す関数の代入も報告 / Also report string-returning calls
**日本語**: 数値の変数へ、文字列を返す関数の戻り値を代入する形も `TODO(py2rust)` にしてレポートに載せる(以前はレポート0件でビルド不可)。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 文字列の変数へ数値を返す関数を代入する向き、文字列式で型が変わる形。
**English**: Assigning a string-returning function result to a numeric variable now leaves `TODO(py2rust)` and is reported (before: 0 items, would not compile). Verified: 1 report item on the sample; all `cargo test` pass. Unverified: number-returning calls into string variables, and string expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 数値を返す関数を文字列変数へ代入する形も報告 / Number-returning calls into string variables
**日本語**: この向きも `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 文字列式やメソッド呼び出しで型が変わる形。
**English**: This direction also leaves `TODO(py2rust)` and is reported. Verified: 1 report item on the sample; all `cargo test` pass. Unverified: type changes via string expressions or method calls.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列式・文字列メソッドの代入も報告 / Also report string expressions and methods
**日本語**: 数値の変数へ `s.upper()` や `s + "x"` を代入する形も `TODO(py2rust)` にしてレポートに載せる(以前はレポート0件でビルド不可)。実測: 見本でレポート2件、`cargo test` 全件成功。型が変わる代入の主な形はこれで対応。未確認: リストや辞書へ型が変わる代入。
**English**: Assigning `s.upper()` or `s + "x"` to a numeric variable now leaves `TODO(py2rust)` and is reported (before: 0 items, would not compile). Verified: 2 report items on the sample; all `cargo test` pass. Unverified: type changes involving lists or dicts.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 数値リストへの文字列追加を報告 / Report string append to numeric list
**日本語**: 数値リストへ文字列を `append` する形は `TODO(py2rust)` にしてレポートに載せる(以前はレポート0件でビルド不可)。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 文字列リストへ数値を追加する向き、`insert`・辞書の型違い。
**English**: Appending a string to a numeric list now leaves `TODO(py2rust)` and is reported (before: 0 items, would not compile). Verified: 1 report item on the sample; all `cargo test` pass. Unverified: numbers into string lists, `insert`, and dict type mismatches.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列リストへの数値追加を報告 / Report numeric append to string list
**日本語**: 文字列リストへ数値(リテラル・数値変数)を `append` する形も `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート2件、`cargo test` 全件成功。未確認: 数値を返す関数の追加、`insert`・辞書の型違い。
**English**: Appending a number (literal or numeric variable) to a string list now leaves `TODO(py2rust)` and is reported. Verified: 2 report items on the sample; all `cargo test` pass. Unverified: appending number-returning calls, `insert`, dict mismatches.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 整数の辞書への文字列の値を報告 / Report string value into int dict
**日本語**: 値が整数の辞書へ文字列を代入する形は `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: `insert` の型違い、数値を返す関数や変数を使う形の一部。
**English**: Assigning a string into an integer-valued dict now leaves `TODO(py2rust)` and is reported. Verified: 1 report item on the sample; all `cargo test` pass. Unverified: `insert` type mismatches and some variable or call forms.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 数値リストへの文字列の insert を報告 / Report string insert into numeric list
**日本語**: 数値リストへ文字列を `insert` する形も `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート1件、`cargo test` 全件成功。未確認: 文字列リストへの数値の `insert`。
**English**: Inserting a string into a numeric list now leaves `TODO(py2rust)` and is reported. Verified: 1 report item on the sample; all `cargo test` pass. Unverified: inserting numbers into a string list.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列リストへの数値の insert を報告 / Report numeric insert into string list
**日本語**: この向きも `TODO(py2rust)` にしてレポートに載せる。実測: 見本でレポート1件、`cargo test` 全件成功。型が違う代入・追加・挿入の一連の確認はここまで。
**English**: This direction also leaves `TODO(py2rust)` and is reported. Verified: 1 report item on the sample; all `cargo test` pass. This closes the series of type-mismatch checks (assignment, append, insert).
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。次は別の未了を選ぶ。/ Read the end of `F:\pl2pl\PORTING.md` and continue with a different open item.

## 2026-12-13 py2rust: 数値リストの `extend` と `count` / Numeric list `extend` and `count`
**日本語**: 数値リストの `xs.extend([3, 1])`(数値リテラルのみ)と `xs.count(x)` に対応した。実測: python と変換後の Rust の出力はともに `2`・`4`。`cargo test` 全件成功。未確認/未対応: 別のリストを渡す `extend`、文字列リスト、浮動小数の `count`。
**English**: Added `xs.extend([3, 1])` (numeric literals only) and `xs.count(x)` for numeric lists. Verified: python and the converted Rust both print `2` and `4`; all `cargo test` pass. Not covered: `extend` with another list, string lists, float `count`.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 別の数値リストの `extend` / `extend` with another numeric list
**日本語**: 同じ型の別の数値リストを渡す `xs.extend(ys)` に対応した。実測: python と変換後の Rust の出力はともに `4`・`2`。`cargo test` 全件成功。未対応: 自分自身の `extend`、文字列リスト。
**English**: Added `xs.extend(ys)` for another numeric list of the same type. Verified: python and the converted Rust both print `4` and `2`; all `cargo test` pass. Not covered: self-extend, string lists.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 浮動小数リストの `count` / `count` on float lists
**日本語**: `xs.count(1.5)`・`xs.count(2)` に対応し、`count` の結果は整数として出力する。実測: python と変換後の Rust の出力はともに `2`・`1`。`cargo test` 全件成功。
**English**: Added `xs.count(1.5)` / `xs.count(2)` for float lists; the result is printed as an integer. Verified: python and the converted Rust both print `2` and `1`; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列リストの `extend` / `extend` on string lists
**日本語**: `xs.extend(["b", "c"])`(エスケープなしの文字列リテラル)に対応した。実測: python と変換後の Rust の出力はともに `3`・`c`。`cargo test` 全件成功。未対応: 別の文字列リストを渡す形、エスケープや単引用符のリテラル。
**English**: Added `xs.extend(["b", "c"])` (string literals without escapes). Verified: python and the converted Rust both print `3` and `c`; all `cargo test` pass. Not covered: another string list as argument, escaped or single-quoted literals.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 別の文字列リストの `extend` / `extend` with another string list
**日本語**: `xs.extend(ys)`(両方が文字列リスト)に対応した。実測: python と変換後の Rust の出力はともに `3`・`2`・`b`。`cargo test` 全件成功。未対応: 自分自身の `extend`。
**English**: Added `xs.extend(ys)` when both are string lists. Verified: python and the converted Rust both print `3`, `2`, `b`; all `cargo test` pass. Not covered: self-extend.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: リストの自分自身の `extend` / List self-extend
**日本語**: `xs.extend(xs)` を `extend_from_within(..)` にした(数値・文字列)。実測: python と変換後の Rust の出力はともに `4`・`4`・`b`。`cargo test` 全件成功。これで `extend` は、数値/文字列のリテラル・別のリスト・自分自身に対応。
**English**: `xs.extend(xs)` now becomes `extend_from_within(..)` (numeric and string lists). Verified: python and the converted Rust both print `4`, `4`, `b`; all `cargo test` pass. `extend` now covers numeric/string literals, another list and self.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: リストの `index` と文字列リストの `count` / List `index` and string-list `count`
**日本語**: `xs.index(x)`(数値・文字列リスト)と文字列リストの `count` に対応した(どちらもこれまでは通らない Rust を出していた)。実測: python と変換後の Rust の出力はともに `2`・`1`・`1`。`cargo test` 全件成功。注意: `index` で値が無い時は Python の ValueError の代わりに panic。
**English**: Added `xs.index(x)` for numeric and string lists and `count` on string lists (both previously produced Rust that did not compile). Verified: python and the converted Rust both print `2`, `1`, `1`; all `cargo test` pass. Note: a missing value panics instead of Python's ValueError.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: リストの `min(xs)`・`max(xs)` / `min(xs)` and `max(xs)` of a list
**日本語**: リスト1個を渡す `min`・`max`(整数・浮動小数・文字列)に対応した(これまでは通らない Rust を出していた)。実測: python と変換後の Rust の出力は8行すべて一致。`cargo test` 全件成功。注意: 空リストは ValueError の代わりに panic。
**English**: Added `min`/`max` of a single list (int, float, string); previously the output did not compile. Verified: all 8 output lines match python; all `cargo test` pass. Note: an empty list panics instead of raising ValueError.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `sorted`・`copy`・`clear` / `sorted`, `copy`, `clear`
**日本語**: `ys = sorted(xs)`、`ys = xs.copy()`、`xs.clear()` に対応した(数値・文字列リスト)。実測: python と変換後の Rust の出力は7行すべて一致。`cargo test` 全件成功。未対応: `sorted` の `reverse=`/`key=`、式の中の `sorted(..)`。
**English**: Added `ys = sorted(xs)`, `ys = xs.copy()` and `xs.clear()` for numeric and string lists. Verified: all 7 output lines match python; all `cargo test` pass. Not covered: `reverse=`/`key=` and `sorted(..)` inside expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `sorted(xs, reverse=True)`
**日本語**: `ys = sorted(xs, reverse=True)` に対応した(数値・文字列リスト)。実測: python と変換後の Rust の出力はともに `3`・`1`・`b`。`cargo test` 全件成功。未対応: `key=`、式の中の `sorted(..)`。
**English**: Added `ys = sorted(xs, reverse=True)` for numeric and string lists. Verified: python and the converted Rust both print `3`, `1`, `b`; all `cargo test` pass. Not covered: `key=` and `sorted(..)` inside expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `for x in sorted(xs)` / `reversed(xs)`
**日本語**: 数値リストの `for x in sorted(xs):` と `for x in reversed(xs):` に対応した。実測: python と変換後の Rust の出力は7行すべて一致。`cargo test` 全件成功。未対応: 文字列リスト、`reverse=`/`key=` 付き。
**English**: Added `for x in sorted(xs):` and `for x in reversed(xs):` over numeric lists. Verified: all 7 output lines match python; all `cargo test` pass. Not covered: string lists, `reverse=`/`key=`.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列リストの `for x in sorted / reversed` / Sorted or reversed loops over string lists
**日本語**: 文字列リストでも `for x in sorted(xs):`・`reversed(xs)` に対応した。実測: python と変換後の Rust の出力は6行すべて一致。`cargo test` 全件成功。
**English**: `for x in sorted(xs):` and `reversed(xs)` now also work on string lists. Verified: all 6 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `print(sorted(xs))`
**日本語**: `print(sorted(xs))`・`print(sorted(xs, reverse=True))` に対応した(数値・文字列リスト)。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。
**English**: Added `print(sorted(xs))` and `print(sorted(xs, reverse=True))` for numeric and string lists. Verified: all 4 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `xs[::-1]`・`list(reversed(xs))`
**日本語**: `ys = xs[::-1]` と `ys = list(reversed(xs))` に対応した(数値・文字列リスト)。実測: python と変換後の Rust の出力はともに `[2, 1, 3]` を2行。`cargo test` 全件成功。未対応: 式の中の逆順スライス。
**English**: Added `ys = xs[::-1]` and `ys = list(reversed(xs))` for numeric and string lists. Verified: python and the converted Rust both print `[2, 1, 3]` twice; all `cargo test` pass. Not covered: reverse slices inside expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `print(xs[::-1])`・`print(list(reversed(xs)))`
**日本語**: リストの逆順をそのまま表示する式に対応した。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。
**English**: Printing a reversed list expression directly is now supported. Verified: all 4 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `print(xs[a:b])`
**日本語**: `print(xs[1:])`・`print(xs[:2])`・`print(xs[1:3])`(0 以上の整数のみ)に対応した。範囲外は Python と同じく切り詰める。実測: python と変換後の Rust の出力は5行すべて一致。`cargo test` 全件成功。未対応: 負数・変数の添字、代入でのスライス。
**English**: Added `print(xs[1:])`, `print(xs[:2])`, `print(xs[1:3])` (non-negative integer bounds only); out-of-range bounds are clamped like Python. Verified: all 5 output lines match python; all `cargo test` pass. Not covered: negative or variable bounds, slice assignment.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `ys = xs[a:b]`
**日本語**: スライスの代入(0 以上の整数のみ、数値・文字列リスト)に対応した。実測: python と変換後の Rust の出力は5行すべて一致。`cargo test` 全件成功。未対応: 負数・変数の添字。
**English**: Added slice assignment (non-negative integer bounds, numeric and string lists). Verified: all 5 output lines match python; all `cargo test` pass. Not covered: negative or variable bounds.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `for x in xs[a:b]`
**日本語**: スライスを回すループ(0 以上の整数のみ、数値・文字列リスト)に対応した。実測: python と変換後の Rust の出力は6行すべて一致。`cargo test` 全件成功。
**English**: Added loops over list slices (non-negative integer bounds, numeric and string lists). Verified: all 6 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `len(xs[a:b])`・`sum(xs[a:b])`
**日本語**: スライスの長さと合計(0 以上の整数のみ)に対応した。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。未対応: スライスの min / max。
**English**: Added length and sum of list slices (non-negative integer bounds). Verified: all 4 output lines match python; all `cargo test` pass. Not covered: min/max of slices.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `min(xs[a:b])`・`max(xs[a:b])`
**日本語**: スライスの最小・最大(0 以上の整数のみ、数値リスト)に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。
**English**: Added min and max of list slices (non-negative integer bounds, numeric lists). Verified: all 3 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `x in xs[a:b]`
**日本語**: スライスの中の有無(`in`・`not in`、0 以上の整数のみ、数値・文字列リスト)に対応した。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。
**English**: Added membership tests on list slices (`in` / `not in`, non-negative integer bounds, numeric and string lists). Verified: all 4 output lines match python; all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 負のスライス添字 / Negative slice bounds
**日本語**: `xs[-1:]`・`xs[:-1]`・`xs[1:-1]` のような負の整数の添字に、表示・代入・ループ・`len`/`sum`/`min`/`max`・`in` で対応した。実測: python と変換後の Rust の出力は10行すべて一致。`cargo test` 全件成功。未対応: 変数の添字、ステップ指定。
**English**: Negative integer slice bounds (`xs[-1:]`, `xs[:-1]`, `xs[1:-1]`) now work for print, assignment, loops, `len`/`sum`/`min`/`max` and `in`. Verified: all 10 output lines match python; all `cargo test` pass. Not covered: variable bounds, steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 変数のスライス添字 / Variable slice bounds
**日本語**: `xs[k:]`・`xs[:k]`・`sum(xs[i:])` のような変数の添字に対応した(負の値は実行時に末尾から数える)。実測: python と変換後の Rust の出力は6行すべて一致。`cargo test` 全件成功。未対応: 式の添字(`xs[k+1:]`)、ステップ指定。
**English**: Variable slice bounds (`xs[k:]`, `xs[:k]`, `sum(xs[i:])`) now work; negative values are resolved from the end at run time. Verified: all 6 output lines match python; all `cargo test` pass. Not covered: expression bounds (`xs[k+1:]`), steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `xs[k+1:]` 形のスライス添字 / `k+1` slice bounds
**日本語**: `xs[k+1:]`・`xs[:k + 1]`・`xs[k-1:]` のような「変数±整数」の添字に対応した。実測: python と変換後の Rust の出力は5行すべて一致。`cargo test` 全件成功。未対応: それより複雑な式の添字、ステップ指定。
**English**: Bounds of the form variable ± integer (`xs[k+1:]`, `xs[:k + 1]`, `xs[k-1:]`) now work. Verified: all 5 output lines match python; all `cargo test` pass. Not covered: more complex bound expressions, steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `xs[::N]`
**日本語**: 正の整数の刻み `xs[::N]`(範囲指定なし)に、表示・代入・ループで対応した。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。未対応: 範囲と刻みの併用(`xs[1:5:2]`)、負や変数の刻み。
**English**: Added positive steps `xs[::N]` (no bounds) for print, assignment and loops. Verified: all 4 output lines match python; all `cargo test` pass. Not covered: bounds with a step (`xs[1:5:2]`), negative or variable steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: `len/sum/min/max(xs[::N])`
**日本語**: 刻み付きスライス `xs[::N]` の `len`・`sum`・`min`・`max` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 範囲と刻みの併用、負や変数の刻み。
**English**: `len`, `sum`, `min` and `max` of a stepped slice `xs[::N]` now work. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: bounds with a step, negative or variable steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 範囲+刻みのスライス / Bounds with a step
**日本語**: `xs[1:5:2]`・`xs[1::2]`・`xs[:4:2]` のように範囲と正の刻みを併用できるようにした(表示・代入・ループ・len/sum/min/max)。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。未対応: 負や変数の刻み。
**English**: Bounds can now be combined with a positive step (`xs[1:5:2]`, `xs[1::2]`, `xs[:4:2]`) for print, assignment, loops and len/sum/min/max. Verified: all 4 sample lines match python; all `cargo test` pass. Not covered: negative or variable steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 並べ替え・スライスした文字列リストの結合 / join over sorted or sliced string lists
**日本語**: `','.join(ws[1:])`・`join(sorted(ws))`・`join(ws[::-1])`・`join(ws[::2])` が壊れた Rust になっていたのを直した(区切りが文字列リテラルの場合)。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。未対応: 区切りが変数の場合、内包表記の結合。
**English**: `','.join(ws[1:])`, `join(sorted(ws))`, `join(ws[::-1])` and `join(ws[::2])` used to produce broken Rust; fixed for literal separators. Verified: all 4 output lines match python; all `cargo test` pass. Not covered: variable separators, joins over comprehensions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 区切りが変数の join / join with a variable separator
**日本語**: `sep.join(sorted(ws))`・`sep.join(ws[1:])`・`s = sep.join(ws[::-1])` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 内包表記の結合。
**English**: `sep.join(sorted(ws))`, `sep.join(ws[1:])` and `s = sep.join(ws[::-1])` with a string variable separator now work. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: joins over comprehensions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の join / join over comprehensions
**日本語**: `','.join([w.upper() for w in ws])`・`'+'.join(str(n) for n in ns)`・`'-'.join([str(n) for n in ns if n > 1])` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: それ以外の要素式・条件、小数のリスト。
**English**: Joins over simple comprehensions now work (`w.upper()`, `str(n)`, optional `if n > 1`). Verified: all 3 output lines match python; all `cargo test` pass. Not covered: other element expressions or conditions, float lists.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 生成式の any / all / sum / any, all and sum over generators
**日本語**: 整数リストの `any(n == 0 for n in ns)`・`all(n > 0 for n in ns)`・`sum(1 for n in ns if n > 0)`・`sum(n * n for n in ns)` に対応した(以前は壊れた Rust になっていた)。実測: python と変換後の Rust の出力は4行すべて一致。`cargo test` 全件成功。未対応: 小数・文字列のリスト、複雑な要素式や条件。
**English**: `any`, `all` and `sum` over simple generators on integer lists now work (they produced broken Rust before). Verified: all 4 output lines match python; all `cargo test` pass. Not covered: float or string lists, complex elements or conditions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 生成式の max / min / max and min over generators
**日本語**: 整数リストの `max(n * n for n in ns)`・`min(n + 1 for n in ns)`・`max(n for n in ns if n < 3)` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 小数・文字列のリスト、複雑な要素式。
**English**: `max` and `min` over simple generators on integer lists now work. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: float or string lists, complex element expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列リストの生成式 / Generators over string lists
**日本語**: `any(w == 'c' for w in ws)`・`sum(len(w) for w in ws)`・`max(len(w) for w in ws)` に対応した(長さは文字数)。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: それ以外の要素式・条件。
**English**: `any`/`all` with `w == "x"` and `sum`/`max`/`min` of `len(w)` over string lists now work (length counts characters). Verified: all 3 output lines match python; all `cargo test` pass. Not covered: other elements or conditions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の表示 / Printing comprehensions
**日本語**: 整数リストの `print([n * 2 for n in ns])`・`print([n for n in ns if n > 1])`・`print(sorted(n * n for n in ns))` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 小数・文字列のリスト、複雑な要素式。
**English**: Printing simple comprehensions over integer lists (and `sorted(...)` of them) now works. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: float or string lists, complex elements.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の代入 / Assigning comprehensions
**日本語**: 整数リストの `ms = [n * 2 for n in ns if n > 1]`・`ss = sorted(n * n for n in ns)` に対応した。実測: python と変換後の Rust の出力は2行とも一致。`cargo test` 全件成功。未対応: 小数・文字列のリスト、複雑な要素式。
**English**: Assigning simple comprehensions over integer lists (and `sorted(...)` of them) now works. Verified: both output lines match python; all `cargo test` pass. Not covered: float or string lists, complex elements.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の for / Looping over comprehensions
**日本語**: 整数リストの `for x in [n * 2 for n in ns]:` に対応した。実測: python の結果(6, 2, 4)と変換後の Rust の出力が一致。`cargo test` 全件成功。未対応: 小数・文字列のリスト、複雑な要素式。
**English**: `for x in <simple comprehension>` over integer lists now works. Verified: the Rust output (6, 2, 4) matches python's result; all `cargo test` pass. Not covered: float or string lists, complex elements.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の len / sum / len and sum of comprehensions
**日本語**: 整数リストの `len([...])`・`sum([...])`・`max`/`min([...])` に対応した。実測: `len` と `sum` の見本で python と変換後の Rust の出力3行が一致(`max`/`min` の見本は未実測)。`cargo test` 全件成功。
**English**: `len`, `sum`, `max` and `min` over simple list comprehensions of integer lists now work. Verified: the 3 output lines of the `len`/`sum` sample match python (`max`/`min` not sampled); all `cargo test` pass.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 内包表記の max / min を実測 / max and min of comprehensions measured
**日本語**: 前項で未実測だった `max([n * 2 for n in ns])`・`m = min([n for n in ns if n > 1])` を実測し、python と変換後の Rust の出力(6, 2)が一致した。コードの変更なし。
**English**: The previously unmeasured `max([...])` and `m = min([...])` were measured: the Rust output (6, 2) matches python. No code change.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: range の内包表記 / Comprehensions over range
**日本語**: `[i * i for i in range(5)]`・`range(2, 9) if i > 4` を、代入・print・for・sum で使えるようにした(範囲は整数の定数のみ)。実測: python と変換後の Rust の出力は6行すべて一致。`cargo test` 全件成功。未対応: 変数の範囲、刻み。
**English**: Simple comprehensions over `range` with integer literals now work in assignment, print, for and sum. Verified: all 6 output lines match python; all `cargo test` pass. Not covered: variable bounds, steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: range の変数の範囲 / Variable bounds in range comprehensions
**日本語**: 内包表記の `range(n)`・`range(1, n)` に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 刻み、式の範囲(`n+1` など)。
**English**: `range(n)` and `range(1, n)` with variable bounds now work in comprehensions. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: steps, expression bounds such as `n+1`.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: range の刻み / Range steps in comprehensions
**日本語**: 内包表記の `range(a, b, k)`(k は正の整数定数)に対応した。実測: python と変換後の Rust の出力は3行すべて一致。`cargo test` 全件成功。未対応: 負や変数の刻み。
**English**: `range(a, b, k)` with a positive literal step now works in comprehensions. Verified: all 3 output lines match python; all `cargo test` pass. Not covered: negative or variable steps.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 大文字・小文字の内包表記 / upper and lower comprehensions
**日本語**: 文字列リストの `print([w.upper() for w in ws])`・`lower()` に対応した。実測: python と変換後の Rust の出力は2行とも一致。`cargo test` 全件成功。未対応: 代入や for での利用、引用符を含む文字列の表示。
**English**: Printing `[w.upper() for w in ws]` and `lower()` over string lists now works. Verified: both output lines match python; all `cargo test` pass. Not covered: assignment or for loops, strings containing quotes.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: len の内包表記の表示 / Printing len comprehensions
**日本語**: 文字列リストの `print([len(w) for w in ws])` に対応した。実測: python と変換後の Rust の出力が一致。`cargo test` 全件成功。未対応: 代入や for での利用。
**English**: `print([len(w) for w in ws])` over string lists now works. Verified: output matches python; all `cargo test` pass. Not covered: assignment or for loops.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列の内包表記の代入と for / Assigning and looping string comprehensions
**日本語**: `us = [w.upper() for w in ws]`(lower / strip も)と `for w in [w.strip() for w in ws]:` に対応した。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: それ以外の要素式や条件。
**English**: Assigning and looping over `[w.upper()/lower()/strip() for w in ws]` now works. Verified: Rust output matches python; all `cargo test` pass. Not covered: other elements or conditions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 長さの条件つき文字列内包表記 / String comprehensions filtered by length
**日本語**: `[w for w in ws if len(w) > 1]`・`[w.upper() for w in ws if len(w) < 3]` を代入と for で使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: それ以外の条件。
**English**: String comprehensions filtered by `len(w)` now work in assignment and for. Verified: Rust output matches python; all `cargo test` pass. Not covered: other conditions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: ==/!= の条件つき文字列内包表記 / String comprehensions filtered by ==/!=
**日本語**: `[w for w in ws if w != "c"]`・`[w.upper() for w in ws if w == "c"]` を代入と for で使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 要素や条件のその他の式。
**English**: String comprehensions filtered by `==` / `!=` against a literal now work in assignment and for. Verified: Rust output matches python; all `cargo test` pass. Not covered: other expressions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 条件つき文字列内包表記の表示 / Printing filtered string comprehensions
**日本語**: `print([w for w in ws if len(w) > 1])`・`strip()`・`!=` 条件つきの表示に対応した(代入と同じ処理を使う)。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 引用符を含む文字列の表示。
**English**: Printing filtered string comprehensions (length, `strip()`, `==`/`!=`) now works, sharing the assignment code. Verified: Rust output matches python; all `cargo test` pass. Not covered: strings containing quotes.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列内包表記の len / len of string comprehensions
**日本語**: `len([w for w in ws if len(w) > 1])` を表示と代入で使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 文字列内包表記の sum / max / min。
**English**: `len()` of a filtered string comprehension now works in print and assignment. Verified: Rust output matches python; all `cargo test` pass. Not covered: sum / max / min of string comprehensions.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列内包表記の join / join of string comprehensions
**日本語**: `'-'.join([w.upper() for w in ws])`・条件つきの join を表示と代入で使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 区切りに `\` や波括弧を含むもの。
**English**: `join` of string comprehensions (with filters) now works in print and assignment. Verified: Rust output matches python; all `cargo test` pass. Not covered: separators containing backslashes or braces.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.

## 2026-12-13 py2rust: 文字列内包表記の in / membership in string comprehensions
**日本語**: `'AB' in [w.upper() for w in ws]`・`not in` を使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 左辺が文字列リテラル以外のもの。
**English**: `'AB' in [...]` and `not in` over string comprehensions now work. Verified: Rust output matches python; all `cargo test` pass. Not covered: non-literal left operands.
**再開メッセージ / Resume message**: `F:\pl2pl\PORTING.md` の末尾を読んで続きを進める。/ Read the end of `F:\pl2pl\PORTING.md` and continue.


## 2026-12-13 py2rust: 文字列内包表記の max / min
**日本語**: `max([w.upper() for w in ws])`・条件つきの `min(...)` を表示と代入で使えるようにした。実測: python と変換後の Rust の出力は一致。`cargo test` 全件成功。未対応: 生成器式(角括弧なし)。別件の未対応(以前から): `print("x=" + x)` の文字列連結は壊れた Rust を出す。
**English**: `max()` / `min()` of string comprehensions now work in print and assignment. Verified: Rust output matches python; all `cargo test` pass. Not covered: generator form without brackets. Pre-existing gap: `print("x=" + x)` emits broken Rust.


## 2026-12-16 cs2rust: GroupBy を変数で受ける形・g.Where/g.Select・クエリ構文 / GroupBy into a variable, g.Where/g.Select, query syntax
**日本語**: `var gs = xs.GroupBy(x => key);` と `foreach (var g in gs)`、グループ内の `g.Where(...)`・`g.Select(...)`、`from x in xs where c orderby k [descending] select s` を変換できるようにした。採用: クエリ構文はメソッド形へ書き換えてから既存の LINQ 変換に通す(変換経路が一つで済む)。不採用: クエリ構文専用の Rust 生成(同じ処理が二重になる)。根拠: https://learn.microsoft.com/dotnet/api/system.linq.enumerable.groupby と https://learn.microsoft.com/en-us/dotnet/csharp/linq/group-query-results 。キーが最初に現れた順で並ぶことは今回の検索では文書で確認できていない(サンプルの実行では dotnet と一致)。未対応: join・let・group 節・複数の from / where / orderby キー。引数なしの `g.Count()` などは以前の書き換えのまま。期限 2026-12-11 19:00 は過ぎてからの完了。
**English**: `var gs = xs.GroupBy(x => key);` with `foreach (var g in gs)`, `g.Where(...)` / `g.Select(...)` inside a group, and `from x in xs where c orderby k [descending] select s` now convert. Adopted: query syntax is rewritten to method syntax and goes through the existing LINQ path (one code path). Rejected: separate Rust generation for query syntax (duplicate logic). Sources: the two Microsoft Learn URLs above. First-appearance key order was not confirmed from those docs by this search (the sample run matched dotnet). Not covered: join, let, group clause, multiple from / where / orderby keys. No-argument group calls such as `g.Count()` still use the older rewrite. Finished after the 2026-12-11 19:00 deadline.
**再開メッセージ / Resume message**: `F:\_work_fresh\pl2pl-net\PORTING.md` の末尾を読んで続きを進める。次の候補はクエリ構文の group 節と複数キーの orderby。/ Read the end of PORTING.md and continue; next candidates are the query `group` clause and multi-key orderby.

## 2026-12-16 / Compatibility checks / 互換性検証

**Portable conversion / ポータブル変換**

The examples below use the full CLI unless they explicitly invoke the standalone converter. Build from this source tree before trying the new commands.

以下の例では、軽量版を明示した場合を除き通常の CLI を使います。新しいコマンドを試す前に、このソースからビルドしてください。

The portable command translates a strict line-based calculator subset. Initialize x once, add or subtract nonnegative decimal integers and print x. Values must stay within ±999999999. Use python, elixir, ruby, lua, javascript, perl, php, rust, java, cobol (free format), c, cpp (vcpp), csharp, fsharp or vba (access-vba, excel-vba). VBA prints to the Immediate window. The same command accepts static h1 templates in html, phoenix, rfarea, rpoem, rporea, react and vue. Use the emitted templates as input examples. Dynamic templates, LiveView events, arbitrary applications and Office binaries are outside this subset.

The fields command exchanges offline JSON between kintone (properties) and rkintone or raccess (fields). It preserves field order, code, label and required for text, number and date. Supply only these definitions.

Windows x64 uses installer.exe. The ARM64 workflow packages installer.exe inside windows-arm64.zip. Linux packages retain the full CLI. The lightweight POSIX and Android builds expose only the portable command without its command name. Android ARM64 API 24 is a command-line binary. For Unix workstations and HPC nodes build on the target with Rust and a POSIX shell. IBM Z Linux, POWER Linux and FreeBSD need native runtime validation. No z/OS or APK support is claimed.

268 binary unit tests passed on Windows. The 42 directed conversions across Python, Elixir, COBOL, Perl, PHP, Rust and Java reproduced one integer sample. Run tests/portable-matrix.sh with the standalone executable. These checks do not establish full language compatibility.

portable コマンドは1行ずつ記述した整数計算を変換します。x を一度初期化し、非負の10進整数を加減算して x を出力します。値の範囲は ±999999999 です。対象は python、elixir、ruby、lua、javascript、perl、php、rust、java、cobol（自由形式）、c、cpp（vcpp）、csharp、fsharp、vba（access-vba、excel-vba）です。VBA の出力先はイミディエイトウィンドウです。同じコマンドで html、phoenix、rfarea、rpoem、rporea、react、vue の静的な h1 を相互変換できます。生成結果を入力形式の見本にしてください。動的テンプレート、LiveView のイベント、アプリ全体、Office バイナリは対象外です。

fields は kintone の properties と rkintone・raccess の fields をオフラインで相互変換します。文字列、数値、日付の項目順、コード、ラベル、必須設定を保持します。これらの定義だけを含む JSON を指定します。

Windows x64 は installer.exe、ARM64 の配布設定は windows-arm64.zip 内の installer.exe です。Linux パッケージは通常の CLI を含みます。軽量な POSIX・Android 版は portable サブコマンド名を省いて使う変換専用版です。Android ARM64 API 24 はコマンドライン用です。UNIX ワークステーションや HPC ノードでは Rust と POSIX シェルで現地ビルドします。IBM Z Linux、POWER Linux、FreeBSD は実機検証が必要です。z/OS と APK は未対応です。

Windows でバイナリの単体テスト268件が合格しました。Python、Elixir、COBOL、Perl、PHP、Rust、Java の42方向で整数計算のサンプル1件を再現しました。tests/portable-matrix.sh に軽量版の実行ファイルを指定して追試できます。言語全体の互換性は未検証です。

~~~sh
printf 'x = 40\nx += 2\nprint(x)\n' > example.py
pl2pl portable python elixir example.py
printf '<h1>Calendar</h1>\n' > heading.html
pl2pl portable html phoenix heading.html > heading.ex
pl2pl portable phoenix rporea heading.ex
printf '{"fields":[{"code":"day","label":"Day","type":"date","required":true}]}' > fields.json
pl2pl fields raccess kintone fields.json
sh installer/build-portable.sh
bash tests/portable-matrix.sh "$HOME/.local/bin/pl2pl-portable"
rustup target add aarch64-linux-android
pwsh -File installer/build-android.ps1
~~~

## 2026-12-16 / Verification and packaging / 検証と配布

On Windows, 268 tests passed after the field order fix. The fields command also rejects explicit null, numeric and boolean codes. Only a missing code may be inferred from the property key.

Windows で項目順の修正後に268件が合格しました。fields コマンドは明示的な null、数値、真偽値のコードも拒否します。コードを省略した場合に限り、プロパティ名から補います。

The static Phoenix component passed Elixir syntax parsing. The RFaRea, RPoem and RPoRea outputs passed Rust type checking. LiveView events and runtime rendering remain unverified.

静的な Phoenix コンポーネントは Elixir の構文解析に、RFaRea・RPoem・RPoRea の出力は Rust の型検査に合格しました。LiveView イベントと実行時の描画は未検証です。

## 2026-12-16 / Distribution checks / 配布物の検証

The [GitHub preview](https://github.com/aon-co-jp/pl2pl/releases/tag/portable-preview-20261216-e58a9e0) includes the Windows x64 installer and the Linux x64 and Android ARM64 standalone tools. All three downloads matched the SHA-256 manifest. On Android 15 (API 35), 210 integer round trips, 42 static heading round trips, three aliases and three invalid input checks passed.

[GitHub の試用版](https://github.com/aon-co-jp/pl2pl/releases/tag/portable-preview-20261216-e58a9e0) で Windows x64 インストーラー、Linux x64 と Android ARM64 の軽量版を公開しました。3点ともダウンロード後の SHA-256 が一致しました。Android 15（API 35）実機で整数計算210方向、静的見出し42方向、別名3件、不正入力3件が合格しました。

## Compatibility check

The portable calculator accepts a single integer variable. Compare printed values after conversion and test overflow rejection at ±1000000000.

[PORTING.md](PORTING.md) · [POLICY.md](POLICY.md) · [AGENTS.md](AGENTS.md)

## Design proposal

Classify the server host, rendering mode and UI dependencies before conversion. For two server frameworks targeting the same listener, report the conflict and request a single owner.

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice

Rules give reproducible choices but miss unfamiliar stacks. Model suggestions broaden coverage but can vary.

**Trial proposal** — Enforce hard conflicts with rules and let aruaru-llm rank valid choices. Measure false positives on known combinations.

## VPS · aruaru-db

VPS の通常運用では aruaru-db だけを使います。MongoDB は接続確認用に設定済みで、通常は停止しています。二重書き込みは無効です。 生成時に `--db aruaru-db` を指定します。`postgres://` は pgwire 接続を示します。

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and stays stopped during normal operation. Dual writes are disabled. Select `--db aruaru-db` when generating a project. The `postgres://` scheme identifies the pgwire protocol.

## Portable calculator · Go, Kotlin, Swift, Dart, Scala

整数変数1個の計算例で、上記5言語の相互変換に対応します。Python から Rust への変換では、print 内の文字列リテラルと文字列変数の連結を保持します。

The portable calculator converts a single integer variable between the five languages above. Python-to-Rust conversion preserves concatenation of a string literal and a string variable inside print.

## Go output / Go 出力

Go output without print omits fmt and explicitly discards the final value.

表示のない Go 出力では fmt を読み込まず、最後の値を明示的に破棄します。

## Portable checks / 軽量版の試験

The portable test matrix checks 380 directed conversions across 20 calculator syntaxes. It runs eight targets and also checks a silent Go program.

軽量版の試験では計算例を20言語間で380方向に変換し、8言語の実行結果と表示のない Go の例を確認します。

## Linux x64 · HTTPS

[Linux x64 軽量版 / Portable](https://easy-web.tokyo/pl2pl/linux-x64/pl2pl-portable) · [SHA-256](https://easy-web.tokyo/pl2pl/linux-x64/SHA256SUMS.txt)

両方を同じフォルダーに保存します。 / Save both files in one folder.

    sha256sum -c SHA256SUMS.txt
    chmod +x pl2pl-portable
    printf 'x = 42\nprint(x)\n' | ./pl2pl-portable python go /dev/stdin

## 2026-12-18 / Public Linux binary verification

The downloaded Linux x64 executable was 4,546,272 bytes. Its SHA-256 matched the public `SHA256SUMS.txt`: `a4c174c95e6936f4362890c530fe7ade919e43e49fb1c3c3e8195187b27a0f88`.

`bash tests/portable-matrix.sh /path/to/pl2pl-portable` passed with Python, GnuCOBOL, Perl, PHP, Rust, Elixir, Java and Go, including the Go program with no print. The matrix ran against the downloaded public binary under WSL Ubuntu 24.04.

## Portable calculator (2026-12-19)

The portable calculator now supports 25 canonical formats including Gleam, Nim, Crystal, Julia and TypeScript. It handles one integer x, initialization, addition, subtraction and printing. All 600 directed pairs passed offline round trips. This does not establish general language or framework compatibility.

```sh
printf "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n" > seed.py
pl2pl-portable python gleam seed.py > calc.gleam
pl2pl-portable gleam python calc.gleam > back.py
cmp seed.py back.py
```

[Research / 調査](docs/RESEARCH.md) · [Resume / 再開](docs/RESUME.md)

## 2026-12-19 / Runtime checks / 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

`bash tests/portable-extra.sh /path/to/pl2pl-portable`

## Bound headings and AI clients

The portable calculator handles one integer in 35 languages. The ten new targets are Tcl, Raku, Racket, AWK, Bash, bc, fish, Scheme (Guile), OCaml and Forth (Gforth). All ten printed 42, -8 and 0. The separate heading converter supports 30 exact templates with one plain string title. Each rendered correctly in Edge. Raw HTML bindings and unsupported expressions are rejected.

```sh
echo '<h1><%= title %></h1>' > heading.ejs
pl2pl-portable ejs heex heading.ejs
pl2pl-portable ejs vue heading.ejs
```

[Rendering / 描画試験](docs/RENDER.md) · [AI interoperability / AI連携](docs/AI-BRIDGE.md)

## C-to-Rust migration boundaries

See [C2Rust migration policy](docs/C2RUST-PORTING.md) for translation, differential behavior checks, incremental refinement, and separate safety review. Translation success does not establish memory safety.

## Embedded Go/Rust and target application stacks

pl2pl treats Go/Rust modules used by Java, PHP or Python as native dependencies unless a supported source migration explicitly targets them. Host wrappers can be converted while preserving a C ABI, JNI/PyO3 binding or Connect/gRPC boundary. Choose one server framework per service. [Interop routes, framework roles and verified limits](docs/INTEROP-STACKS.md) distinguish implemented conversions from documented or unverified adapters.

Operational docs: [AGENTS (English/Japanese)](AGENTS.md) · [POLICY (English/Japanese)](POLICY.md) · [PORTING (English/Japanese)](PORTING.md). The concise Japanese counterparts are [AGENTS.japan.md](AGENTS.japan.md), [POLICY.japan.md](POLICY.japan.md), and [PORTING.japan.md](PORTING.japan.md).


## Convert in the browser

Open the [Japanese browser interface](https://easy-web.tokyo/pl2pl/docs/ja.html#usage). Select files, a folder or a parent folder and a project directly beneath it. Network shares accessible through the system picker are supported. Choose a conversion, review the file list, convert and save the ZIP.

20 general conversion paths plus 10 memory-specific paths

- C → Rust, Python, Fortran, C++, Go
- Python → Rust
- Rust → Python, C, Fortran, Go
- BASIC → Rust
- Fortran → C, Rust
- C++ → C
- VBA → Python
- Go → Rust
- C# → Rust
- F# → Rust
- Visual C++ → Rust
- JavaScript → Rust

For VBA, select exported `.bas`, `.cls` or `.vba` source files. Each output directory includes `vbart.py`. Syntax coverage varies by converter.

UTF-8 only, up to 1 MiB per file, 10 MiB total and 200 files. Each file is processed locally in the browser. Review PL2PL-REPORT.txt and TODOs.

### Converting Fortran memory operations

The browser supports two-way conversion between native Fortran arrays and Rust-backed Fortran. Each form also converts to and from Rust slices and RMojo. These ten paths accept a narrower syntax than the general Fortran converters.

- `mem-fortran` operates directly on zero-based int8 arrays without a Rust library.
- `mem-fortran-rust` calls the RMojo-Memory C ABI through ISO_C_BINDING. Arguments and results are 64-bit integers. The program releases its handles after use.
- Use buffers a and b with constant offsets and lengths. Supported operations are allocation, fill, copy, overlapping move, comparison, byte read and little-endian u32 reads and writes. Preserve the generated Fortran format. Out-of-range accesses and unknown statements are rejected.

Run from the pl2pl root on Linux. Both sample programs print 90, -1, 120 and 305419896. The final test compares native arrays with shared and static Rust linkage.

```sh
pl2pl portable rmojo mem-fortran tests/buffers.mojo > array.f90
pl2pl portable mem-fortran mem-fortran-rust array.f90 > linked.f90
pl2pl portable mem-fortran-rust mem-fortran linked.f90 > again.f90
gfortran -std=f2008 -fcheck=all array.f90 -o array
cargo build --release --locked --manifest-path ../RMojo-Memory/Cargo.toml
gfortran -std=f2008 linked.f90 -L../RMojo-Memory/target/release -lrmojo_memory -o linked
./array
LD_LIBRARY_PATH=../RMojo-Memory/target/release ./linked
bash tests/fortran-memory.sh ../RMojo-Memory
```

### Memory estimate before conversion

The full CLI and browser read the selected source files in sequence and count newlines with open-cpu. The estimate combines a runtime allowance, total bytes, workspace for the largest file, line count and file count. This heuristic does not guarantee a particular peak or predict the runtime memory of the generated program.

The full CLI checks available OS memory and warns in English and Japanese on stderr at 80% or more of available RAM. Browsers cannot measure available system RAM directly. Enter the available amount in MiB to use the same threshold and confirm whether to continue. Without an entry, the browser cautions at half of approximate device memory, or at 256 MiB when capacity is also unknown. Inputs over the browser limits receive a size-only estimate and cannot be converted.

### Mixed folders and restricted syntax

Choose 混在フォルダーを一括変換 to detect source formats by extension. Matching files retain their relative paths in the ZIP under separate command directories. For example, main.c and main.py become `c2rust/main.rs` and `py2rust/main.rs`. Unmatched files and dependencies are omitted. Duplicate output paths within one command stop conversion.

| Target | Sources |
| --- | --- |
| Rust | C, Python, BASIC, Fortran, Go, C#, F#, Visual C++, JavaScript |
| Python | C, Rust, VBA |
| Go | C, Rust |
| C | Fortran, C++, Rust |
| Fortran | C, Rust |

For restricted syntax, choose a category, source and target. Click 入力例を使う to replace the selected files with a sample.

| Category | Formats | Directions | Scope |
| --- | ---: | ---: | --- |
| Memory operations | 13 | 156 | Buffers a and b. Use generated wrappers for foreign bindings |
| Integer calculation | 35 | 1,190 | Initialize x, add, subtract and print |
| Static headings | 7 | 42 | One static h1 |
| Bound headings | 30 | 870 | Exact templates that display title |

The 2,258 directions count forward and reverse separately, exclude identity conversions and include the ten individual memory routes. Automated tests compare sample output for each direction. They do not verify whole applications or execution in every runtime.

### Convert files with the mouse

[Open the illustrated controls](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help)

| Input | Click first | Next action |
| --- | --- | --- |
| One file | ファイルを選ぶ | Double-click the file name |
| A folder | フォルダーを選ぶ | Click the folder once and confirm |
| One project in a parent folder | 親から選ぶ | Select the parent and choose the project under 直下のプロジェクト |

For a network share, open Network or a mapped drive in the picker. Check the folder and file count before confirming a browser prompt.

1. Click the arrow beside **変換方法**. For mixed languages choose B, then click the target language.
2. Expand **変換するファイルを確認・変更**. Scroll with the mouse wheel and clear unwanted checkboxes. Click 次へ for the next 50 files.
3. Review the **open-cpu** estimate. Enter available MiB to receive a warning at 80% or above. Reduce the selection and check again.
4. Click **変換する**. Once complete, click **変換結果をダウンロード（ZIP）**. Read `PL2PL-REPORT.txt` and check the TODOs. If one file fails, review its name and click このファイルを外す to exclude it before retrying.

### Try a formula or vector

No files are needed. Click **数式を計算** at the top and pick a language. Leave `(1.5 + 1/3) × 2^2` in place and click **計算する** to see `22/3`. Click **コードを保存**.

Click **微分・積分・ベクトル** and select 内積 (dot product). With `1,2,3` and `4,5,6`, click **計算する** to see `32`. Pick a language and click the save link. Generated programs support 35 languages plus Fortran. Rounding may affect results. Bash requires awk. File conversion mode D handles integer addition and subtraction only.

Open the calculus and vector panel for on-screen results. Enter up to 16 coefficients in ascending order, including zeros. For `1,2,3` the polynomial is `1 + 2x + 3x²`. Its derivative is `6*x+2`, its antiderivative is `x^3+x^2+x + C`, and its integral over `0,1` is `3`. For vector addition, subtraction, dot or cross products, enter components instead. With `1,2,3` and `4,5,6` the dot product is `32` and the 3D cross product is `[-3, 6, -3]`.

The formula and calculus panels can also save Fortran source. Select Fortran in the formula panel or use the Fortran download link after a calculus or vector calculation. Compile with `gfortran -std=f2008 calculation.f90 -o calculation` (use `result.f90` for formulas). Run `./calculation`. The program computes with `real64`, so rounding, overflow or cancellation can differ from the exact browser result. Derivatives and antiderivatives print coefficients in ascending order with integration constant zero. This option is separate from the 35-language integer converter.

### CLI startup updates

Starting with the next stable release, the official CLI in a writable directory checks GitHub Releases over HTTPS at most once per 24 hours on normal startup. It verifies the SHA-256 digest of a newer binary for the same OS and CPU. The new version runs on the next launch and the old one remains in `pl2pl.previous`. The digest comes from the same publisher. There is no independent signature check.

- Run `pl2pl self-update` to check immediately.
- Set `PL2PL_AUTO_UPDATE=0` to disable automatic checks.
- Development builds, CI, `/usr` and `/opt` are excluded from automatic updates. Use the installer for bundled converters. Reload the page to update the browser version.

## G / H · Spring Boot / TERASOLUNA

Choose G for arithmetic templates (32 formats) or H for a plain text element (16 formats). Select source and target, try the example, convert and download the ZIP. For Spring Boot or TERASOLUNA, integrate the controller and view in an existing application. Only 20 of 5,397 sampled files round-tripped as complete display templates. Full applications require manual migration.

[scripts/github-check.cjs](scripts/github-check.cjs) · [22 repositories](scripts/github-samples.json)


## VPS · site-check

Check the landing page, catalog and one rotating document. Use `--all` for all linked documents. RPoem’s Python 3 checker runs locally every 15 minutes. After three failures systemd records a failed check without restarting the application.

```sh
python3 -I /opt/site-check/RPoem/check.py /opt/site-check/pl2pl/site.json --all
journalctl -u site-check@pl2pl.service -n 12
```

## Liquid

The Python rendering test pins `python-liquid==2.2.1` in `tests/render/requirements.txt`. Refresh the isolated test environment before checking escaped titles.


## 2026-12-23: Python-to-Mojo first body slice

`pl2pl ir --format mojo` now captures Python handler bodies and ports a deliberately small set: a single literal return (`str`, integer, boolean, or `None`) and a single return of checked integer arithmetic using `+`, `-`, `*`, `//`, `%`, parentheses, and unary signs. The generated handler replies with the corresponding JSON scalar. Dynamic expressions, parameters, multiple statements, and other unsupported bodies retain the route skeleton's 501 fallback. The basic tier is literal returns; the intermediate tier is constant integer arithmetic; advanced parameter-aware and multi-statement conversion remains TODO.

For non-HTTP local Python code, use the separate `pl2pl py2mojo` command. It delegates to RMojo's partial `py2mojo.py` converter and writes a `.conversion.json` report with source, output, and converter SHA-256 hashes. It does not route CLI code through HTTP route IR and does not compile or execute the output.

Example: `pl2pl py2mojo F:\sandbox\open-sandbox\rmojo\plugin_name.py --out F:\sandbox\open-sandbox\rmojo\plugin_name.mojo --converter F:\sandbox\RMojo\tools\py2mojo\py2mojo.py --python F:\sandbox\.tools\python\python.exe`

### Intermediate JSON literal tier

The Mojo route backend also converts nested Python list and dictionary literals that contain string, integer, boolean, or `None` values. Dictionary keys must be plain ASCII string literals; escapes, duplicate keys, floats, calls, names, and mixed statements remain on the 501 fallback. The CLI reports how many routes were converted and how many remain TODO. The route fixture is `tests/samples/ir-mojo-body/app.py`.

Python integer expressions can also appear inside lists and dictionaries. Decimal separators (`1_000`) and right-associative powers (`2**3**2` = `512`) preserve Python precedence, including `-2**2` = `-4`. Negative exponents, exponents outside `u32`, division by zero, and results outside `i64` retain the 501 fallback.

### Static HTML and RFaRea

`pl2pl portable page-html page-rfarea page.html` converts a single supported text element to Rust. It decodes `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;` and `&#39;` once before passing text to `rfarea::Text`. To convert the generated Rust back to HTML, use `pl2pl portable page-rfarea page-html page.rs`. Quotes may appear literally in the resulting text. Attributes, nested elements and unknown entities are rejected.

### Reaxt and RFaRea text

`pl2pl portable page-reaxt page-rfarea page.rs` and `pl2pl portable page-rfarea page-reaxt page.rs` preserve the text in the generated single-element Rust templates. Supported input includes Japanese, emoji, spaces, punctuation and the escapes `\"`, `\'`, `\\`, `\n`, `\r`, `\t`. Each renderer escapes HTML independently. Reaxt encodes quotation marks as entities while RFaRea leaves them literal in text nodes. Dynamic expressions and additional child nodes remain unsupported. These commands generate Rust source only. The host selects the native or WebAssembly runtime.

## Rendering and compatibility digest (2026-12-24)

Hyper + Tokio + WASM may form the main stack while HTML5 / RHTML, CSS3 / RCSS, JavaScript / RJavaScript, TypeScript / RTypeScript and Bootstrap / RBootStrap are used as appropriate. Record browser-delivered formats, conversion and build paths, and verified scope separately. Claims of support must cite runtime tests. Mark unverified technologies as goals or unverified.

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

## 2026-12-25 Browser converter build fix

The wasm build of the browser converter (`webpage/converter`) was failing (CI "Publish easy-web documentation"). `lib.rs` lacked `mod mojo_struct;` / `mod util;` and `Cargo.toml` lacked the `walkdir` (rstd-walk) dependency; both were added. When adding a `mod` or dependency under `src/`, mirror it in `webpage/converter`.
Measured: wasm build OK, `test.cjs` OK, `fortran-test.cjs` 14/14, native `cargo test --release --locked` 319 passed / 0 failed.

## 2026-12-25 Documentation publish CI fix

`scripts/guide-site/build.cjs` looked for the literal `<h2>ダウンロード` and failed on `<h2 id="download">`. It now matches the heading with attributes. Locally, `build.cjs pl2pl <out>` exits 0. The GitHub Actions result is checked after the push.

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

## 状況と再開メッセージ (2026-12-29 15:30 JST) / Status and resume message
**日本語**
- 一致: お知らせの処理は Python と RMojo で全16行一致(FastAPI の窓口と RFastAPI は未確認)。
- 未完: `pl2pl py2rust` はこの処理をコンパイルできる形に変換できない(辞書の一覧・内包表記・lambda の並べ替え)。自動 DEBUG 機能は未完成で、今回は人手(Claude)で修正。
- RMojo の修正(repr・all・any・isdigit・sort の key/reverse・内包表記の変数の独立)はコミット `83fdbde`(ブランチ `notice-lab`)。**クラウド作業環境にだけあり、GitHub 未送信**。失われていたら作り直す。
- 再開メッセージ: 「pl2pl の experiments/notice から再開。まず FastAPI の窓口まで比較できるようにし、続けて pl2pl py2rust の失敗を直す。公開・VPS 配備はしない。」
**English**
- Matching: the news logic gives all 16 lines identical on Python and RMojo (FastAPI routes and RFastAPI not checked).
- Not done: `pl2pl py2rust` cannot yet produce compilable code for it (list of dicts, comprehensions, lambda sort). There is no automatic debugging yet; fixes were made by hand (Claude).
- The RMojo fixes (repr, all, any, isdigit, sort key/reverse, comprehension variable scope) are commit `83fdbde` on branch `notice-lab`. **It exists only in the cloud workspace and is not on GitHub**; redo it if lost.
- Resume message: "Resume from pl2pl experiments/notice. First extend the comparison to the FastAPI routes, then fix the pl2pl py2rust failures. No publishing or VPS deployment."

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

- 2026-12-30: rust2py は構文木版を併用(試料3本が rustc と一致、詳細は PORTING.md)。直せない文は TODO のまま残す。 / rust2py now also uses an AST-based converter (3 samples match rustc, see PORTING.md); unconvertible statements stay TODO.

## 知識庫 / Knowledge base
- 日本語: `knowledge/` は JSON の文書を git に置く簡易な NoSQL です。公式・GitHub・日英ブログの URL と題名、手でまとめた要点(`notes.jsonl`)だけを保存し、本文は保存しません。GitHub Actions(`knowledge`)が毎週更新し、`php` と `rust2py` のレポートに要点を自動で添えます。参照: `python3 tools/knowledge.py show php-fastapi`。要点の文章は自動では作りません。
- English: `knowledge/` is a small git-backed JSON document store. It keeps only URLs, titles and hand-written notes (`notes.jsonl`), never page text. The `knowledge` GitHub Actions workflow refreshes it weekly, and `php` / `rust2py` reports include the notes automatically. Read with `python3 tools/knowledge.py show php-fastapi`. Notes are not written automatically.

## 変換器が自分で覚える規則と要点の自動作成 / Self-learned rules and auto notes

**日本語**
- `python3 tools/learn.py`: 未対応メソッドの変換候補を本物の Rust(rustc)と突き合わせ、出力が一致したものだけを `knowledge/rules.json` に採用します。次のビルドから変換に使われます(現在12件)。候補は `knowledge/rule_candidates.json`。AI の案も `--llm http://127.0.0.1:4600` で試せます(同じ検証を通す。実モデルは未導入なら自動でダウンロードされます)。
- `python3 tools/knowledge.py digest`: 更新のあったページを手元の実モデルで要点にします。「未確認」の印つきで、変換器は使いません。原文の長い写しは捨てます。
- 限界: 覚えられるのは Int・Float の単純なメソッドだけで、戻りが Option などは未対応。実モデルでの要点作成は実行して確かめていません。

**English**
- `python3 tools/learn.py` checks candidate translations of unsupported methods against real Rust (rustc) and adopts only exact matches into `knowledge/rules.json` (12 now), used from the next build. `--llm` also tries model suggestions under the same check (downloads a model if none is installed).
- `python3 tools/knowledge.py digest` summarizes changed pages with a local model, marked unverified and never used by the converter; long copies are dropped.
- Limits: only simple Int/Float methods; Option-returning ones are not supported. Summaries with a real model have not been run.

[Latest translations / 翻訳の最新版](0-LATEST-TRANSLATIONS.md)
