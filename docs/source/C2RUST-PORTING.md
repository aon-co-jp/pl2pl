# C to Rust migration policy

This policy applies to `c2rust` output and to Rust low-level memory code exposed to other languages.

## Migration stages

1. **Translate** supported syntax while preserving the source structure. Translation success is not a safety claim.
2. **Report uncertainty** for pointer bounds, array lengths, global state, lifetimes, aliasing, unions, macros, and implementation-defined C behavior. Keep unsupported constructs visible as `TODO(c2rust)`; do not silently guess.
3. **Cross-check behavior** by compiling and running original C and generated Rust against the same fixtures. Compare observable outputs and error cases before refactoring.
4. **Refine incrementally**: replace only proven pointer patterns with slices, vectors, ownership types, or checked handles. Re-run differential tests after each refinement.
5. **Review safety separately**: a compiling translation, a behaviorally matching translation, and memory-safe idiomatic Rust are three distinct outcomes. Never label the first two as the third.

## Memory operations and FFI

- Keep `memcpy` (non-overlapping precondition) distinct from `memmove` (overlap permitted); do not normalize one into the other.
- Translate only when buffer bounds and pointer validity are established. Otherwise preserve an explicit unsafe boundary and emit a review note.
- For cross-language low-level memory access, prefer the `RMojo-Memory` integer-handle ABI: every operation checks handle, offset, length, and overlap policy inside Rust. Do not export arbitrary Rust pointers or Rust-layout structs as a stable ABI.
- FFI examples are adapters, not proof of that language/runtime's availability or security. Record runtime, library build, target ABI, and test result separately.

## ABI and migration boundaries

Do not promise drop-in ABI replacement where the C project relies on compiler extensions, symbol aliases, packed layouts, custom global alignment, target-specific floating-point representation, or static-library/linker behavior. Keep a mixed C/Rust boundary with a narrow documented interface when whole-project conversion is not justified.

## Evidence and references

Record compiler versions, target triple, fixtures, commands, and differential results. Relevant background: [InfoQ, C2Rust lessons](https://www.infoq.com/jp/news/2020/09/c2rust-transpiler/); [BigGo, Automatic C-to-Rust Translation: Promises and Dangers](https://finance.biggo.jp/news/202511030804_Automatic_C_to_Rust_Translation_Debate); [C2Rust cross-check tutorial](https://github.com/immunant/c2rust/blob/master/docs/cross-check-tutorial.md).

## Verified in this workspace (2026-12-19)

`cargo test --locked --bin pl2pl`: 280 passed. `cargo test --locked --test c2rust_e2e -- --nocapture`: passed; gcc and rustc compiled and ran all 64 `tests/samples/c2rust/*.c` fixtures with matching stdout. The added `memcpy.c` fixture exercises the translated byte-copy path. This is fixture-level functional evidence, not a proof of memory safety or full C/ABI compatibility.
