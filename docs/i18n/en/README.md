> Note: the Japanese README.md in the repository root is the original. This English version uses plain words. It was translated by AI and then reviewed by AI for natural English. A human native speaker has not checked it yet.

English | [日本語](../ja/README.md)

# pl2pl

## What is pl2pl?
Programs are written in many "languages" (programming languages).
**pl2pl is a tool that rewrites a program from one language into another.**
For example, it can change a website made with PHP (Laravel) into a website made with Python (FastAPI).
It works on Windows, Linux and Mac (version 0.1.0, still being built).

- You install it on your computer. The website only has guides and downloads → <https://easy-web.tokyo/pl2pl/>
- If pl2pl cannot rewrite something, it does not hide it. It leaves a `TODO` (a note for later) and tells you why in a report.
- Our goal: to rewrite between as many well-known languages as we can.

## What it can do now
| Command | What it does |
|---|---|
| `pl2pl php` | PHP (Laravel / Symfony) → FastAPI. More in [PHP.md](../../PHP.md) (Japanese) |
| `pl2pl web` | Looks inside a folder, spots Java, COBOL, PHP and Flask/Django, and hands each one to the right tool |
| `pl2pl ir` | (a test version) Puts the "routes" of PHP, Python and Java into one shape, then makes JSON, OpenAPI or a FastAPI starter. The PHP conversion also loads types, function bodies, models, middleware and templates into this shape before writing |
| `pl2pl watch` | Finds new versions of languages and tools, and catches up by itself |
| `pl2pl cobol` | COBOL + JCL → GnuCOBOL (Linux) |
| `pl2pl omp` / `kokkos` / `gpu` | Makes C/C++ loops run faster (gpu is a test version) |
| `pl2pl cport` | Makes C code for UNIX run on both Windows and Linux |
| `pl2pl pyhpc` | Makes Python math faster with Numba |
| `pl2pl llm setup` | Installs the AI helper (aruaru-llm). We have not checked the real install yet |

## Catching up with new versions by itself
We run `pl2pl watch` every night and every morning.
1. It checks if new versions of languages and tools are out (the list is in `registry/ecosystem.toml`).
2. It tests with the new version. If the tests pass, it updates the "supported version" by itself.
3. If they fail, version-control (with help from AI) tries to fix it.
4. If it still cannot be fixed, it sends a message to the saved e-mail addresses and LINE.

Please note: for laravel, symfony, flask, django and some others, it only says "a new version is out" for now.
On GitHub, tests with the newest versions also run by themselves every night and every morning.

## How to use it
```
pl2pl php ./myapp --out ./out
pl2pl web ./project --target fastapi --out ./out
pl2pl ir ./project --out ./out --format openapi
```

## Good to know
- pl2pl is careful. If something looks risky, it leaves it as it is and tells you why. We cannot promise speed.
- We have only tested small samples. We have not tried big, real programs yet.

## What comes next
- Put types and function bodies into the shared shape too, and send the FastAPI output through it.
- PHP: Blade parts that are written as classes.
- Check real e-mail alerts and automatic fixing by AI.
- Check running on the GPU (open-cuda / open-directx).

## What's new in v0.2.0
- Pick your own mix: `pl2pl web <dir> --backend <rust-axum|rust-poem|fastapi|rfastapi|rpoem|rporea> [--frontend bootstrap-ts|rust-wasm|none] [--db none|mysql|mariadb|postgres|sqlite] --out <dir>`. COBOL is rewritten; C, C++ and Fortran keep running as they are and the web calls them.
- `pl2pl c2rust` (simple C and C++) and `pl2pl f2rust` (simple Fortran) write Rust. `pl2pl cobol --os <linux|macos|unix|windows>` makes a build script for GnuCOBOL.

## What's new in v0.2.1 (2026-11-20)
- Pick `rpoem` / `rporea` in `pl2pl web --backend` and it shows notices (Japanese and English): RPoem already includes Tauri-compatible and WunderGraph Cosmo-compatible features, tokio and WASM, so do not pick those; HTML5 and CSS3 are used but kept small; JavaScript, TypeScript, Node.js and REST are not used by design. Things added with `--also` that are already included are declined (exit code 2); things included but not yet mature stay selectable, with a caution.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` judges that maturity by running probe tests (ledger: `registry/maturity.toml`). The AI opinion from aruaru-llm never changes the verdict by itself.
- With stacks other than RPoem / RPoRea, `--also nodejs` (or `next.js`) is accepted with a notice: we do not impose our no-Node.js policy, but we do not recommend it. Alternatives for the chosen language are listed (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js, and others we have not verified).
- Sister repositories developed together: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js and pl2pl. When one changes, the others are checked the same day.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` and `webpage/info.html` explain the design principles of RPoRea / RPoem with pros and cons in 11 languages.
- The original `COBOL_to` / `Java_to` are kept (not deleted); the merged copies in `converters/` gave identical output.

## What's new (2026-11-22 to 2026-11-23)
- COBOL (`converters/cobol_to`): added `SORT` (`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), `MERGE`, `SEARCH` / `SEARCH ALL`, and `INSPECT ... LEADING` / `CHARACTERS`. `COMP-3` and `COMP` usages are now read.
- Embedded SQL: `EXEC SQL` (cursors, `FETCH`, `SELECT ... INTO`), `WHENEVER`, indicator variables (including the `INDICATOR` keyword form), `SQLSTATE`, `EXECUTE IMMEDIATE`, and `PREPARE` / `EXECUTE ... USING`. The generated Python was really run; the Rust side is checked only with a fake handler.
- `EXEC CICS` (minimal): `SEND TEXT` shows text, and `RETURN` / `ABEND` end the program. Other commands stay as a `TODO`. BMS maps are not reproduced.
- Java (`converters/java_to`): method references, `Comparator`, `Collectors`, and anonymous classes (every method is kept). On the Rust side, List operations (`Vec`, `push`, index access, `for`) work, and the generated Rust passes `cargo check` for spring, jaxrs, servlet and spark.
- Trial on Spring PetClinic REST (a project that starts from OpenAPI): routes found went from 1 to 37; the generated Python has 0 syntax errors; derived queries (`Or`, `Like`, comparisons, `OrderBy` and so on) run on an in-memory repository; the app can be imported (41 routes); and `this.field` names now match, so a call goes controller → service → repository.
- Still open: repository and MapStruct mapper generation (calls stop at a `TODO`), a real database, a real run of the generated FastAPI, CICS maps and files, and Rust bodies with Map or Stream. pl2pl tests: 55 pass.

## 2026-11-25 Status and open items

Status: a tool that rewrites old programs (COBOL, C, C++, Fortran, Java and more) into the language and framework you choose. Recently it took in Java_to's PetClinic support (ResponseEntity, Mapper, parent data classes), and the translated docs were synced. Open: checks on a real Mac and iPhone (we have no such devices here). Translations: AI-translated (other than ja/en); not yet checked by native speakers.

<!-- directive-20261125-1130 -->
## 2026-11-25 Directive (no need to ask until 11:30)

Until 2026-11-25 11:30, carry unfinished work through to completion automatically, without asking. Even if demand looks low, or a large rewrite from scratch is needed, do not use a different approach instead; do the real work. These are developed together: COBOL_to, Java_to, RFastAPI, 2RFastAPI (converts other languages and frameworks to RFastAPI-compatible code; Node.js and TypeScript are an optional exception, and choosing neither is allowed), RMojo, RPoRea (RPoem and Reaxt integrated), 2RPoRea (converts other languages and frameworks to RPoRea) and Reaxt (React + Next.js + Nuxt.js + Nest.js integrated). When one changes, check the others, and update README, CLAUDE, PORTING and POLICY in Japanese and English on the same day.

<!-- directive-20261125-mojo -->
## 2026-11-25 Addendum: RFastAPI must be usable from Mojo

RFastAPI keeps the **specification of being usable from Mojo** (Python syntax, Rust core, Mojo support). On Windows, the real Mojo in WSL is driven through RMojo's `compat/wsl-bridge`. The output of 2RFastAPI must be usable from Mojo too. Current state: `mojo/` is a reference implementation, and its stage B and C servers are experimental. Only what was actually run is called "verified". Continue automatically without asking until 11:30.

## 2026-11-25 Addendum: c2rust, arrays and break/continue

`pl2pl c2rust` now handles fixed-size arrays (`int a[8] = {...};` and `double w[4];`; missing initial values are filled with 0), reading and writing by index (`a[j + 1]` becomes `a[(j + 1) as usize]`), `break;`, `continue;`, and `while (1)` as `loop`. A sample with bubble sort and `while (1)` was built with gcc and rustc in WSL, and the outputs match exactly (`1 2 3 4 5 7 8 9` / `6.00 12.00 9`). 56 unit tests pass. Not yet: pointers, structs, 2-D arrays, passing arrays to functions, and implicit conversion between int and float (`k * 1.5` must be written with `(double)k`).

## 2026-12-02 Update: BASIC, word-processor files, s390x, Fortran

- `pl2pl basic2rust` turns line-numbered BASIC (the common core of N88-BASIC, MSX-BASIC and Fujitsu F-BASIC) into Rust. It handles 1-D and 2-D arrays (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP`, and programs written without spaces (`FORI=1TO3`). `--dialect n88|fbasic|msx|hitachi` reports model-specific statements instead of converting them. Not checked against a real BASIC yet.
- Word-processor files: `pl2pl wp-backup` copies files byte for byte and checks them (SHA-256 list in `WP-MANIFEST.tsv`). `pl2pl wp-extract` takes files out of floppy images (FAT12, D88, and Fujitsu F-BASIC disks with `--fbasic`). `pl2pl wp-text` turns Shift_JIS text into UTF-8, writes RTF (`--rtf`) and docx (`--docx`), and reads RTF and docx back. The own formats of dedicated machines (Shoin, OASYS, Rupo) are not read yet.
- `pl2pl basic-detok --format msx` and the F-BASIC reader turn tokenized BASIC files back into text. Real disk images are not tested yet.
- s390x (IBM Z, big-endian) was checked under QEMU: 45 `c2rust` samples, `basic2rust` outputs, `f2rust` (17 of 17) and the COBOL cross-build (`CROSS=s390x-linux-gnu bash build.sh`, 9 samples) all match the x86_64 results. Real IBM Z hardware and z/OS are not checked.
- `f2rust` now handles DO with a step, nested and zero-trip loops, `real` / `double precision` output, `**`, 1-D and 2-D arrays, `parameter`, mixed real / integer expressions, intrinsic functions, `do while`, `exit` / `cycle` and `logical`. Samples f1 to f17 match gfortran. Not yet: `character`, subroutines and functions, formatted output.
- 88 unit tests pass. Still open: the N88-BASIC tokenized-file reader (needs a token table and real saved files).


## 2026-12-02 py2rust (Python to Rust)

- Added `pl2pl py2rust <dir> --out <dir>`: simple Python to Rust (int/float/str, arithmetic, print and f-strings, if/elif/else, while/break/continue, `for … in range`, functions and recursion, lists, string lists, dicts with integer values, exceptions with try/except/finally/raise, classes, lists as parameters and return values, keyword arguments, escaping of Rust reserved words, `math.sqrt/pi`). Samples p1 to p23 match the python3 output. Not yet: inheritance and string methods (left as TODO lines).
- Limit: Python integers have no size limit, but the converted code uses `i64` (up to about 9.2×10^18), so large values such as big factorials overflow (`i128` or bignums later).
- `f2rust`: 2-D `where` and whole-array assignment (f63) now work. Still open: 3-D `where`.
- `c2rust`: `va_copy` now works (c_variadic5). Still open: passing a `va_list` to `vprintf` and similar functions.

## 2026-12-05 Choosing the target for COBOL
Choose with `pl2pl web <dir> --backend <target> [--frontend <page>] [--db <database>] --out <dir>`. Every target has one Connect entry (`POST /cobol_to.Program/Run`) and no REST.

| Target (`--backend`) | Page (`--frontend`) | EXEC SQL (database) |
|---|---|---|
| `rust-axum` / `rust-poem` | `bootstrap-ts`, `rust-wasm`, `react-ts`, `none` | Connected automatically when `--db` is SQLite, a MySQL-family or a PostgreSQL-family database |
| `rpoem` / `rporea` | `rust-wasm`, `none` | Connected automatically when `--db` is SQLite, a MySQL-family or a PostgreSQL-family database |
| `fastapi` / `rfastapi` | `bootstrap-ts`, `react-ts`, `none` | Give `--db`, then connect with `DATABASE_URL` |
| `go` | `bootstrap-ts`, `none` | Connected automatically when `--db` is SQLite, a MySQL-family or a PostgreSQL-family database |
| `java` | `none` | You write the connection yourself |
| `java-servlet` | `jsp`, `react-ts` | Give `--db`, then connect with `DB_URL` and friends (JDBC) |
| `php` | `none`, `react-ts` | SQLite (environment variable `COBOL_SQL_DB`) |
| `laravel` | `none`, `react-ts` | Give `--db`, then it uses the connection in `.env` |

Names for `--db`: `mysql`, `mariadb`, `tidb`, `postgres`, `cockroachdb`, `yugabytedb`, `aruaru-db`, `redshift`, `sqlite`, `oracle`, `sqlserver`, `db2`, `snowflake` (`laravel` does not take `oracle`, `db2` or `snowflake`).

**What we checked**: `fastapi`, `laravel` and `java-servlet` were run against real PostgreSQL, MySQL, MariaDB, CockroachDB, TiDB and YugabyteDB, and 8 SQL samples (including date, timestamp and decimal columns) matched (throwaway databases inside automated tests; on failure only Java reports the database vendor error number). Rust and Go output is checked on the same six and on SQLite (with `rust-axum` and `go`; Rust and Go also support certificate-verified TLS on the PostgreSQL family). For the other databases we only prepare settings and parts. Converting from other languages, such as Go or PHP, into Java or PHP is not possible yet.

## Learn more
[LANGUAGES.md](../../LANGUAGES.md) (list of languages) / [COMBINATIONS.md](../../COMBINATIONS.md) (combinations) / [DESIGN.md](../../DESIGN.md) (the design, written by the owner) / [components/README.md](../../../components/README.md) (parts that come with it). These files are in Japanese.


## VPS · aruaru-db

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and normally stays stopped. Dual writes are disabled.

`--db aruaru-db` · `pgwire` · `127.0.0.1:5433`
