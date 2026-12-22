# 2RFaRea · Buffer conversion · PORTING

Rust memory interoperability · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)


[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

Use memmove when ranges overlap. Compare both the bytes and the decoded value before and after porting.

2RFaRea

```text
78 56 34 12 → u32le → 305419896
80 00 00 01 → i16be → -32768, 1
-32768, 1 → --reverse --batch --format i16be → 80 00 00 01
```
