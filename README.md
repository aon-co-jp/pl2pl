# pl2pl

Language-conversion tool written in Rust (e.g. `rust2mojo`, `c2rust`, `rust2c`, `rust2f`, `c2f`).
Full history of the previous README is kept in git; this file is a digest only. Details: `docs/DIGEST.md`.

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
- Mojo `files()` benchmark, an rmojo-mode specific test, full `cargo test`.