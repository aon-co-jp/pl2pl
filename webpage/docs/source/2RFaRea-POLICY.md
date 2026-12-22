# 2RFaRea · Buffer conversion · POLICY

Rust memory interoperability · [日本語](docs/memory/ja/POLICY.md) · [English](docs/memory/en/POLICY.md) · [العربية](docs/memory/ar/POLICY.md) · [فارسی](docs/memory/fa/POLICY.md) · [Українська](docs/memory/uk/POLICY.md) · [Español](docs/memory/es/POLICY.md) · [Français](docs/memory/fr/POLICY.md) · [Deutsch](docs/memory/de/POLICY.md) · [Português](docs/memory/pt/POLICY.md) · [Italiano](docs/memory/it/POLICY.md) · [简体中文](docs/memory/zh-CN/POLICY.md) · [繁體中文](docs/memory/zh-TW/POLICY.md) · [한국어](docs/memory/ko/POLICY.md) · [Русский](docs/memory/ru/POLICY.md) · [हिन्दी](docs/memory/hi/POLICY.md) · [Bahasa Indonesia](docs/memory/id/POLICY.md) · [Tiếng Việt](docs/memory/vi/POLICY.md) · [ไทย](docs/memory/th/POLICY.md) · [Türkçe](docs/memory/tr/POLICY.md) · [Polski](docs/memory/pl/POLICY.md) · [Nederlands](docs/memory/nl/POLICY.md) · [বাংলা](docs/memory/bn/POLICY.md) · [Svenska](docs/memory/sv/POLICY.md)


[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

Keep raw pointers out of the ABI. Reject conversions with unknown bounds. Verify official Mojo and RMojo independently.

RMojo-Memory

```text
rmem_alloc → rmem_write_u32_le → rmem_read_u32_le → rmem_free
rmem_memcpy(h, 1, h, 0, 3) → -4  (len = 4)
rmem_memmove(h, 1, h, 0, 3) → 0  (len = 4)
```
