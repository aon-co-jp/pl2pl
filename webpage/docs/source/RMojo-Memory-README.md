<!-- memory-guides:start -->
**[Interoperability guides in 23 languages](0-LATEST-GUIDES.md)** · [README](docs/memory/en/README.md) · [PORTING](docs/memory/en/PORTING.md) · [AGENTS](docs/memory/en/AGENTS.md) · [POLICY](docs/memory/en/POLICY.md)

Recently updated guides · [All 92 guides by latest change](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[User guide, development and security](https://easy-web.tokyo/pl2pl/docs/RMojo-Memory-catalog.html)


# RMojo-Memory

[Calling from other languages](#using-rust-memory-operations-from-other-languages) · Rust memory interoperability · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


RMojo-Memory is a bounded Rust byte-buffer library with a stable, integer-handle C ABI. Programs exchange handles, offsets, values and lengths; they never pass raw caller pointers to Rust. pl2pl uses this ABI as the shared memory-operation model when lowering supported buffer programs between languages.

## Language routes

| Language | Binding path | Status |
|---|---|---|
| Rust | Native Rust API and C ABI | Implemented; tested |
| Python 3 | `rmem.py` / `ctypes` | Implemented; tested |
| RMojo | Built-in `rmem` module | Implemented; tested |
| Official Mojo | `rmem.mojo` / `OwnedDLHandle` | Executed with Modular Mojo 1.3.0 on Linux |
| C, C++ | `include/rmojo_memory.h` | Executed on Linux |
| VC++ | `include/rmojo_memory.h` | Header and example; MSVC runtime not verified |
| C# and F# | P/Invoke | Executed with .NET 8 on Linux |
| PHP | FFI | Executed with PHP FFI enabled |
| Perl | FFI::Platypus | Executed with FFI::Platypus installed |
| Ruby | Fiddle | Executed on Linux |
| COBOL | native `CALL` to exported C symbols | Executed with GnuCOBOL on Linux |
| Java 21 | FFM preview | Linux smoke test passed |
| Kotlin, Go, Swift, Objective-C, JavaScript, TypeScript, Dart, Julia, R, Lua, Fortran, Zig | JNI/JNA, cgo, C module, Node addon, FFI, `ccall`, ISO_C_BINDING or C ABI | ABI routes documented; adapters and runtime tests remain |

Adapters that call the shared library use the same Rust implementation. pl2pl's source-to-source conversion support is a separate, smaller subset; see [PORTING.md](PORTING.md). A binding existing does not imply that its compiler or generated converter output has been tested.

The shared-library smoke test ran in WSL Ubuntu 24.04. Official Mojo 1.3.0 loaded the Rust `cdylib` through `OwnedDLHandle` and printed `90`, `-1`, `120`, and `305419896`. Separately, the pl2pl two-input matrix executed successfully through Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, and GnuCOBOL. That matrix did not compile generated source with official Mojo. VC++, Go and the other listed ABI routes remain unverified.

## Operations and limits

- Allocate, free, fill, copy, overlap-safe move, lexicographic byte comparison and checked byte reads.
- Each buffer is at most 20,000,000 bytes; all live buffers total at most 64 MiB; at most 4,096 handles.
- `memcpy` rejects overlapping regions. Use `memmove` when regions can overlap.
- `memcmp` returns -1, 0 or 1; negative error codes are documented in `include/rmojo_memory.h`.
- `MaybeUninit`, raw-pointer APIs, `bytemuck` and `zerocopy` type casts are not exposed as unchecked foreign pointers. Use explicit initialized byte ranges and endian-aware serialization.
- Call `free` in a `finally`/scope guard when a language supports it.

## Build and test

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Build output: `target/release/librmojo_memory.so` (Linux/Android), `librmojo_memory.dylib` (macOS) or `rmojo_memory.dll` (Windows).

## README translations

This README is maintained in 20 languages: [English](README.md), [日本語](README.japan.md), [Español](README.es.md), [Français](README.fr.md), [Deutsch](README.de.md), [Português](README.pt.md), [Italiano](README.it.md), [简体中文](README.zh-CN.md), [繁體中文](README.zh-TW.md), [한국어](README.ko.md), [Русский](README.ru.md), [العربية](README.ar.md), [हिन्दी](README.hi.md), [Bahasa Indonesia](README.id.md), [Tiếng Việt](README.vi.md), [ไทย](README.th.md), [Türkçe](README.tr.md), [Polski](README.pl.md), [Nederlands](README.nl.md), [বাংলা](README.bn.md).

See [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) and [RESUME.md](RESUME.md) before extending bindings or converters.

## Using Rust memory operations from other languages

For a single four-byte read, the host language usually suffices. Call RMojo-Memory to reuse a Rust-owned buffer across operations. Each call checks bounds and locks the store. Copying a range in one call reduces crossings compared with reading one byte at a time.

| Language or runtime | Direct access to local bytes | Calling Rust |
| --- | --- | --- |
| RFastAPI and Python | Check for exactly four bytes, then use `int.from_bytes(data, "little")`. | Call the ctypes wrapper in rmem.py from a Python function. The example below releases on exceptions. We imported RFastAPI and called Rust in the same process. Server load was not tested. |
| RMojo | Use the built-in rmem module. | See examples/rmojo.mojo. Keep built-in handles separate from external library handles. |
| Official Mojo | Check array bounds before reading local data. | Memory in rmem.mojo loads the Rust library with OwnedDLHandle. examples/demo.mojo frees on success. Add cleanup on exceptions in production. |
| PHP | Decode four bytes with `unpack('V', $data)[1]`. | examples/php/smoke.php uses FFI::cdef and releases in finally. Enable FFI only in trusted environments. |
| Perl | Use `unpack('V', $data)`. | examples/perl/smoke.pl declares sint64 arguments and results with FFI::Platypus. |
| Java | Set ByteBuffer to LITTLE_ENDIAN and use Integer.toUnsignedLong. | examples/java/MemoryDemo.java uses the JDK 21 preview FFM API. Release the handle in finally before closing the arena. |
| C, C++, Ruby, C# and F# | Use local byte arrays or slices. | See include/rmojo_memory.h and the individual examples under examples/. C ABI parameters and results are signed 64-bit integers. |

Run these commands from the RMojo-Memory root on Linux. PHP and Perl print 65. Java prints 305419896. The Java test covers library calls. Java code generation by pl2pl remains unverified.

```sh
cargo build --release --locked
export RMEM_LIBRARY="$PWD/target/release/librmojo_memory.so"
php -d ffi.enable=1 examples/php/smoke.php
perl examples/perl/smoke.pl
javac --enable-preview --release 21 -d target examples/java/MemoryDemo.java
java --enable-preview --enable-native-access=ALL-UNNAMED -cp target MemoryDemo
```

Run Python in the same directory. Let the operator set the library path. Transfer values or bytes between processes and keep handles local.

```python
import rmem

def read_word():
    with rmem.buffer(4) as h:
        rmem.write_u32_le(h, 0, 305419896)
        return rmem.read_u32_le(h, 0)

print(read_word())
```

[RMojo-Memory examples](https://github.com/aon-co-jp/RMojo-Memory/tree/main/examples) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)
