<!-- memory-guides:start -->
**[23言語の相互変換ガイド](0-LATEST-GUIDES.md)** · [README](docs/memory/ja/README.md) · [PORTING](docs/memory/ja/PORTING.md) · [AGENTS](docs/memory/ja/AGENTS.md) · [POLICY](docs/memory/ja/POLICY.md)

最近更新されたガイド · [全92件を更新順で見る](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[操作説明書・開発編・セキュリティ](https://easy-web.tokyo/pl2pl/docs/RMojo-Memory-catalog.html)


# RMojo-Memory

[他言語からの利用](#rust-のメモリ操作を他言語から使う) · Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


RMojo-Memoryは、上限付きバイトバッファを提供するRustライブラリです。安定した整数ハンドル形式のC ABIを備え、プログラム間で渡すのはハンドル、オフセット、値、長さだけです。Rustへ呼び出し側の生ポインターを渡しません。pl2plは対応するバッファプログラムを各言語へ変換する際、このABIを共有メモリ操作モデルとして利用します。

## 言語別の接続経路

| 言語 | 接続方法 | 状況 |
|---|---|---|
| Rust | Rust API / C ABI | 実装済み・試験済み |
| Python 3 | `rmem.py` / `ctypes` | 実装済み・試験済み |
| RMojo | 組み込み`rmem`モジュール | 実装済み・試験済み |
| 公式Mojo | `rmem.mojo` / `OwnedDLHandle` | Linux上でModular Mojo 1.3.0を実行確認 |
| C、C++ | `include/rmojo_memory.h` | Linux上で実行確認 |
| VC++ | `include/rmojo_memory.h` | ヘッダーと例あり・MSVC実行は未確認 |
| C#、F# | P/Invoke | Linux上で.NET 8を使って実行確認 |
| PHP | FFI | PHP FFIを有効にして実行確認 |
| Perl | FFI::Platypus | FFI::Platypusを導入して実行確認 |
| Ruby | Fiddle | Linux上で実行確認 |
| COBOL | エクスポートしたCシンボルへのネイティブ`CALL` | Linux上でGnuCOBOLを使って実行確認 |
| Java 21 | FFM プレビュー | Linux 実行確認済み |
| Kotlin、Go、Swift、Objective-C、JavaScript、TypeScript、Dart、Julia、R、Lua、Fortran、Zig | JNI/JNA、cgo、Cモジュール、Node addon、FFI、`ccall`、ISO_C_BINDING、C ABI | ABI経路を記載・専用アダプターと実行試験は未完了 |

共有ライブラリを呼び出す各アダプターは同じRust実装を利用します。pl2plのソース間変換範囲は別の、より小さいサブセットです。詳細は[PORTING.md](PORTING.md)を参照してください。バインディングが存在することは、コンパイラーや生成変換コードを試験済みであることを意味しません。

共有ライブラリ試験はWSL Ubuntu 24.04で行いました。公式Mojo 1.3.0から`OwnedDLHandle`でRustの`cdylib`を読み込み、`90`、`-1`、`120`、`305419896`を出力しました。別途、pl2plの2入力マトリクスはPython、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby、GnuCOBOLで実行に成功しました。このマトリクスでは公式Mojoによる生成コードのコンパイルは行っていません。VC++、Go、その他のABI経路は未確認です。

## 操作と上限

- 確保、解放、値での充填、コピー、重複範囲に対応する移動、辞書順のバイト比較、境界検査付き読み出しに対応します。
- 1バッファは最大20,000,000バイト、確保中の合計は最大64 MiB、ハンドルは最大4,096個です。
- `memcpy`は重複範囲を拒否します。重なる可能性がある場合は`memmove`を使います。
- `memcmp`は-1、0、1を返します。負のエラーコードは`include/rmojo_memory.h`に記載しています。
- `MaybeUninit`、生ポインターAPI、`bytemuck`／`zerocopy`の型キャストを、未検査の外部ポインターとして公開しません。初期化済み範囲とエンディアンを明示した直列化を使ってください。
- `finally`やスコープガードを使える言語では、必ず`free`を呼び出してください。

## ビルドと試験

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

ビルド成果物: Linux/Androidは`target/release/librmojo_memory.so`、macOSは`librmojo_memory.dylib`、Windowsは`rmojo_memory.dll`です。

## READMEの20言語版

このREADMEは20言語で管理します。[English](README.md) · [日本語](README.japan.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md) · [Italiano](README.it.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Bahasa Indonesia](README.id.md) · [Tiếng Việt](README.vi.md) · [ไทย](README.th.md) · [Türkçe](README.tr.md) · [Polski](README.pl.md) · [Nederlands](README.nl.md) · [বাংলা](README.bn.md)

言語アダプターや変換器を変更する前に、[AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、[PORTING.md](PORTING.md)、[RESUME.md](RESUME.md)を確認してください。

## Rust のメモリ操作を他言語から使う

手元の4バイトを読むだけなら、各言語の標準機能で十分です。複数の処理で Rust 側のバッファを使い回したい場合は、RMojo-Memory を呼び出します。呼び出しのたびに境界検査とロックが入るので、1バイトずつ処理するより、まとめてコピーする方が呼び出し回数を減らせます。

| 言語・環境 | 手元のデータを直接扱う方法 | Rust と連携する方法 |
| --- | --- | --- |
| RFastAPI・Python | 4バイトあることを確認し、`int.from_bytes(data, "little")` で読む。 | Python の処理関数から rmem.py の ctypes ラッパーを呼ぶ。下の例では例外時も解放する。RFastAPI の読み込みと同一プロセスでの呼び出しを確認済み。サーバーの負荷試験は未実施。 |
| RMojo | 組み込みの rmem を使う。 | examples/rmojo.mojo を参照。組み込みのハンドルを外部ライブラリに渡さない。 |
| 公式 Mojo | 自分で保持する配列の範囲を確認して読む。 | rmem.mojo の Memory が OwnedDLHandle で Rust の共有ライブラリをロードする。examples/demo.mojo の正常終了時の解放に加え、実運用では例外時にも解放する。 |
| PHP | 4バイトを `unpack('V', $data)[1]` で読む。 | examples/php/smoke.php は FFI::cdef を使い、finally で解放する。FFI の有効化は信頼できる実行環境に限定する。 |
| Perl | `unpack('V', $data)` で読む。 | examples/perl/smoke.pl は FFI::Platypus で各引数と戻り値を sint64 に指定する。 |
| Java | ByteBuffer に LITTLE_ENDIAN を設定し、Integer.toUnsignedLong で符号なしに変換する。 | examples/java/MemoryDemo.java は JDK 21 のプレビュー版 FFM を使用する。Arena を閉じる前に finally でハンドルを解放する。 |
| C・C++・Ruby・C#・F# | 各言語のバイト配列やスライスを使う。 | include/rmojo_memory.h と examples/ の各例を参照。C ABI の引数と戻り値は符号付き64ビット整数。 |

Linux では RMojo-Memory のルートから次のコマンドを実行します。PHP と Perl は 65、Java は 305419896 を表示します。Java の確認範囲はライブラリ呼び出しです。pl2pl の Java コード生成は未検証です。

```sh
cargo build --release --locked
export RMEM_LIBRARY="$PWD/target/release/librmojo_memory.so"
php -d ffi.enable=1 examples/php/smoke.php
perl examples/perl/smoke.pl
javac --enable-preview --release 21 -d target examples/java/MemoryDemo.java
java --enable-preview --enable-native-access=ALL-UNNAMED -cp target MemoryDemo
```

同じディレクトリで Python を実行します。共有ライブラリのパスは管理者が設定してください。プロセス間では数値やバイト列を渡し、ハンドルは共有しません。

```python
import rmem

def read_word():
    with rmem.buffer(4) as h:
        rmem.write_u32_le(h, 0, 305419896)
        return rmem.read_u32_le(h, 0)

print(read_word())
```

[RMojo-Memory examples](https://github.com/aon-co-jp/RMojo-Memory/tree/main/examples) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)
