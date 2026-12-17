> 注: この日本語版は、表のある[英語版](../en/README.md)をもとに作った読みやすい版です。くわしい最新の記録(原文)は、一番上の階層の日本語 [README.md](../../../README.md) にあります。この版にまだ書かれていない新しい機能は、そちらをご覧ください。

[English](../en/README.md) | 日本語

# pl2pl

## pl2pl とは
プログラムは、さまざまな「言語」(プログラミング言語)で書かれています。
**pl2pl は、プログラムをある言語から別の言語へ書き直す道具です。**
たとえば、PHP(Laravel)で作ったウェブサイトを、Python(FastAPI)で作ったウェブサイトに変えられます。
Windows・Linux・Mac で動きます(バージョン 0.1.0、まだ開発中です)。

- ご自分のパソコンに入れて使います。ウェブサイトにあるのは案内とダウンロードだけです → <https://easy-web.tokyo/pl2pl/>
- 書き直せないものがあっても、隠しません。`TODO`(あとでやることのメモ)を残し、理由を報告書でお知らせします。
- 目標は、よく知られた言語どうしを、できるだけ多く書き直せるようにすることです。

## いまできること
| コマンド | できること |
|---|---|
| `pl2pl php` | PHP(Laravel / Symfony)→ FastAPI。くわしくは [PHP.md](../../PHP.md) |
| `pl2pl web` | フォルダーの中を調べて、Java・COBOL・PHP・Flask/Django を見分け、それぞれに合った道具へ渡します |
| `pl2pl ir` | (試験版)PHP・Python・Java の「ルート」を1つの形にまとめ、JSON・OpenAPI・FastAPI のひな形を作ります。PHP の変換では、型・関数の中身・モデル・ミドルウェア・テンプレートも、この形に読み込んでから書き出します |
| `pl2pl watch` | 言語や道具の新しい版を見つけて、自分で追いつきます |
| `pl2pl cobol` | COBOL + JCL → GnuCOBOL(Linux) |
| `pl2pl omp` / `kokkos` / `gpu` | C/C++ の繰り返し処理を速くします(gpu は試験版) |
| `pl2pl cport` | UNIX 向けの C のコードを、Windows と Linux の両方で動くようにします |
| `pl2pl pyhpc` | Python の数値計算を Numba で速くします |
| `pl2pl llm setup` | AI の手伝い役(aruaru-llm)を入れます。実際のインストールはまだ確かめていません |

## 新しい版に自分で追いつく仕組み
毎晩と毎朝、`pl2pl watch` を動かしています。
1. 言語や道具の新しい版が出ていないかを調べます(一覧は `registry/ecosystem.toml`)。
2. 新しい版で試験します。通れば「対応している版」を自分で更新します。
3. 失敗したら、version-control が(AI の助けを借りて)直そうとします。
4. それでも直らなければ、登録されたメールアドレスと LINE に知らせます。

ご注意: laravel・symfony・flask・django などいくつかは、いまのところ「新しい版が出ました」とお知らせするだけです。
GitHub でも、最新の版を使った試験が毎晩と毎朝、自動で動きます。

## 使い方
```
pl2pl php ./myapp --out ./out
pl2pl web ./project --target fastapi --out ./out
pl2pl ir ./project --out ./out --format openapi
```

## 知っておいていただきたいこと
- pl2pl は慎重に動きます。あぶなそうなところは、そのまま残して理由をお知らせします。速くなることはお約束できません。
- 試したのは小さな見本だけです。大きな実際のプログラムは、まだ試していません。

## これからやること
- 型と関数の中身も共通の形に入れて、FastAPI の出力もそこを通すようにします。
- PHP: クラスで書かれた Blade の部品への対応。
- 実際のメール通知と、AI による自動修正の確認。
- GPU(open-cuda / open-directx)で動くことの確認。

## v0.2.0 の新しいところ
- 組み合わせを自分で選べます: `pl2pl web <dir> --backend <rust-axum|rust-poem|fastapi|rfastapi|rpoem|rporea> [--frontend bootstrap-ts|rust-wasm|none] [--db none|mysql|mariadb|postgres|sqlite] --out <dir>`。COBOL は書き直します。C・C++・Fortran はそのまま動かし、ウェブから呼び出します。
- `pl2pl c2rust`(簡単な C と C++)と `pl2pl f2rust`(簡単な Fortran)は Rust を書き出します。`pl2pl cobol --os <linux|macos|unix|windows>` は GnuCOBOL 用のビルド手順(スクリプト)を作ります。

## v0.2.1 の新しいところ(2026-11-20)
- `pl2pl web --backend` で `rpoem` / `rporea` を選ぶと、お知らせ(日本語と英語)が出ます。RPoem には Tauri 互換・WunderGraph Cosmo 互換の機能、tokio、WASM がすでに含まれているので、別に選ばないでください。HTML5 と CSS3 は使いますが少なめにします。JavaScript・TypeScript・Node.js・REST は、設計として使いません。`--also` で足そうとしたものがすでに含まれていれば、お断りします(終了コード 2)。含まれていてもまだ成熟していないものは、注意を添えたうえで選べます。
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` は、試しの試験を動かして成熟度を判定します(台帳: `registry/maturity.toml`)。aruaru-llm の AI の意見だけで判定が変わることはありません。
- RPoem / RPoRea 以外の組み合わせでは、`--also nodejs`(または `next.js`)はお知らせを出したうえで受け付けます。Node.js を使わない方針を押しつけはしませんが、おすすめもしません。選んだ言語の代わりの候補を一覧で示します(RPoem / RPoRea + Reaxt、FastAPI + Jinja2、RNode.js、そのほか未確認のもの)。
- いっしょに開発している姉妹リポジトリ: Reaxt・RPoRea・RPoem・RMojo・open-cosmo・RTypeScript・RJavaScript・RNode.js・pl2pl。どれかを変えたら、同じ日にほかも確認します。
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` と `webpage/info.html` で、RPoRea / RPoem の設計の考え方を、良い点と弱い点を添えて11の言語で説明します。
- 元の `COBOL_to` / `Java_to` は残しています(消していません)。`converters/` にまとめた写しは、同じ出力になりました。

## 新しいところ(2026-11-22〜11-23)
- COBOL(`converters/cobol_to`): `SORT`(`USING` / `GIVING`、`INPUT` / `OUTPUT PROCEDURE`、`RELEASE`、`RETURN`)、`MERGE`、`SEARCH` / `SEARCH ALL`、`INSPECT ... LEADING` / `CHARACTERS` を追加しました。`COMP-3` と `COMP` の指定も読めます。
- 埋め込み SQL: `EXEC SQL`(カーソル、`FETCH`、`SELECT ... INTO`)、`WHENEVER`、指示変数(`INDICATOR` を書く形を含む)、`SQLSTATE`、`EXECUTE IMMEDIATE`、`PREPARE` / `EXECUTE ... USING`。生成した Python は実際に動かしました。Rust 側は、にせの接続先でしか確かめていません。
- `EXEC CICS`(最小限): `SEND TEXT` は文字を表示し、`RETURN` / `ABEND` はプログラムを終えます。ほかの命令は `TODO` のままです。BMS の画面定義は再現しません。
- Java(`converters/java_to`): メソッド参照、`Comparator`、`Collectors`、匿名クラス(すべてのメソッドを残します)。Rust 側では List の操作(`Vec`、`push`、添字、`for`)が動き、生成した Rust は spring・jaxrs・servlet・spark で `cargo check` を通ります。
- Spring PetClinic REST(OpenAPI を出発点にするプロジェクト)での試し: 見つかるルートが1本から37本に増えました。生成した Python の文法エラーは0件です。名前から作る検索(`Or`、`Like`、大小比較、`OrderBy` など)はメモリ上の保管場所で動きます。アプリは読み込めます(ルート41本)。`this.field` の名前がそろい、呼び出しが controller → service → repository とつながります。
- まだのこと: repository と MapStruct の mapper の生成(呼び出しは `TODO` で止まります)、本物のデータベース、生成した FastAPI の実際の起動、CICS の画面とファイル、Map や Stream を使う Rust の中身。pl2pl の試験は55件が成功しています。

## 2026-11-25 状況と未了
状況: 古いプログラム(COBOL・C・C++・Fortran・Java など)を、選んだ言語とフレームワークへ書き直す道具です。最近、Java_to の PetClinic 対応(ResponseEntity、Mapper、親のデータクラス)を取り込み、翻訳文書をそろえました。未了: 実機の Mac と iPhone での確認(機器がありません)。翻訳: 日本語と英語以外は AI の翻訳で、母語の方の確認はまだです。

## 2026-11-25 指示(11:30 まで確認不要)
2026-11-25 の 11:30 まで、未了の作業は確認なしで自動で完成まで進めます。需要が少なそうでも、一から大きく書き直す必要があっても、別の方法にすり替えず、本当の作業をします。いっしょに開発するもの: COBOL_to、Java_to、RFastAPI、2RFastAPI(ほかの言語やフレームワークを RFastAPI 互換のコードへ変換。Node.js と TypeScript は例外として任意で、どちらも選ばなくてもかまいません)、RMojo、RPoRea(RPoem と Reaxt の統合)、2RPoRea(ほかの言語やフレームワークを RPoRea へ変換)、Reaxt(React + Next.js + Nuxt.js + Nest.js の統合)。どれかを変えたら、ほかを確認し、README・CLAUDE・PORTING・POLICY を同じ日に日本語と英語で更新します。

## 2026-11-25 追加: RFastAPI は Mojo から使えること
RFastAPI は **Mojo から使える仕様**を保ちます(Python の書き方、Rust の中核、Mojo 対応)。Windows では、RMojo の `compat/wsl-bridge` を通して WSL の本物の Mojo を動かします。2RFastAPI の出力も Mojo から使える必要があります。現状: `mojo/` は参考の実装で、その段階 B と C のサーバーは試験的です。実際に動かしたものだけを「確認済み」と呼びます。11:30 まで確認なしで自動で続けます。

## 2026-11-25 追加: c2rust の配列と break / continue
`pl2pl c2rust` は、大きさが固定の配列(`int a[8] = {...};` や `double w[4];`。足りない初期値は0で埋めます)、添字での読み書き(`a[j + 1]` は `a[(j + 1) as usize]`)、`break;`、`continue;`、`while (1)`(`loop` になります)に対応しました。バブルソートと `while (1)` を使う見本を WSL の gcc と rustc でビルドし、出力が完全に一致しました(`1 2 3 4 5 7 8 9` / `6.00 12.00 9`)。単体試験56件が成功しています。まだのこと: ポインタ、構造体、2次元配列、関数への配列の受け渡し、整数と小数の自動の型変換(`k * 1.5` は `(double)k` と書く必要があります)。

## 2026-12-02 更新: BASIC、ワープロのファイル、s390x、Fortran
- `pl2pl basic2rust` は、行番号つきの BASIC(N88-BASIC・MSX-BASIC・富士通 F-BASIC に共通の基本部分)を Rust にします。1次元と2次元の配列(`DIM`)、`DATA` / `READ` / `RESTORE`、`DEF FN`、`INPUT`、`SWAP`、空白を詰めた書き方(`FORI=1TO3`)に対応します。`--dialect n88|fbasic|msx|hitachi` を付けると、機種固有の命令は変換せずに報告します。本物の BASIC との比較はまだです。
- ワープロのファイル: `pl2pl wp-backup` はファイルを1バイトも変えずに写して確かめます(`WP-MANIFEST.tsv` に SHA-256 の一覧)。`pl2pl wp-extract` はフロッピーの写し(FAT12、D88、`--fbasic` で富士通 F-BASIC のディスク)からファイルを取り出します。`pl2pl wp-text` は Shift_JIS の文章を UTF-8 にし、RTF(`--rtf`)と docx(`--docx`)を書き出し、RTF と docx を読み戻します。専用機(書院・OASYS・ルポ)独自の形式はまだ読めません。
- `pl2pl basic-detok --format msx` と F-BASIC の読み取りは、圧縮形式(中間コード)の BASIC ファイルを文章に戻します。実物のディスクの写しは未確認です。
- s390x(IBM Z、ビッグエンディアン)を QEMU で確認しました。`c2rust` の見本45本、`basic2rust` の出力、`f2rust`(17本中17本)、COBOL のクロスビルド(`CROSS=s390x-linux-gnu bash build.sh`、見本9本)は、すべて x86_64 の結果と一致しました。実機の IBM Z と z/OS は未確認です。
- `f2rust` は、刻み幅つきの DO、入れ子や0回のループ、`real` / `double precision` の出力、`**`、1次元と2次元の配列、`parameter`、整数と実数が混ざる式、組み込み関数、`do while`、`exit` / `cycle`、`logical` に対応しました。見本 f1〜f17 が gfortran と一致します。まだのこと: `character`、サブルーチンと関数、書式つき出力。
- 単体試験88件が成功しています。残り: N88-BASIC の圧縮形式ファイルの読み取り(命令の対応表と、実際に保存したファイルが必要です)。

## 2026-12-02 py2rust(Python から Rust)
- `pl2pl py2rust <dir> --out <dir>` を追加しました。簡単な Python を Rust にします(int/float/str、四則演算、print と f 文字列、if/elif/else、while/break/continue、`for … in range`、関数と再帰、リスト、文字列のリスト、整数を値にもつ辞書、try/except/finally/raise の例外、クラス、リストの引数と戻り値、キーワード引数、Rust の予約語のエスケープ、`math.sqrt/pi`)。見本 p1〜p23 は python3 の出力と一致します。まだのこと: 継承と文字列のメソッド(`TODO` の行として残します)。
- 制限: Python の整数に大きさの上限はありませんが、変換後のコードは `i64`(約 9.2×10^18 まで)を使うため、大きな階乗などは桁あふれします(今後 `i128` や多倍長で対応予定)。
- `f2rust`: 2次元の `where` と配列全体への代入(f63)が動くようになりました。残り: 3次元の `where`。
- `c2rust`: `va_copy` が動くようになりました(c_variadic5)。残り: `va_list` を `vprintf` などへ渡す形。

## 2026-12-05 COBOL からの変換先を選ぶ
`pl2pl web <dir> --backend <変換先> [--frontend <画面>] [--db <データベース>] --out <dir>` で選びます。どれも呼び出しの入口は Connect の1本(`POST /cobol_to.Program/Run`)で、REST は作りません。

| 変換先(`--backend`) | 画面(`--frontend`) | EXEC SQL(データベース)の扱い |
|---|---|---|
| `rust-axum` / `rust-poem` | `bootstrap-ts`・`rust-wasm`・`react-ts`・`none` | `--db` が SQLite・MySQL 系・PostgreSQL 系なら自動接続 |
| `rpoem` / `rporea` | `rust-wasm`・`none` | `--db` が SQLite・MySQL 系・PostgreSQL 系なら自動接続 |
| `fastapi` / `rfastapi` | `bootstrap-ts`・`react-ts`・`none` | `--db` を指定し、`DATABASE_URL` で接続 |
| `go` | `bootstrap-ts`・`none` | `--db` が SQLite・MySQL 系・PostgreSQL 系なら自動接続 |
| `java` | `none` | 接続先の登録を自分で書きます |
| `java-servlet` | `jsp`・`react-ts` | `--db` を指定し、`DB_URL` などで接続(JDBC) |
| `php` | `none`・`react-ts` | SQLite(環境変数 `COBOL_SQL_DB`) |
| `laravel` | `none`・`react-ts` | `--db` を指定し、`.env` の接続を使用 |

`--db` に指定できる名前: `mysql`・`mariadb`・`tidb`・`postgres`・`cockroachdb`・`yugabytedb`・`aruaru-db`・`redshift`・`sqlite`・`oracle`・`sqlserver`・`db2`・`snowflake`(`laravel` は `oracle`・`db2`・`snowflake` を除きます)。

**確認した範囲**: `fastapi`・`laravel`・`java-servlet` は、PostgreSQL・MySQL・MariaDB・CockroachDB・TiDB・YugabyteDB に実際につないで、SQL の見本8本(日付・日時・小数の列を含む)の一致を確かめました(自動試験の中の使い捨てのデータベース。失敗したときの番号は、Java だけがデータベース固有の値になります)。Rust と Go の出力も、同じ6種と SQLite で確かめています(`rust-axum` と `go` で確認。Rust と Go の PostgreSQL 系は、証明書を確かめる暗号化接続にも対応しています)。ほかのデータベースは、設定や部品を用意するところまでです。Go・PHP などほかの言語から Java や PHP への変換はまだできません。

## もっと知りたい方へ
[LANGUAGES.md](../../LANGUAGES.md)(言語の一覧)/ [COMBINATIONS.md](../../COMBINATIONS.md)(組み合わせ)/ [DESIGN.md](../../DESIGN.md)(作者が書いた設計)/ [components/README.md](../../../components/README.md)(いっしょに入る部品)。


## VPS · aruaru-db

VPS では aruaru-db のみを使用します。MongoDB は接続試験用に設定し、通常は停止しています。二重書き込みは無効です。

`--db aruaru-db` · `pgwire` · `127.0.0.1:5433`
