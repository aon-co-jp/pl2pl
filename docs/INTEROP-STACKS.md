# Embedded languages, framework combinations, and Rust memory interop

Research snapshot: 2026-12-19. This catalog distinguishes conversion of source code from invocation of existing compiled components. A source converter must not claim that it translated an embedded runtime or native dependency merely because it rewrote the host-language wrapper.

## Integration routes

| Host application | Existing Go component | Existing Rust component | Conversion rule |
|---|---|---|---|
| Java | Go `c-shared`/cgo behind a narrow C ABI, or a separately managed Connect/gRPC service; JNI/JNA glue is host-specific | `cdylib` with a versioned C ABI surface or a separate Connect/gRPC service; JNI/JNA glue is host-specific | Convert Java orchestration and adapters only when their syntax is supported. Keep the Go/Rust module as a dependency and report its ABI, build and runtime requirements. |
| PHP | FrankenPHP Go extension or a Go shared-library adapter; verify the selected PHP runtime and extension loader | `ext-php-rs` for a PHP-native extension, or PHP FFI to a C ABI library where FFI is enabled | Preserve PHP package/framework boundaries. Do not claim PHP hosting environments enable FFI by default. |
| Python | Go `c-shared` via a thin C ABI wrapper, or an isolated Connect/gRPC service | PyO3/maturin for Python-specific modules, or `ctypes`/CFFI to a stable C ABI | Keep the Python package API as a wrapper; test interpreter, wheel, OS and architecture separately. |
| Mojo / RMojo | Prefer a generated Connect/gRPC client for process isolation; direct C ABI adapters need separate Mojo and RMojo tests | The `RMojo-Memory` integer-handle C ABI is the shared low-level route; official Mojo's `OwnedDLHandle` and RMojo's native implementation are distinct routes | Do not infer official Mojo compatibility from RMojo, or the reverse. |

Go and Rust sources found inside a Java, PHP or Python project are treated as native/dependent components. The initial migration report must identify them from build manifests and bridge markers (for example `go.mod`, `cgo`, `Cargo.toml`, `JNI`, `FFI`, `ctypes`, extension declarations), preserve their invocation boundary, and mark any unknown ABI as unresolved. Never translate a native binary by rewriting its host-language call site.

## Target application stacks

Choose one primary server framework per service. Separate services may use different frameworks if they have clear ownership and communicate through ConnectRPC/gRPC, GraphQL Federation, or events. This avoids accidental double servers and ambiguous route ownership.

| Stack | Role and viable boundary | Constraints to report |
|---|---|---|
| Python + Django | Python web application; keep Django settings, middleware, ORM and WSGI/ASGI behavior in the Django adapter | Django is not interchangeable with FastAPI route semantics. Existing Django conversion is subset-based. |
| Python + FastAPI | Python ASGI server application; generated Connect/gRPC clients can call other services | Preserve dependencies, Pydantic models, middleware and async behavior only when tested. |
| Python + RFastAPI | Python-compatible authoring surface with a Rust server/runtime | Report the exact verified FastAPI parity subset; do not assume all ASGI/Python packages work. |
| Mojo + RFaRea | Mojo UI/client using RFaRea's GraphQL operations and composition facilities | RFaRea is not a backend server. Official Mojo compiler and target ABI need their own tests. |
| RMojo + RFastAPI | RMojo application code with RFastAPI runtime where the Python-compatible boundary is verified; otherwise use Connect/gRPC | RMojo Python syntax support is a subset. Do not infer CPython package compatibility. |
| Mojo + RFaRea / RMojo + RFaRea | Client-side GraphQL composition through persisted/trusted operations | Treat official Mojo and RMojo as separate targets; no REST API is introduced. |
| Rust + Axum / Rust + Poem | Choose Axum or Poem as the service's Rust HTTP framework | Do not layer both into one server without an explicit adapter boundary. External requirements may dictate HTTP protocols, but new internal REST APIs are out of scope. |
| Rust + RPoem | RPoem provides its Poem-compatible Rust server ecosystem | Compatibility is project- and feature-specific; verify against upstream Poem tests. |
| Rust + RPoRea | RPoRea composes RPoem and Reaxt for an integrated Rust web stack | Use GraphQL Federation/Connect/gRPC at service boundaries. Verify each bundled sibling dependency. |

Node.js is a runtime; NestJS is a server framework. Django, FastAPI, RFastAPI, Axum, Poem, RPoem and RPoRea are alternative service choices, not a list of frameworks to stack into one application. Reaxt/RFaRea client composition is a separate layer from a server framework.

## Shared Rust low-memory operations

Foreign code calls `RMojo-Memory` through an integer-handle C ABI. Pass handles, offsets, lengths and scalar values; never expose Rust `Vec` pointers or Rust-layout structs as a cross-language contract. Rust checks handle validity, integer conversion and ranges. `memcpy` rejects overlapping ranges; use `memmove` when overlap is intended. `MaybeUninit`, arbitrary pointer arithmetic, `bytemuck` and `zerocopy` layouts are not inferred from foreign source.

The present `pl2pl portable` memory subset has canonical routes for RMojo, Python, Rust, C, C++, C#, F#, PHP, Perl, Ruby and a separate COBOL adapter. A route round trip does not prove that its compiler/runtime works. Each native binding has its own status below.

## Verified here (2026-12-19)

- 280 pl2pl unit tests passed; the C-to-Rust gcc/rustc differential test passed for all 64 C fixtures, including the added `memcpy.c` case.
- The memory snippet converter passed all 11 × 11 directed route conversions for each of two inputs (242 directed conversions total), with round trips back to the source.
- Both inputs executed with matching numeric output through Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby and GnuCOBOL. COBOL's signed fixed-width display was normalized to integer values for comparison; its text formatting is different.
- A separate WSL smoke run with Modular Mojo 1.3.0 loaded `RMojo-Memory` through `OwnedDLHandle` and exercised the sample, but the `pl2pl`-generated Mojo source was not compiled by the official compiler. Java, Go, Django/FastAPI app builds, Axum/Poem/RPoem/RPoRea server parity, Android, macOS and iOS were not tested by this matrix. Passing snippet-level FFI checks does not establish full application or platform compatibility.

## Research references

- [Go calling Java through JNI (jnigi)](https://github.com/timob/jnigi)
- [PHP Go extension using FrankenPHP](https://github.com/php/frankenphp/blob/main/docs/extensions.md)
- [PHP calling Go via shared libraries (php-go)](https://github.com/arnaud-lb/php-go)
- [Rust PHP extensions (ext-php-rs)](https://github.com/extphprs/ext-php-rs)
- [GnuCOBOL static and dynamic CALL rules](https://gnucobol.sourceforge.io/doc/gnucobol.html)
- [C2Rust migration lessons (InfoQ)](https://www.infoq.com/jp/news/2020/09/c2rust-transpiler/)
- [Automatic C-to-Rust Translation: Promises and Dangers (BigGo)](https://finance.biggo.jp/news/202511030804_Automatic_C_to_Rust_Translation_Debate)
