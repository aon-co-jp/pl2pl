# 変換元候補の一覧 / Source candidates (2026-11-18)
知識に基づく一覧(検索で最新性は未検証)。向き = サーバー側ルート中心の変換に向くか(◎ 向く / ○ 可 / △ 難 / ✕ 不向き)。
*Compiled from knowledge, not freshly searched. Fit = suitability for route-centred server conversion.*

## 0. 利用者が想定した変換元 / Sources the owner proposed
HTML5, CSS3, JavaScript, TypeScript, jQuery, WunderGraph Cosmo, React, Next.js, Nuxt.js, Bootstrap, Access, Access VBA, VB, VB.net, C, C++, VC++, C#.net, F#, F#.net, COBOL, PHP, Python, Java, Ruby, MySQL, MariaDB, Oracle, Snowflake, CockroachDB, aruaru-db.
注 / Note: WunderGraph Cosmo は言語ではなくルーター(変換元というより接続先の可能性、要確認)。Access は DB・画面・VBA が一体。/ Cosmo is a router, not a language; Access mixes DB, UI and VBA.

## A. 既出言語のフレームワーク / Frameworks of the named languages
| 言語 Language | フレームワーク Frameworks | 向き Fit |
|---|---|---|
| PHP | Laravel, Symfony, CakePHP, CodeIgniter, Yii, Slim, Lumen, Laminas, FuelPHP, WordPress plugins | ◎ |
| Ruby | Rails, Sinatra, Hanami, Padrino, Grape, Roda | ◎ |
| C# / VB.NET | ASP.NET Core (MVC/Minimal API/Web API), ASP.NET Web Forms, Nancy, ServiceStack | ◎ (Web Forms = UI) |
| Python | Flask, Django(DRF), FastAPI, Tornado, Pyramid, Bottle, Falcon, Sanic, aiohttp, Starlette, Litestar | ◎ (Flask/Django/FastAPI done by 2FastAPI etc.) |
| JS/TS server | Express, Koa, Fastify, NestJS, Hapi, AdonisJS, Sails, LoopBack, tRPC, Hono, Elysia | ◎ |
| C/C++ | Drogon, Crow, Pistache, Oat++, CppCMS, Wt, Qt(UI) | ○ |
| Java | Spring, JAX-RS, Servlet, Spark, Javalin… (Java_to, 58 entries) | ◎ done |
| COBOL | COBOL_to | done (minimal) |

## B. 他の主要言語 / Other major languages
| 言語 | フレームワーク | 向き |
|---|---|---|
| Go | Gin, Echo, Fiber, Chi, Beego, Buffalo, gorilla/mux | ◎ |
| Rust | Actix-web, Axum, Rocket, Warp, Poem (target), Loco | △ (same family as targets) |
| Kotlin | Ktor, Spring, Micronaut, http4k, Javalin | ◎ |
| Scala | Play, Akka HTTP, http4s, Finatra, Scalatra, ZIO HTTP | ○ |
| Groovy | Grails, Ratpack, Micronaut | ○ |
| Swift | Vapor, Hummingbird | ○ |
| Dart | Shelf, Dart Frog, Serverpod | ○ |
| Elixir | Phoenix, Plug, Ash | ○ |
| Erlang | Cowboy, Nitrogen | △ |
| Clojure | Ring, Compojure, Pedestal, Luminus | △ |
| Haskell | Yesod, Servant, Scotty, IHP | △ |
| OCaml | Dream, Opium | △ |
| Perl | Mojolicious, Catalyst, Dancer2 | ○ |
| Lua | OpenResty, Lapis | △ |
| R / Julia | Plumber, Shiny / Genie.jl | △ |
| Zig / Nim / Crystal | Zap / Jester / Kemal, Lucky | △ |
| Delphi / Pascal | VCL(UI), Horse | △ |
| Ada | AWS | △ |
| Fortran | (no web framework; main source for supercomputer numerical code, added to the main languages 2026-11-18) | ✕ for routes / ◎ as porting source |

## C. レガシー・業務系 / Legacy and business
RPG (IBM i) ○, PL/I ○, JCL △ (batch definitions), ABAP (SAP) △, Natural/Adabas △, PowerBuilder △, Visual FoxPro △, Smalltalk △, Excel VBA / Google Apps Script △.

## D. DB / SQL(別のIRが必要 / needs its own IR)
PostgreSQL, SQLite, SQL Server (T-SQL), DB2, Teradata, BigQuery, Redshift, PL/SQL, PL/pgSQL, MongoDB (MQL), Redis, Cassandra (CQL), DynamoDB, Neo4j (Cypher), Elasticsearch, ClickHouse, TiDB, Vitess, OceanBase (+ the owner's list: MySQL, MariaDB, Oracle, Snowflake, CockroachDB, aruaru-db).

## E. 画面側(別のIRが必要 / needs its own IR; target = RPoem Rust→WASM)
- UI frameworks: Angular, Vue, Svelte, SvelteKit, Solid, Qwik, Astro, Remix, Gatsby, Preact, Ember, Backbone, AngularJS (+ owner's list: React, Next.js, Nuxt.js, jQuery).
- Styling: Tailwind, Sass/Less, Bulma, Foundation, Material UI (+ Bootstrap, CSS3).
- Obsolete: Flash/ActionScript, Silverlight, Java Applet, ActiveX.
- Mobile/desktop: React Native, Flutter, Xamarin/.NET MAUI, Ionic/Cordova, Electron, Tauri, WPF, WinForms, Swing, Android (Kotlin/Java), iOS (Swift/Objective-C).
- Templates: Jinja2, Blade, ERB, Twig, Handlebars, Thymeleaf, Razor.

## F. その他 / Other
GraphQL (Apollo, Hasura), gRPC/protobuf, SOAP/WSDL, OpenAPI (spec → code), Terraform/Ansible, shell, PowerShell, Mojo (RMojo is a sibling).

## 最初の候補 / Candidate for the first one (suggestion, undecided)
PHP (same four targets as existing tools, plenty of real projects, legacy demand in Japan, a third language to extract a shared IR). Runners-up: Go or Kotlin (route-centred); SQL dialects → aruaru-db as a separate line.

## G. スパコン・HPC(Fortran 以外) / Supercomputer / HPC beyond Fortran (2026-11-18)
知識に基づく一覧(最新性は未検証)。変換元にも変換先にもなりうる。*Knowledge-based, not freshly verified; usable as source or target.*

| 区分 Kind | 言語・モデル Languages / models |
|---|---|
| 汎用言語 General | C, C++ (主力 / the mainstay), Python (NumPy, SciPy, mpi4py, Dask), Julia, Rust (増加中 / growing), Java (限定的 / limited), R, MATLAB/Octave, Mojo (新興 / emerging) |
| 分散メモリ Distributed | MPI, OpenSHMEM, Global Arrays, Charm++ |
| 共有メモリ・指示行 Shared memory / directives | OpenMP (offload を含む / incl. offload), OpenACC, Intel TBB, Cilk |
| GPU・アクセラレータ | CUDA, HIP (ROCm), SYCL / oneAPI DPC++, OpenCL, Triton, Thrust, Halide |
| 性能可搬層 Portability layers | Kokkos, RAJA, Legion, HPX, StarPU, PaRSEC |
| PGAS 系 | Chapel, UPC / UPC++, X10, Titanium, Coarray Fortran, XcalableMP(日本発 / from Japan) |
| 歴史的 Historical | High Performance Fortran (HPF, 地球シミュレータ世代 / Earth Simulator era), Fortran 77 |
| Python 系の並列 | Legate / cuNumeric, JAX, Numba |
| ジョブ・環境 Jobs and environment | Slurm, PBS, LSF, Flux, Spack, EasyBuild, Apptainer, CMake, 環境モジュール / environment modules |

注 / Note: 日本の京・富岳系(Fujitsu コンパイラ、A64FX/ARM SVE)、地球シミュレータ系(NEC SX、ベクトル化指示行)は機種固有の指示行があり、一般のモデルとは別扱いが要る可能性(要調査・未検証)。


## 2026-12-19 · Portable calculator / 軽量計算器

The portable calculator now supports 25 canonical formats including Gleam, Nim, Crystal, Julia and TypeScript. It handles one integer x, initialization, addition, subtraction and printing. All 600 directed pairs passed offline round trips. This does not establish general language or framework compatibility.

軽量計算器は Gleam、Nim、Crystal、Julia、TypeScript を含む25言語の定型構文に対応します。整数変数 x 1個の初期化、加減算、表示が対象です。異なる言語間の600方向でオフライン往復試験に合格しました。言語全体やフレームワークの互換性は未確認です。

[Evidence / 根拠](RESEARCH.md)

## 35 portable targets / 軽量版35言語

The portable calculator handles one integer in 35 languages. The ten new targets are Tcl, Raku, Racket, AWK, Bash, bc, fish, Scheme (Guile), OCaml and Forth (Gforth). All ten printed 42, -8 and 0. The separate heading converter supports 30 exact templates with one plain string title. Each rendered correctly in Edge. Raw HTML bindings and unsupported expressions are rejected.

軽量計算器は整数変数1個を35言語で扱います。追加した Tcl、Raku、Racket、AWK、Bash、bc、fish、Scheme（Guile）、OCaml、Forth（Gforth）はすべて 42、-8、0 を出力しました。別機能の見出し変換は通常の文字列 title を1個使う30種類の定型テンプレートに対応し、全形式の描画をEdgeで確認しました。生HTMLの挿入や未対応の式は拒否します。
