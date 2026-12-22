# Agent instructions

Rust memory interoperability · [日本語](docs/memory/ja/AGENTS.md) · [English](docs/memory/en/AGENTS.md) · [العربية](docs/memory/ar/AGENTS.md) · [فارسی](docs/memory/fa/AGENTS.md) · [Українська](docs/memory/uk/AGENTS.md) · [Español](docs/memory/es/AGENTS.md) · [Français](docs/memory/fr/AGENTS.md) · [Deutsch](docs/memory/de/AGENTS.md) · [Português](docs/memory/pt/AGENTS.md) · [Italiano](docs/memory/it/AGENTS.md) · [简体中文](docs/memory/zh-CN/AGENTS.md) · [繁體中文](docs/memory/zh-TW/AGENTS.md) · [한국어](docs/memory/ko/AGENTS.md) · [Русский](docs/memory/ru/AGENTS.md) · [हिन्दी](docs/memory/hi/AGENTS.md) · [Bahasa Indonesia](docs/memory/id/AGENTS.md) · [Tiếng Việt](docs/memory/vi/AGENTS.md) · [ไทย](docs/memory/th/AGENTS.md) · [Türkçe](docs/memory/tr/AGENTS.md) · [Polski](docs/memory/pl/AGENTS.md) · [Nederlands](docs/memory/nl/AGENTS.md) · [বাংলা](docs/memory/bn/AGENTS.md) · [Svenska](docs/memory/sv/AGENTS.md)


- Read `POLICY.md` and `PORTING.md` before changing ABI or converter behavior.
- Keep `README.md` and `README.japan.md` equivalent in meaning, examples, commands and supported-status claims.
- Never claim a binding or generated target is tested unless its compiler/runtime was actually run. Label build, conversion, and execution results separately.
- Keep the foreign ABI integer-only. Do not add caller pointers, unchecked buffer views, or a REST service.
- Preserve handle limits, checked ranges, overlap rules, and release behavior in every adapter.
- Test Rust unit tests and Python tests for ABI changes; test each available foreign compiler for its adapter. Record unavailable toolchains.
- Update `RESUME.md` with the revision, completed checks, blockers and next concrete action.

## エージェント向け指示

- ABIや変換動作を変更する前に`POLICY.md`と`PORTING.md`を読む。
- `README.md`と`README.japan.md`は意味、例、コマンド、対応状況を一致させる。
- コンパイラー／ランタイムで実行していないバインディングや生成先を「試験済み」としない。ビルド・変換・実行結果を分けて記録する。
- 外部ABIは整数のみとする。呼び出し側ポインター、未検査バッファビュー、RESTサービスを追加しない。
- ハンドル上限、境界検査、重複コピー規則、解放処理を各アダプターで維持する。
- ABI変更ではRust単体試験とPython試験を実行し、利用可能な各言語コンパイラーでアダプターを試験する。利用できないツールチェーンは記録する。
- リビジョン、完了した試験、障害、次の具体的な作業を`RESUME.md`に更新する。
