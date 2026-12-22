# Memory and ABI policy

Rust memory interoperability · [日本語](docs/memory/ja/POLICY.md) · [English](docs/memory/en/POLICY.md) · [العربية](docs/memory/ar/POLICY.md) · [فارسی](docs/memory/fa/POLICY.md) · [Українська](docs/memory/uk/POLICY.md) · [Español](docs/memory/es/POLICY.md) · [Français](docs/memory/fr/POLICY.md) · [Deutsch](docs/memory/de/POLICY.md) · [Português](docs/memory/pt/POLICY.md) · [Italiano](docs/memory/it/POLICY.md) · [简体中文](docs/memory/zh-CN/POLICY.md) · [繁體中文](docs/memory/zh-TW/POLICY.md) · [한국어](docs/memory/ko/POLICY.md) · [Русский](docs/memory/ru/POLICY.md) · [हिन्दी](docs/memory/hi/POLICY.md) · [Bahasa Indonesia](docs/memory/id/POLICY.md) · [Tiếng Việt](docs/memory/vi/POLICY.md) · [ไทย](docs/memory/th/POLICY.md) · [Türkçe](docs/memory/tr/POLICY.md) · [Polski](docs/memory/pl/POLICY.md) · [Nederlands](docs/memory/nl/POLICY.md) · [বাংলা](docs/memory/bn/POLICY.md) · [Svenska](docs/memory/sv/POLICY.md)


1. **No REST API.** This package is an in-process native library. Cross-language calls use the C ABI or a language binding around it.
2. **Integer handles only.** The ABI must not accept or return caller-owned pointers. Validate signed inputs before converting them to sizes or offsets.
3. **Bounded allocation.** Preserve the per-buffer, total-memory, and handle-count caps. Return stable error codes instead of panicking across FFI.
4. **Defined copy behavior.** `memcpy` rejects overlap; `memmove` permits overlap. `memcmp` uses unsigned lexicographic byte ordering and returns -1, 0, or 1.
5. **Initialized data only.** Never read `MaybeUninit` bytes before initialization. Foreign adapters may expose checked byte operations, not `assume_init` or raw layout casts.
6. **Typed views.** For `bytemuck`/`zerocopy`, preserve alignment, padding, validity and endianness. Reject unsupported layouts rather than silently reinterpret bytes.
7. **Resource ownership.** Every successful allocation has one explicit `free`, including error paths where the host language supports `finally`, `defer`, `using`, or scope guards.
8. **Versionless ABI.** Add symbols compatibly; do not rename or remove existing exports without a migration period.

## メモリ・ABI方針

1. **REST APIは作らない。** 本パッケージはプロセス内ネイティブライブラリとし、言語間呼び出しはC ABIまたは各言語バインディングを使う。
2. **整数ハンドルのみ。** ABIで呼び出し側ポインターを受け取ったり返したりしない。符号付き入力をサイズやオフセットへ変換する前に検査する。
3. **確保量を制限する。** 1バッファ、合計メモリ、ハンドル数の上限を維持する。FFI境界を越えてpanicせず、安定したエラーコードを返す。
4. **コピー動作を定義する。** `memcpy`は重複を拒否し、`memmove`は重複を許可する。`memcmp`は符号なしバイトの辞書順で比較し、-1、0、1を返す。
5. **初期化済みデータのみ扱う。** 初期化前の`MaybeUninit`を読まない。外部アダプターは境界検査付き操作を提供し、`assume_init`や生のレイアウトキャストを公開しない。
6. **型付きビュー。** `bytemuck`／`zerocopy`ではアラインメント、パディング、有効なビット表現、エンディアンを維持する。未対応レイアウトは黙って再解釈せず拒否する。
7. **所有権を明確にする。** 確保成功ごとに`free`を一度呼ぶ。対応言語では`finally`、`defer`、`using`、スコープガードで異常経路も解放する。
8. **バージョンレスABI。** シンボルは互換性を保って追加し、移行期間なしに既存エクスポートを改名・削除しない。
