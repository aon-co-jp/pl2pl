# 移植とpl2plの対応範囲

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)


## 共通契約

標準操作は、確保、値での充填、重複しないコピー、重複範囲に対応する移動、符号なし辞書順比較、1バイト読み出し、リトルエンディアン`u32`の読み書きです。Pythonの`bytearray`とRustの`Vec<u8>`は境界検査付きのネイティブ操作を使います。RMojoは組み込み`rmem`モジュールを呼び、その他の言語アダプターは整数ハンドルだけを受け取るC ABIを使います。

## 変換・実行状況

| 経路 | 状況 |
|---|---|
| RMojo ↔ Python ↔ Rustの安全なスライス | 2入力の変換・実行マトリクスに合格 |
| Rustの`write_bytes`、`copy_nonoverlapping`、`copy` | `pl2pl-fix/src/memport.rs`の限定された標準表記のみ認識し、境界検査付き操作へ変換 |
| C、C++、C#、F#、PHP、Perl、Ruby、GnuCOBOL | WSL Ubuntu 24.04で整数専用C ABIを使う2入力マトリクスに合格 |
| 公式Mojo | Modular Mojo 1.3.0で`examples/demo.mojo`を実行し、`OwnedDLHandle`からRust共有ライブラリを呼ぶことを確認。pl2pl生成Mojoの公式コンパイラー試験は未実施 |
| VC++、Java、Go、その他の記載言語 | 接続例または経路の記載のみ。各コンパイラー／ランタイム試験は未確認 |
| `MaybeUninit`、任意のポインター演算、`bytemuck`／`zerocopy`の型キャスト | 初期化、範囲、レイアウト、エンディアンの同値性を証明できない限り拒否 |

## 試験

`pl2pl-fix`内で`cargo test --locked --bin pl2pl`を実行し、次に`python tests/test_buffers.py <pl2pl-binary> <rmojo-binary>`を実行します。後者はRust生成物をコンパイルし、利用可能な各経路で2入力の結果を照合します。COBOLは符号付き固定幅表示を使うため、数値として正規化して比較します。

公式Mojoの別個のスモーク試験は、`RMojo-Memory`内でRust共有ライブラリをビルドし、`mojo run -I . examples/demo.mojo`を実行します。成功時の出力は`90`、`-1`、`120`、`305419896`です。スニペットの実行は、言語全体やプラットフォーム全体の互換性・メモリ安全性を証明しません。
