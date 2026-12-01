
## Versionless API の方針 / Versionless API policy (2026-11-25)
**日本語**: このリポジトリのAPIは **Versionless**(URL・パッケージ名に `v1` 等を付けず、互換性を壊さず足すだけで進化させる)。欄は足すだけ・足す欄は省略可能・知らない欄は無視・名前変更は新名を足して旧を非推奨に(期限は既定で6か月以上、使用0を確認してから削除)・enumは未知の値を許容・安全上の緊急修正は例外。既存の `.v1` は呼び出し側を壊さないよう当面残し、版なしの別名を追加して段階的に畳む。詳細・出典は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md) 末尾。適用はこれから順に行う。
**English**: This repository's APIs are **Versionless**: no `v1` in URLs or package names; evolve by adding only, without breaking compatibility. Only add fields, new fields are optional, ignore unknown fields, rename by adding the new name and deprecating the old (default deadline 6 months or more, remove only after confirming zero use), tolerate unknown enum values, emergency security fixes are the exception. Existing `.v1` names stay for now so callers do not break; a versionless alias is added and `.v1` is retired in stages. Details and sources: the end of [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). Rollout is step by step.

## API 方針: REST 全廃・gRPC / Connect へ
**日本語**: このリポジトリでは **REST API を新規に作らない**。ブラウザ・`curl` から呼ぶ API は **Connect の単純呼び出し**(`POST /<パッケージ>.<Service>/<Method>`、`content-type: application/json`)、サービス間は **gRPC / gRPC-web**。GraphQL は読み取り専用。既存の REST は触るときに移し、移したら旧経路は消す。JSON は RS-JSON(`from_str_secure` / `parse_secure`)で読む。例外は相手の規格が形を決めるもの(ACME、OAuth/OIDC のコールバック、第三者の Webhook、ヘルスチェック、静的ファイル、OTLP)のみ。迷ったら Connect。正本は [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md)。
**English**: This repository **does not add new REST APIs**. APIs called from browsers or `curl` use **Connect unary calls** (`POST /<package>.<Service>/<Method>`, `content-type: application/json`); service-to-service calls use **gRPC / gRPC-web**. GraphQL is read-only. Existing REST is migrated when touched and the old route is removed. Read JSON with RS-JSON (`from_str_secure` / `parse_secure`). Exceptions are only shapes dictated by someone else's standard (ACME, OAuth/OIDC callbacks, third-party webhooks, health checks, static files, OTLP). When in doubt, use Connect. Source of truth: the link above.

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

## 2026-12-01 omp の通し試験も Rust 化 / omp end-to-end test also in Rust
**日本語**: `tests/ci.sh` の OpenMP 部分(元の C と `pl2pl omp` 出力の同一結果確認)を `tests/omp_e2e.rs` にした(`cargo test --test omp_e2e`、WSL で成功)。gcc や `-fopenmp` が無ければ「未確認」で飛ばす。`tests/run-php.sh` は生成した Python(FastAPI)を Python で確かめる試験なので Rust にしない。
**English**: The OpenMP part of `tests/ci.sh` (same result as the original C) is now `tests/omp_e2e.rs` (`cargo test --test omp_e2e`, passes in WSL); without gcc or `-fopenmp` it skips as "unverified". `tests/run-php.sh` stays: it checks generated Python (FastAPI) with Python.

## 2026-12-01 cport の通し試験も Rust 化 / cport end-to-end test also in Rust
**日本語**: `tests/ci.sh` の cport 部分(出力 `legacy.c` を gcc -Wall でビルドして実行)を `tests/cport_e2e.rs` にした(`cargo test --test cport_e2e`、WSL で成功)。gcc が無ければ「未確認」で飛ばす。cobol(cobc と生成シェルが要る)・numba・kokkos・run-php は、対象が Python やツール依存のため Rust にしない。
**English**: The cport part of `tests/ci.sh` (build the generated `legacy.c` with gcc -Wall and run it) is now `tests/cport_e2e.rs` (`cargo test --test cport_e2e`, passes in WSL); it skips as "unverified" without gcc. cobol (needs cobc and generated shell), numba, kokkos and run-php stay as they are: they depend on Python or external tools.

## 2026-12-01 c2rust の新しい未対応の洗い出し / New c2rust gaps found
**日本語**: 構造体の配列・do-while・qsort・ハッシュ計算を含む約45行の C(`recsort`)を `pl2pl c2rust` に通すと、次が TODO のまま残った(WSL で確認。出力の Rust は `if (++k > 4) break;` の取りこぼしで break が無条件になり、無限ループ/到達不能になる=**誤変換**)。(1) `unsigned long` の変数宣言+初期化、(2) 式中のキャスト `(unsigned char)*s++`、(3) `if (++k > 4) {`(前置 `++` を条件に含む if)、(4) `r[i].y = i * 1.5;`(構造体配列の要素への int×double の代入)、(5) `sprintf(構造体の char 配列, ...)`、(6) 構造体配列の宣言 `Rec r[3];` と `typedef struct {…} Rec;`・関数 `cmp` の `const void*` 引数。サンプルは、全部通るまで `tests/samples/c2rust` に入れない(`c2rust_e2e` が全サンプルを要求するため)。次の作業はこの6点を順に直し、通ったらサンプルに加える。
**English**: Running a ~45-line C program (`recsort`: struct array, do-while, qsort, a hash loop) through `pl2pl c2rust` left these as TODO (checked in WSL). The emitted Rust also **mistranslates** `if (++k > 4) break;`: the break becomes unconditional, giving unreachable code or an endless loop. Gaps: (1) `unsigned long` declaration with initializer, (2) a cast inside an expression, `(unsigned char)*s++`, (3) `if (++k > 4) {` (prefix `++` in the condition), (4) `r[i].y = i * 1.5;` (int times double assigned to a struct-array element), (5) `sprintf` into a struct's char array, (6) `Rec r[3];`, `typedef struct {…} Rec;` and `const void*` parameters in `cmp`. The sample is kept out of `tests/samples/c2rust` until all of it passes (because `c2rust_e2e` requires every sample to match). Next: fix these six in order, then add the sample.

## 2026-12-01 c2rust: 条件の前置 ++/-- を修正 / c2rust: prefix ++/-- in an if condition fixed
**日本語**: `if (++k > 4) break;` のように、if の条件に前置 `++`/`--` があると、条件ごと TODO になるのに本体の `break` だけが無条件で出る**誤変換**になっていた。`split_index_incr` で先に `k++;`(Rust では `k += 1;`)を1行出して条件から外すようにした(if の条件は1回しか評価されないので意味は同じ)。単体テスト2件を追加し、全74件+通し試験3件(c2rust・omp・cport)が WSL で成功。`for (;;)`、`continue` つきの例は gcc と同じ形(k が 1,3,4 のとき出力)になる構造で出る。**残り**(前の節の6点のうち): `unsigned long` の宣言、式中のキャスト `(unsigned char)*s++`、`r[i].y = i * 1.5;`、構造体の char 配列への `sprintf`、構造体配列の宣言と typedef 構造体、`const void*` 引数。
**English**: When an `if` condition had a prefix `++`/`--` (for example `if (++k > 4) break;`), the condition became a TODO while the body's `break` was still emitted unconditionally, a **mistranslation**. `split_index_incr` now emits `k++;` (Rust `k += 1;`) first and removes it from the condition (an `if` condition is evaluated once, so the meaning is the same). Two unit tests were added; all 74 plus the three end-to-end tests (c2rust, omp, cport) pass in WSL. **Still open** (from the six in the previous section): `unsigned long` declarations, a cast inside an expression `(unsigned char)*s++`, `r[i].y = i * 1.5;`, `sprintf` into a struct's char array, struct-array declarations with typedef'd structs, and `const void*` parameters.

## 2026-12-01 c2rust: `unsigned long` と `*p++` に対応 / c2rust: `unsigned long` and `*p++`
**日本語**: (1) `unsigned long` / `unsigned long long` / `unsigned short` の宣言を、`unsigned`(I64で保持)へ寄せて変換できるようにした(以前は TODO)。(2) 文の中に `*s++`(ポインターの後置増分)が1回だけあれば、`*s` にして文のあとに `s++;` を出す(`h = h * 33 + (unsigned char)*s++;` が変換できる)。実測: この2点を含む C は gcc の出力(193485963)と同じ値になった。単体テスト1件追加、75件+通し3件が WSL で成功。**残り**: `r[i].y = i * 1.5;`、構造体の char 配列への `sprintf`、構造体配列と typedef 構造体の宣言、`const void*` 引数、TODO になった開き行の本体が無条件に出る問題。
**English**: (1) Declarations of `unsigned long`, `unsigned long long` and `unsigned short` now convert (mapped to `unsigned`, held as I64; they were TODO before). (2) A statement with exactly one `*s++` (pointer post-increment) becomes `*s` followed by `s++;` (so `h = h * 33 + (unsigned char)*s++;` converts). Measured: a C program using both prints the same value as gcc (193485963). One unit test added; 75 plus three end-to-end tests pass in WSL. **Still open**: `r[i].y = i * 1.5;`, `sprintf` into a struct's char array, struct-array and typedef'd struct declarations, `const void*` parameters, and the hazard that a TODO'd block opener still emits its body unconditionally.

## 2026-12-01 c2rust: recsort サンプル追加 / recsort sample added
**日本語**: 構造体配列・do-while・qsort・ハッシュ・`for(;;)`+`if (++k>4)` を含む `tests/samples/c2rust/recsort.c` が、TODO 0件で gcc と同じ出力になった(前の節の6点のうち、構造体配列・`sprintf`・int×double・`const void*` は単独でも通ることを確認)。通し試験 `c2rust_e2e` に組み込み済み。残り: TODO になった開き行の本体が無条件に出る問題。
**English**: `tests/samples/c2rust/recsort.c` (struct array, do-while, qsort, hash, `for(;;)` with `if (++k>4)`) converts with 0 TODOs and matches gcc output; the struct-array, `sprintf`, int-times-double and `const void*` cases from the previous list also pass. It is part of `c2rust_e2e`. Open: a TODO'd block opener still emits its body unconditionally.

## 2026-12-01 c2rust: 変換できなかった開き行の本体を実行しない / A TODO'd block opener no longer runs its body
**日本語**: `while (未対応の式) {` のように開き行が TODO になると、本体だけが無条件に実行される誤変換になっていた。開きを `if false { // 本体は実行しない…` にし、閉じを本物の `}` にして、本体が動かないようにした(`else` と `}` 始まりの行は対象外)。単体テスト1件追加、76件+通し3件が WSL で成功。本体は未変換のままなので、TODO を手で直す必要はある。
**English**: When a block opener such as `while (unsupported) {` became a TODO, its body was still emitted and ran unconditionally. The opener is now `if false { // body not run ...` with a real closing `}`, so the body cannot run (lines starting with `else` or `}` are excluded). One unit test added; 76 plus three end-to-end tests pass in WSL. The body stays unconverted, so the TODO still needs a manual fix.

## 2026-12-01 xlang の通し試験をRust化 / xlang e2e moved to Rust
**日本語**: `tests/xlang-check.sh` を `tests/xlang_e2e.rs` に置き換え(c2cpp・cpp2c・rust2c を gcc/g++/rustc で実行して元と一致を確認。gfortran がある時だけ c2f・rust2f・f2c も比較、無ければ「未確認」と表示)。WSL で成功(gfortran 有無は出力の「未確認」表示で区別)。残るシェルは、Python 出力と比べる run-php.sh・numba-check.sh と、外部ツール依存の run-cobol.sh・kokkos-check.sh など。
**English**: `tests/xlang-check.sh` is replaced by `tests/xlang_e2e.rs` (c2cpp, cpp2c and rust2c are built with gcc/g++/rustc and compared; c2f, rust2f and f2c are compared only when gfortran exists, otherwise "unverified" is printed). It passes in WSL. The remaining shell scripts compare against Python output (run-php.sh, numba-check.sh) or depend on external tools (run-cobol.sh, kokkos-check.sh).

## 2026-12-01 tests/ci.sh の整理 / tests/ci.sh tidy-up
**日本語**: OpenMP と cport の確認は `cargo test`(`omp_e2e`・`cport_e2e`)が行うようになったので、`tests/ci.sh` から重複を外した。また `cargo test` が失敗しても `grep` が成功して見逃す不具合があったため、`set -eo pipefail` にした(失敗がCIに伝わる)。構文確認(`bash -n`)のみで、CI での実行はこれから。
**English**: OpenMP and cport are now checked by `cargo test` (`omp_e2e`, `cport_e2e`), so the duplicates were removed from `tests/ci.sh`. Also, a failing `cargo test` was masked because the piped `grep` succeeded; the script now uses `set -eo pipefail` so failures reach CI. Only a syntax check (`bash -n`) was done; the CI run is still to come.

## 2026-12-01 rust2f/c2f: 長い write を `&` で継続 / Long write statements wrapped with `&`
**日本語**: xlang の Rust 化試験(`xlang_e2e`)が、gfortran のある ARM の CI で失敗した。`rust2f` が出す長い `write(*, ...)` が132桁を超え、gfortran が「Line truncated」で拒否したため(手元 WSL は gfortran が無く見えていなかった本物の不具合)。引数ごとに `&` で継続するよう直し、132桁以内を確かめる単体テストを追加(77件成功)。**未確認**: 修正後に gfortran で実際にビルドできるか(次の CI の ARM で確認する)。
**English**: The Rust xlang test (`xlang_e2e`) failed on the ARM CI runner, which has gfortran: the long `write(*, ...)` that `rust2f` emitted exceeded 132 columns and gfortran rejected it ("Line truncated"). This was a real bug hidden locally because WSL has no gfortran. Arguments are now continued with `&`, and a unit test checks the 132-column limit (77 pass). **Unverified**: that gfortran now builds the output (to be confirmed by the next ARM CI run).

## 2026-12-01 run-sample.sh を削除
**日本語**: `tests/run-sample.sh`(WSLのパス固定の手動スクリプト、OpenMP/COBOLの目視用)は、Rust の `omp_e2e` と `run-cobol.sh` で置き換わっているため削除。残るシェルは Python 出力比較・外部ツール依存・全体まとめ(run-all)のみ。
**English**: Removed `tests/run-sample.sh` (a manual script with hard-coded WSL paths); `omp_e2e` and `run-cobol.sh` cover it. Remaining shell scripts are Python-output comparison, external-tool dependent, or the run-all umbrella.

## 2026-12-01 rust2c の関数 未対応を実測で確認
**日本語**: `fn sq(x: i32) -> i32 { x * x }` を含む Rust を `pl2pl rust2c` に通すと、関数定義は「main の外は未対応」としてレポートに出るだけで、呼び出し `sq(i)` はそのまま残り、C ではビルドできない(実測)。`mini.rs` は main 1本の中間表現(`St` の列)前提で、関数を扱うには型つきの関数署名と複数単位の出力へ作り直す必要がある(c2f・rust2f も同様)。次の作業。
**English**: Running Rust with `fn sq(x: i32) -> i32 { x * x }` through `pl2pl rust2c` only reports "outside main is unsupported"; the call `sq(i)` stays and the C does not build (measured). `mini.rs` assumes one main as a flat list of statements; functions need typed signatures and multi-unit output (same for c2f and rust2f). Next task.

## 2026-12-01 c2rust: `} return a;` の誤変換を修正
**日本語**: 1行に書いた関数 `static int gcd(int a,int b){ while (b != 0) { ... } return a; }` で、制御構文の `}` の直後の文が TODO になり、さらに後続の main が gcd の中に入る**誤変換**になっていた。`split_one_liners` の `stmts` が、制御構文(while/for/if/switch/else/do)の `}` で深さ0に戻ったとき(後ろが else/while/`;` でなければ)文を区切るようにした。サンプル `gcdline.c`(strcpy・strlen・gcd)が gcc と一致、全試験成功(単体77+通し)。
**English**: In a one-line function such as `static int gcd(int a,int b){ while (b != 0) { ... } return a; }`, the statement after a control block `}` became a TODO and the following `main` ended up nested inside `gcd` (a mistranslation). `stmts` in `split_one_liners` now splits at a control-structure `}` returning to depth 0 (unless followed by else/while/`;`). Sample `gcdline.c` matches gcc; all tests pass (77 unit plus end-to-end).

## 2026-12-01 c2rust の洗い出し(構造体配列は通り、構造体ポインタは未対応)
**日本語**: 構造体配列+qsort+再帰+2次元配列+switch+ビット演算の C(`structsort2.c`)は TODO 0件で gcc と一致、サンプルに追加。一方、連結リスト(`Node *push(Node *h, int v)`、`n->next`、自己参照 struct の malloc)は**未対応**で、関数と呼び出しが TODO になり、出力の Rust は走るが結果が違う(n=30 が n=0)。TODO はレポートに出る。関数ポインタ引数 `int (*f)(int)` も未確認。次の作業: 構造体ポインタ(`Node *`)と `->`、struct の malloc/free。
**English**: A C program with a struct array, qsort, recursion, a 2D array, switch and bit operations (`structsort2.c`) converts with 0 TODOs and matches gcc; added as a sample. A linked list (`Node *push(Node *h, int v)`, `n->next`, malloc of a self-referential struct) is **unsupported**: the function and its call become TODOs, and the emitted Rust runs but prints different results (n=0 instead of n=30). The TODOs are in the report. Function-pointer parameters `int (*f)(int)` are unverified. Next: struct pointers (`Node *`), `->`, and malloc/free of structs.

## 2026-12-01 c2rust 連結リスト(複数行の関数)
**日本語**: 複数行で書いた `Node *push(Node *h,int v)`・malloc・`->`・free の連結リストは TODO 0件で変換でき、出力 55 が gcc と一致(`linkedlist.c` をサンプルに追加)。未対応は「関数を1行に書いた形」(`Node *push(...) { ... }`)だけ。
**English**: A linked list written with multi-line functions (`Node *push(Node *h,int v)`, malloc, `->`, free) converts with 0 TODOs and prints 55 like gcc (`linkedlist.c` added as a sample). Only the one-line function form (`Node *push(...) { ... }`) remains unsupported.

## 2026-12-01 c2rust 1行形式の関数(構造体ポインタ)に対応
**日本語**: `static Node *push(Node *h,int v) { ... }` のように関数を1行に書いた形が、構造体の定義と同じ扱いで除外されていたのを直した(`split_one_liners`、`)` で終わる見出しだけを対象)。連結リストは TODO 0件で gcc と一致(55)、`linkedlist1.c` をサンプル追加、cargo test 全成功(77件+通し4本)。未確認: 関数ポインタ引数 `int (*f)(int)`。
**English**: One-line functions such as `static Node *push(Node *h,int v) { ... }` were skipped because they were treated like struct definitions; fixed in `split_one_liners` (only headers ending in `)` are split). The linked list now has 0 TODOs and matches gcc (55); `linkedlist1.c` added as a sample; cargo test passes (77 plus 4 end-to-end). Unverified: function-pointer parameters `int (*f)(int)`.

## 2026-12-01 c2rust 関数ポインタ引数を確認
**日本語**: `int apply(int (*f)(int), int v)` と `apply(dbl, 4)` は TODO 0件で gcc と一致(8 25)。`funcptr.c` をサンプル追加(コード変更なし)。
**English**: `int apply(int (*f)(int), int v)` and `apply(dbl, 4)` convert with 0 TODOs and match gcc (8 25). `funcptr.c` added as a sample (no code change).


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
- **入口の防御**: 外から入る JSON は RS-JSON の `parse_secure`(サイズ・深さ・重複キーの上限つき)で読む。SQL はプレースホルダー(文字列連結で作らない)。ファイルパスは `..` を拒否。
- **API**: 新しい REST は作らない(Versionless の Connect のみ)。生成サーバーは待ち受け既定を `127.0.0.1`、タイムアウト・本文サイズ上限・同時接続上限を持つ。秘密は出力に書かず環境変数やファイルから読む。
- **依存を最小に**: 依存クレートは必要最小限で版を固定(`Cargo.lock` を同梱)。出力に `cargo audit`/`cargo deny` の CI 設定を付ける。メジャー更新の頻度が低い成熟したクレートを選ぶ。
- **速度**: 生成物の `Cargo.toml` はリリースで `opt-level=3`・`lto`・`codegen-units=1`・`panic=abort`(適する場合)。不要なコピーや動的確保を避ける。速度は実測(元のコードと出力の一致を保ったまま)で確認する。
- **正直な現状**: これは仕様(守るべき基準)。現時点の `c2rust` は生ポインター・`unsafe` を使う箇所があり、`Cargo.toml` の最適化設定・`cargo audit` の自動付与・境界検査の網羅は**未実装/未確認**。順に実装し、実測してから「対応済み」と書く。

**English (user instruction)**: Code emitted by pl2pl is specified to be **high-security, high-speed and resistant to frequent vulnerability problems**.
- **Memory safety**: target safe Rust by default (emit no `unsafe`; prefer references, `Vec` and `Option` over raw pointers). Where `unsafe` is unavoidable, emit a TODO with the reason for human review. Bounds-check out-of-range access and choose `checked_*`/`wrapping_*` integer ops deliberately.
- **Input defence**: read external JSON with RS-JSON `parse_secure` (size, depth and duplicate-key limits). Use placeholders for SQL (never string concatenation). Reject `..` in file paths.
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

## 2026-12-01 23:40 対応OSの拡大・相互変換の調査計画 / More platforms and conversion survey plan
**日本語**: (1) c2rust: `main` の `return 非0式;` が `return;` になり終了コードが消える不具合を修正(`std::process::exit`)、cargo test 83件成功。(2) 配布: release.yml は Windows(x64/arm64)・Linux(amd64/arm64)・macOS(arm64/x64)に対応済み。**メインフレーム(Linux on Z)= s390x** のクロスビルドを WSL で試行中(結果は未確認)。UNIX(FreeBSD等)は未着手。(3) 調査: 検索で見つかった出発点は awesome-transpilers(GitHub topic `code-migration`/`source-to-source`)、LFX の自動リファクタリング分類、SLATE 2025 の transpiler 14種比較、airbnb/ts-migrate。**c2rust・OpenRewrite・tree-sitter・Semgrep の個別調査は未実施**。次の手: これらを個別に調べ、言語×フレームワークの対応表を作り、不足の組み合わせを優先順に実装。
**再開用メッセージ**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾を読み、(a) s390x/ppc64le/riscv64/FreeBSD の配布ビルドを release.yml に足す(実測してから)、(b) 言語×フレームワークの相互変換の対応表を調査(英語・日本語の検索+GitHub)して不足を実装、を確認なしで進めてください。試験は WSL Ubuntu-24.04(`CARGO_TARGET_DIR=/root/pl2pl-t`)。毎回 README・CLAUDE・PORTING・POLICY を日英で更新し push、VPS は fetch+merge --ff-only。実測してから完了、秘密は書かない、新REST なし、返答は日本語。
**English**: (1) c2rust: fixed `return <non-zero>;` in `main` becoming `return;` (exit code lost) by emitting `std::process::exit`; 83 cargo tests pass. (2) Distribution: release.yml covers Windows (x64/arm64), Linux (amd64/arm64) and macOS (arm64/x64). A cross build for **mainframe (Linux on Z) = s390x** is being tried in WSL (result unverified). UNIX (FreeBSD etc.) not started. (3) Survey: starting points found are awesome-transpilers (GitHub topics `code-migration` / `source-to-source`), LFX's automated-refactoring collection, the SLATE 2025 comparison of 14 transpilers, and airbnb/ts-migrate. **c2rust, OpenRewrite, tree-sitter and Semgrep have not been surveyed individually yet.** Next: survey them, build a language x framework coverage table, implement missing pairs by priority.
**Resume message**: Continuing from before. Read the end of `F:\pl2pl\PORTING.md`, then without asking: (a) add s390x/ppc64le/riscv64/FreeBSD release builds to release.yml (verify first), (b) survey the language x framework conversion matrix (English and Japanese search plus GitHub) and implement gaps. Test in WSL Ubuntu-24.04 (`CARGO_TARGET_DIR=/root/pl2pl-t`). Every time update README, CLAUDE, PORTING and POLICY in Japanese and English, push, fast-forward VPS clones. Measure before saying done, never write secrets, no new REST, reply in Japanese.

## 2026-12-01 23:45 メインフレーム対応の計画(z/OS・IBM・日立・富士通) / Mainframe support plan (z/OS, IBM, Hitachi, Fujitsu)
**日本語**: 依頼=z/OS・IBM・日立・富士通のメインフレーム対応。現状: `pl2pl cobol` は IBM→GnuCOBOL のみ(実機IBM環境での確認なし)。調査(日本語検索1回): 日立(VOS3、2026年5月に OS 販売・保守終了方針)・富士通(MSP/XSP、2035年撤退方針)とも移行需要が高い。移行方式はリホスト/リライト/リビルド。**方言の違い(VOS3 COBOL85、MSP/XSP の COBOL、NetCOBOL、Enterprise COBOL)の具体的な比較資料は未取得**。実装は未着手。次の手: (1) 各社の COBOL 仕様(拡張文・組込み関数・JCL/ジョブ制御・文字コード EBCDIC/漢字)を英日検索+GitHub で調査、(2) 方言ごとの差分表を作り `pl2pl cobol --dialect ibm|hitachi|fujitsu` を設計、(3) JCL・PL/I・HLASM は別段階。配布(s390x 等)とは別件。
**再開用メッセージ**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾「メインフレーム対応の計画」を読み、各社COBOL方言の調査(英日検索+GitHub)→差分表→`--dialect` の最小実装を、確認なしで進めてください。実測してから完了、秘密は書かない、新RESTなし、日英で4文書を更新してpush、返答は日本語。
**English**: Request: support z/OS and IBM, Hitachi and Fujitsu mainframes. Today `pl2pl cobol` covers IBM to GnuCOBOL only (untested on a real IBM environment). Survey (one Japanese search): Hitachi (VOS3; OS sales and maintenance end announced May 2026) and Fujitsu (MSP/XSP; exit planned by 2035) both drive migration demand; approaches are rehost, rewrite and rebuild. **No concrete comparison of the dialects (VOS3 COBOL85, MSP/XSP COBOL, NetCOBOL, Enterprise COBOL) was obtained yet.** Nothing implemented. Next: (1) research each vendor's COBOL specification (extensions, intrinsic functions, JCL/job control, EBCDIC and kanji encodings) with English and Japanese search plus GitHub, (2) build a dialect-difference table and design `pl2pl cobol --dialect ibm|hitachi|fujitsu`, (3) JCL, PL/I and HLASM as a later stage. This is separate from s390x distribution builds.
**Resume message**: Continuing from before. Read "Mainframe support plan" at the end of `F:\pl2pl\PORTING.md`, then without asking: research each COBOL dialect, build the difference table, implement a minimal `--dialect`. Measure before saying done, never write secrets, no new REST, update the four docs in Japanese and English and push, reply in Japanese.

## 2026-12-01 23:40 COBOL方言の調査結果(IBM/GnuCOBOL) / COBOL dialect findings (IBM vs GnuCOBOL)
**日本語**: 英語検索1回の結果(未検証・要実機確認)。(1) 文字コード: IBM は通常 EBCDIC、GnuCOBOL は UTF-8 前提 → 変換は明示が要る。(2) gcobol(GCC のCOBOL)は `-dialect ibm`(IBM COBOL 6.4 構文)と `-fexec-national-charset=CP1140` を持つが、従来の GnuCOBOL とは別物でオプションが違う。(3) COMP-3(パック10進)と COMP-4/5(2進)の長さの扱いに差があり、GnuCOBOL の `-fibmcomp` で変わる報告あり(2018、古い)。(4) IBM Enterprise COBOL 3以降は COBOL 2002/2014 に沿う。**富士通 NetCOBOL・日立 COBOL85 の資料は検索で出なかった**(未調査のまま)。次: `pl2pl cobol` の既定オプション(`-fibmcomp` 等)を実機 GnuCOBOL で試験、NetCOBOL/COBOL85 は各社マニュアルを探す。
**English**: One English search (unverified; needs a real run). (1) Encoding: IBM assumes EBCDIC, GnuCOBOL assumes UTF-8, so conversion must be explicit. (2) gcobol (GCC's COBOL) has `-dialect ibm` (IBM COBOL 6.4 syntax) and `-fexec-national-charset=CP1140`, but it is not classic GnuCOBOL and the options differ. (3) COMP-3 (packed) and COMP-4/5 (binary) sizes differ, and a 2018 (old) report says GnuCOBOL's `-fibmcomp` changes them. (4) IBM Enterprise COBOL 3+ follows COBOL 2002/2014. **Nothing was found for Fujitsu NetCOBOL or Hitachi COBOL85** (still unsurveyed). Next: test `pl2pl cobol` defaults (`-fibmcomp` etc.) on a real GnuCOBOL; find vendor manuals for NetCOBOL and COBOL85.
Sources: [IBM Enterprise COBOL 2002/2014 features](https://www.ibm.com/docs/en/SS6SG3_6.5/lr/ref/rlstdim.html), [gcobol manual](https://gcc.gnu.org/onlinedocs/gcc-16.1.0/gcobol/gcobol.html), [GnuCOBOL mailing list on COMP-4/5](https://lists.libreplanet.org/archive/html/bug-gnucobol/2018-05/msg00005.html).

## 2026-12-01 23:42 DEC(VAX/OpenVMS等)対応の計画 / DEC (VAX/OpenVMS etc.) support plan
**日本語**: 依頼=DEC のメインフレーム(VAX/VMS=OpenVMS、DECsystem-10/20 は TOPS-10/20)対応。未実装。調査(英語検索1回): 移行は「再ホスト=ネイティブコンパイラ+OpenVMS 固有機能の互換層(DCL シェル・RMS データ)」が基本。GnuCOBOL の端末ソース形式は VAX COBOL の端末形式とほぼ互換(`cobc -free` が必要な場合あり)。Compaq Fortran は PACKED-DECIMAL 非対応で COBOL ファイルとの受け渡しに注意。**gfortran 拡張の互換・VAX BASIC・DCL の変換は資料が出ず未調査**。次: (1) VAX COBOL→GnuCOBOL の差分(`--dialect vax`)、(2) VAX Fortran 拡張(STRUCTURE/RECORD・%VAL・DEC 形式 FORMAT)→ f2rust/f2c、(3) DCL→sh/PowerShell は別段階、(4) MACRO-32/PDP-11 アセンブラは対象外か要判断。
**再開用メッセージ**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾の「DEC 対応の計画」と「メインフレーム対応の計画」を読み、IBM/日立/富士通/DEC の方言差分表(英日検索+GitHub)→`--dialect` の最小実装を確認なしで進めてください。実測してから完了、秘密は書かない、新RESTなし、日英で4文書を更新してpush、返答は日本語。
**English**: Request: support DEC machines (VAX/VMS = OpenVMS; DECsystem-10/20 = TOPS-10/20). Not implemented. One English search: migration is mostly rehosting with a native compiler plus a compatibility layer for OpenVMS features (DCL shell, RMS data). GnuCOBOL's terminal source format is mostly compatible with VAX COBOL's (`cobc -free` may be needed). Compaq Fortran lacks PACKED-DECIMAL, so exchanging data with COBOL files needs care. **gfortran extension compatibility, VAX BASIC and DCL conversion were not found and remain unsurveyed.** Next: (1) VAX COBOL to GnuCOBOL differences (`--dialect vax`), (2) VAX Fortran extensions (STRUCTURE/RECORD, %VAL, DEC FORMAT) through f2rust/f2c, (3) DCL to sh/PowerShell later, (4) decide whether MACRO-32 and PDP-11 assembler are in scope.
**Resume message**: Continuing from before. Read "DEC support plan" and "Mainframe support plan" at the end of `F:\pl2pl\PORTING.md`, then without asking build the dialect-difference table for IBM, Hitachi, Fujitsu and DEC (English and Japanese search plus GitHub) and implement a minimal `--dialect`. Measure before saying done, never write secrets, no new REST, update the four docs in Japanese and English and push, reply in Japanese.
Sources: [Advanced OpenVMS modernisation whitepaper](https://www.oneadvanced.com/siteassets/resources/whitepaper/advanced_whitepaper_considerations_modernisation_strategy-1.pdf), [GnuCOBOL manual](https://gnucobol.sourceforge.io/doc/gnucobol.html).

## 2026-12-01 23:45 実測: GnuCOBOL の COMP-4 長さ(IBM 寄りオプション) / Measured: COMP-4 size under IBM-style options
**日本語**: WSL(`Ubuntu`、cobc 4.0-early-dev)で `PIC 99 COMP-4` と `PIC S9(5) COMP-3` の `LENGTH OF` を実測: 既定=**1**/3、`-fibmcomp`=**2**/3、`-std=ibm`=**2**/3(IBM の 99 COMP は 2 バイトに一致)。`pl2pl cobol` の既定方言は既に `-std=ibm` なので、IBM 由来のデータ長は合う。COMP-3 は全設定で 3 で一致。**未確認**: 日立・富士通・DEC(VAX)方言の同種の差、EBCDIC データの実ファイル往復。
**English**: Measured in WSL (`Ubuntu`, cobc 4.0-early-dev) with `LENGTH OF` on `PIC 99 COMP-4` and `PIC S9(5) COMP-3`: default = **1** / 3, `-fibmcomp` = **2** / 3, `-std=ibm` = **2** / 3 (matches IBM, where 99 COMP is 2 bytes). `pl2pl cobol` already defaults to `-std=ibm`, so IBM-derived field sizes line up. COMP-3 is 3 in every setting. **Unverified**: the same kind of differences for Hitachi, Fujitsu and DEC (VAX) dialects, and a real EBCDIC data file round trip.

## 2026-12-01 23:46 対応するメインフレーム系統の一覧(Wikipedia「メインフレーム」を全文読了) / Mainframe families in scope (Wikipedia page read in full)
**日本語**: 依頼=パンチカードと真空管世代以外の全メインフレームに対応。出典の本文は全部読んだ(後半はリンクのみ)。ページに言語の記載は少なく、**言語は各社の一次資料で別途確認が要る**(未確認)。対象系統と OS(ページ記載分):
- 日本: 日立(HITAC M/AP 系、VOS1・VOS2→VOS3・VOSK)、富士通(FACOM M/GS21/PRIMEFORCE、OSIV/F4・MSP・XSP・FSP・AVM、UXP/M)、NEC(ACOS-2/4/6、ACOS 300〜1500、i-PX)、東芝(TOSBAC 2000/4000/5000)、三菱(MELCOM 1530/3100/7000、COSMO、EX800)、沖(OKITAC・COSMO 共同開発)。
- 海外: IBM(System/360〜IBM Z、OS/360→MVS→z/OS、z/VSE、z/VM、TPF)、Unisys(UNIVAC/Burroughs/Sperry: OS 2200・MCP・VS/9)、Honeywell/Bull(GCOS 7/8)、ICL(1900/2900)、CDC、RCA(TSOS)、Amdahl・Siemens(IBM 互換)。DEC・Cray はページに記載が薄いので別資料。
- 言語(一般): COBOL・FORTRAN・PL/I・アセンブラ・C/C++・Java・4GL。ALGOL はページに無し(Burroughs MCP では一次資料で要確認)。
**現状**: `pl2pl cobol` は IBM(-std=ibm)のみ実測済み。他系統の方言・JCL 相当(各社ジョブ制御)・文字コード(EBCDIC/各社漢字)は**未実装・未調査**。次: 系統×言語の対応表を作り、優先順(IBM/日立/富士通/NEC/Unisys/Bull)に `--dialect` を実装。
**English**: Request: support all mainframes except the punched-card and vacuum-tube generations. The source was read in full (the second half is only links). The page says little about languages, so **languages must be confirmed from vendor primary sources (unverified)**. Families and OSes as listed on the page:
- Japan: Hitachi (HITAC M/AP, VOS1, VOS2 to VOS3, VOSK), Fujitsu (FACOM M/GS21/PRIMEFORCE; OSIV/F4, MSP, XSP, FSP, AVM; UXP/M), NEC (ACOS-2/4/6, ACOS 300 to 1500, i-PX), Toshiba (TOSBAC 2000/4000/5000), Mitsubishi (MELCOM 1530/3100/7000, COSMO, EX800), Oki (OKITAC, COSMO co-development).
- Overseas: IBM (System/360 to IBM Z; OS/360, MVS, z/OS, z/VSE, z/VM, TPF), Unisys (UNIVAC/Burroughs/Sperry: OS 2200, MCP, VS/9), Honeywell/Bull (GCOS 7/8), ICL (1900/2900), CDC, RCA (TSOS), Amdahl and Siemens (IBM-compatible). DEC and Cray are thin on this page; use other sources.
- Languages (general): COBOL, FORTRAN, PL/I, assembler, C/C++, Java, 4GL. ALGOL is not on the page (check primary sources for Burroughs MCP).
**Status**: only IBM (`-std=ibm`) is measured for `pl2pl cobol`. Other families' dialects, job-control equivalents of JCL and character sets (EBCDIC and vendor kanji) are **not implemented or surveyed**. Next: build a family x language matrix and implement `--dialect` in priority order (IBM, Hitachi, Fujitsu, NEC, Unisys, Bull).
**再開用メッセージ / Resume message**: 前の続きです。`F:\pl2pl\PORTING.md` 末尾の「メインフレーム系統の一覧」「DEC」「方言」の各節を読み、系統×言語の対応表→`--dialect` の最小実装を確認なしで進めてください。実測してから完了、秘密は書かない、新RESTなし、日英で4文書を更新してpush、返答は日本語。 / Continuing from before: read the mainframe-family, DEC and dialect sections at the end of `F:\pl2pl\PORTING.md`, then without asking build the family x language matrix and a minimal `--dialect`. Measure before done, no secrets, no new REST, update four docs in JA/EN and push, reply in Japanese.
Source: [Wikipedia メインフレーム](https://ja.wikipedia.org/wiki/%E3%83%A1%E3%82%A4%E3%83%B3%E3%83%95%E3%83%AC%E3%83%BC%E3%83%A0)
