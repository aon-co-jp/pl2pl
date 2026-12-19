# pl2pl エージェント向け作業規約

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/AGENTS.md) · [English](docs/memory/en/AGENTS.md) · [العربية](docs/memory/ar/AGENTS.md) · [فارسی](docs/memory/fa/AGENTS.md) · [Українська](docs/memory/uk/AGENTS.md) · [Español](docs/memory/es/AGENTS.md) · [Français](docs/memory/fr/AGENTS.md) · [Deutsch](docs/memory/de/AGENTS.md) · [Português](docs/memory/pt/AGENTS.md) · [Italiano](docs/memory/it/AGENTS.md) · [简体中文](docs/memory/zh-CN/AGENTS.md) · [繁體中文](docs/memory/zh-TW/AGENTS.md) · [한국어](docs/memory/ko/AGENTS.md) · [Русский](docs/memory/ru/AGENTS.md) · [हिन्दी](docs/memory/hi/AGENTS.md) · [Bahasa Indonesia](docs/memory/id/AGENTS.md) · [Tiếng Việt](docs/memory/vi/AGENTS.md) · [ไทย](docs/memory/th/AGENTS.md) · [Türkçe](docs/memory/tr/AGENTS.md) · [Polski](docs/memory/pl/AGENTS.md) · [Nederlands](docs/memory/nl/AGENTS.md) · [বাংলা](docs/memory/bn/AGENTS.md) · [Svenska](docs/memory/sv/AGENTS.md)


作業前に [AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、対象に関係する [PORTING.md](PORTING.md) を読み、必要ならこの日本語版と [連携構成カタログ](docs/INTEROP-STACKS.ja.md) も確認してください。過去の再開メッセージは経緯として扱います。

## 変換・連携

- REST APIを新設しません。サービス連携はConnectRPC/gRPC、GraphQL Federation、イベント、または狭いC ABIのいずれかを選びます。
- 一つのサービスにDjango/FastAPI/RFastAPIやAxum/Poem/RPoemを重ねず、主サーバーフレームワークを一つ選びます。Reaxt/RFaReaはクライアント層として区別します。
- Java/PHP/Python内から呼ばれるGo/Rustは、依存・ネイティブモジュールとして検出し、ラッパー変換と実体の移植を別々に報告します。未知のABIを推測しません。
- Rust低メモリAPIは検査付き整数ハンドルABIを使い、生ポインターやRust内部レイアウトを外国語に公開しません。

## 試験と文書

- オフライン変換、コンパイル、実行差分を別々に確認します。コンパイル可能でも安全・完全互換とは記載しません。
- 変更時は `README.md` と `README.japan.md` を技術内容・見出し・例が対応するように更新します。AGENTS/POLICY/PORTINGの主要方針も日英でそろえます。
- 確認した範囲・未確認の範囲・コマンド・環境を記録します。未対応の構文は黙って削除せず、TODOまたは診断に残します。
- 利用者の秘密、認証情報、トークンを文書や試験出力に保存しません。
