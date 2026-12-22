<!-- memory-guides:start -->
**[Interoperability guides in 23 languages](0-LATEST-GUIDES.md)** · [README](docs/memory/en/README.md) · [PORTING](docs/memory/en/PORTING.md) · [AGENTS](docs/memory/en/AGENTS.md) · [POLICY](docs/memory/en/POLICY.md)

Recently updated guides · [All 92 guides by latest change](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[User guide, development and security](https://easy-web.tokyo/pl2pl/docs/2RFaRea-catalog.html)


# 2RFaRea

Rust memory interoperability · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


Read one little-endian unsigned 32-bit integer from standard input and emit a Rust program that renders its decimal value with [RFaRea](https://github.com/aon-co-jp/RFaRea). The default mode requires exactly four bytes.

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

The generated program needs the `rfarea` crate. Expected output is `305419896`.

## Reading a sequence

The input limit is 1 MiB including the header. Combine `i` or `u`, a width of 16, 32 or 64, and `le` or `be`. This example skips one byte and renders -32768 and 1.

```sh
printf '\000\200\000\000\001' | cargo run --quiet -- --batch --offset 1 --format i16be > sample.rs
```

## Reverse conversion

Compile the preceding example and convert its output back to binary. Supply one decimal integer per line, up to 4 MiB, using the original format. Skipped header bytes cannot be recovered.

```sh
git clone https://github.com/aon-co-jp/RFaRea.git
git -C RFaRea checkout e84ee272ab64fa921ab89c0ba4076020ddb695c7
cargo build --manifest-path RFaRea/Cargo.toml --locked --lib --no-default-features
rustc --edition=2021 sample.rs --extern rfarea=RFaRea/target/debug/librfarea.rlib -L dependency=RFaRea/target/debug/deps
./sample | cargo run --quiet -- --reverse --batch --format i16be > payload.bin
od -An -tx1 payload.bin
# 80 00 00 01
```
