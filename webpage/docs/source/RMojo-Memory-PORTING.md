# Porting and pl2pl coverage

Rust memory interoperability · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)


## Shared contract

The canonical operations are allocate, fill, non-overlapping copy, overlap-safe move, unsigned lexicographic compare, byte read, and little-endian `u32` read/write. Python `bytearray` and Rust `Vec<u8>` targets use native checked operations. RMojo calls its built-in `rmem` module. Foreign-language adapters use the integer-only C ABI.

## Converter status

| Route | Status |
|---|---|
| RMojo ↔ Python ↔ safe Rust slices | Two-input conversion and execution matrix passed |
| Rust `write_bytes`, `copy_nonoverlapping`, `copy` | Only the exact bounded canonical spellings in `pl2pl-fix/src/memport.rs` are recognized and lowered to checked operations |
| C, C++, C#, F#, PHP, Perl, Ruby, GnuCOBOL | Two-input pl2pl conversion and runtime matrix passed on WSL Ubuntu 24.04 using the integer-only C ABI |
| Official Mojo | `RMojo-Memory/examples/demo.mojo` passed with Modular Mojo 1.3.0 and `OwnedDLHandle`; generated pl2pl Mojo was not run with the official compiler |
| VC++, Java, Go and other listed ABI routes | Examples or route notes only; compiler/runtime tests remain |
| `MaybeUninit`, arbitrary pointer arithmetic, `bytemuck`/`zerocopy` casts | Rejected unless a future rule proves initialization, bounds, layout and endian equivalence |

## Checks

Run `cargo test --locked --bin pl2pl` in `pl2pl-fix`, then `python tests/test_buffers.py <pl2pl-binary> <rmojo-binary>`. The latter compiles Rust output and compares executions for every available route. A converter test alone does not verify an external compiler or shared-library deployment.

The verified matrix used two inputs and compared output from each available runtime. COBOL output was normalized to integers because its signed fixed-width display differs. Separately, the official Mojo example loaded the Rust shared library and printed `90`, `-1`, `120`, and `305419896`. Neither check establishes complete language or platform compatibility.

## 移植とpl2plの対応範囲

### 共通契約

標準操作は、確保、値での充填、重複しないコピー、重複可能な移動、符号なし辞書順比較、1バイト読み出し、リトルエンディアン`u32`読み書きです。Pythonの`bytearray`とRustの`Vec<u8>`は境界検査付きネイティブ操作を使い、RMojoは組み込み`rmem`モジュールを呼びます。その他の言語バインディングは整数だけを受け取るC ABIを使います。

### 変換器の状況

| 経路 | 状況 |
|---|---|
| RMojo ↔ Python ↔ 安全なRustスライス | 変換・実行試験あり |
| Rustの`write_bytes`、`copy_nonoverlapping`、`copy` | `pl2pl-fix/src/memport.rs`にある限定された標準表記のみ認識し、境界検査付き操作へ変換 |
| PHP、Perl、Ruby、COBOL、C、C++、VC++、C#、F# | C ABIバインディング例を整備中。往復変換・実行試験が通るまでは変換対応を主張しない |
| `MaybeUninit`、任意のポインター演算、`bytemuck`／`zerocopy`キャスト | 初期化、境界、レイアウト、エンディアンの同値性を証明できない限り拒否 |

### 確認方法

`pl2pl-fix`で`cargo test --locked --bin pl2pl`を実行し、続いて`python tests/test_buffers.py <pl2pl-binary> <rmojo-binary>`を実行します。後者はRust生成物をコンパイルし、利用可能な経路ごとに実行結果を比較します。変換器単体試験だけでは、外部コンパイラーや共有ライブラリの配置まで確認したことになりません。
