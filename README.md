# pl2pl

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
- Mojo `files()` benchmark, an rmojo-mode specific test.
- Measured (2026-12-25, `cf715ac`): full `cargo test --release --locked` on WSL Ubuntu-24.04: 317 passed, 0 failed. The .NET test needs `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`.
## Working notes
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix. Do not add untracked `.tmp-*` or `scripts/env-health.py`.
- Uncommitted lint cleanups (`src/cobol.rs`, `cs2rust.rs`, `f2c.rs`, `fs2rust.rs`, `go2rust.rs`, `js2rust.rs`, `py2rust.rs`) are left untouched for protection.
- The VPS has no pl2pl clone, so there is nothing to upload (not done).
- At or after 13:00: delete cron `41c31fd4` and finish.