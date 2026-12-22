<!-- memory-guides:start -->
**[23言語の相互変換ガイド](0-LATEST-GUIDES.md)** · [README](docs/memory/ja/README.md) · [PORTING](docs/memory/ja/PORTING.md) · [AGENTS](docs/memory/ja/AGENTS.md) · [POLICY](docs/memory/ja/POLICY.md)

最近更新されたガイド · [全92件を更新順で見る](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[操作説明書・開発編・セキュリティ](https://easy-web.tokyo/pl2pl/docs/2RFaRea-catalog.html)


# 2RFaRea

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


標準入力からリトルエンディアンの符号なし32ビット整数を1個読み取り、[RFaRea](https://github.com/aon-co-jp/RFaRea) で10進表示する Rust プログラムを生成します。既定の入力はちょうど4バイトです。

```sh
printf '\170\126\064\022' | cargo run --quiet > sample.rs
```

生成プログラムには `rfarea` クレートが必要です。実行結果は `305419896` です。

## 複数の値を読む

入力上限はヘッダーを含めて 1 MiB です。符号は `i` または `u`、幅は 16・32・64、バイト順は `le` または `be` を指定します。次の例は先頭1バイトを飛ばして -32768 と 1 を表示します。

```sh
printf '\000\200\000\000\001' | cargo run --quiet -- --batch --offset 1 --format i16be > sample.rs
```

## 逆変換

上の例で生成したコードをコンパイルし、実行結果をバイナリに戻します。入力は1行に10進整数1個、最大 4 MiB です。元の形式を指定してください。読み飛ばしたヘッダーは復元できません。

```sh
git clone https://github.com/aon-co-jp/RFaRea.git
git -C RFaRea checkout e84ee272ab64fa921ab89c0ba4076020ddb695c7
cargo build --manifest-path RFaRea/Cargo.toml --locked --lib --no-default-features
rustc --edition=2021 sample.rs --extern rfarea=RFaRea/target/debug/librfarea.rlib -L dependency=RFaRea/target/debug/deps
./sample | cargo run --quiet -- --reverse --batch --format i16be > payload.bin
od -An -tx1 payload.bin
# 80 00 00 01
```
