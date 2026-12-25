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
- Merging RMojo branch `rmojo-pycompat` into the RMojo default branch (owner's decision). Without it, pl2pl's `rmojo` IO mode fails on the default branch (`e704acb`: `read_utf8_or_ascii` undefined).
- Measured (2026-12-25, Mojo 1.2.0, median of 7, `scripts/bench-files.py`): `files()` now uses `sort` instead of insertion sort. Flat 10,000 files: Mojo 433.3 ms -> 132.8 ms (Rust 28.6 / 34.0 ms in the two runs); flat 1,000: 31.0 -> 29.8 ms; nested 10,000: 106.7 -> 104.6 ms. Mojo is still 3.9-7.8x slower than Rust.
- Measured (2026-12-25) with RMojo `rmojo-pycompat` `b5a7c61`: read 11, write 7, report 5 cases matched; permission denials confirmed.
- Measured (2026-12-25, with the sort change): full `cargo test --release --locked` exit 0, 0 failed.
- Measured (2026-12-25, `cf715ac`): full `cargo test --release --locked` on WSL Ubuntu-24.04: 317 passed, 0 failed. The .NET test needs `PATH=$HOME/.dotnet:$PATH DOTNET_ROOT=$HOME/.dotnet`.
## Working notes
- repo: pl2pl-resume-20261221182637 / branch: stars-loop-fix. Do not add untracked `.tmp-*` or `scripts/env-health.py`.
- Uncommitted lint cleanups (`src/cobol.rs`, `cs2rust.rs`, `f2c.rs`, `fs2rust.rs`, `go2rust.rs`, `js2rust.rs`, `py2rust.rs`) are left untouched for protection.
- The VPS has no pl2pl clone, so there is nothing to upload (not done).
- At or after 13:00: delete cron `41c31fd4` and finish.
## 2026-12-25 (Claude Code) Re-verification
- `scripts/mojo-diff.sh` with real Mojo 1.2.0: 7/7 samples match (a1_float, a2_array, a3_nested, b1_arith, b2_loops, b3_funcs, d1_struct).
- RMojo `rmojo-pycompat` is merged into RMojo main (9fcbd05); `PL2PL_MOJO_NATIVE_IO=rmojo` works there (read 11 / write 7 / report 5 matched). This replaces older notes saying the default branch lacks the functions.
- New `scripts/vps-upload.ps1` (`-HostName -User -KeyPath [-Destination] [-DryRun]`). No real VPS upload has been run.
