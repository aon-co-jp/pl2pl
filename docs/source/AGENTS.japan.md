# pl2pl エージェント向け作業規約

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/AGENTS.md) · [English](docs/memory/en/AGENTS.md) · [العربية](docs/memory/ar/AGENTS.md) · [فارسی](docs/memory/fa/AGENTS.md) · [Українська](docs/memory/uk/AGENTS.md) · [Español](docs/memory/es/AGENTS.md) · [Français](docs/memory/fr/AGENTS.md) · [Deutsch](docs/memory/de/AGENTS.md) · [Português](docs/memory/pt/AGENTS.md) · [Italiano](docs/memory/it/AGENTS.md) · [简体中文](docs/memory/zh-CN/AGENTS.md) · [繁體中文](docs/memory/zh-TW/AGENTS.md) · [한국어](docs/memory/ko/AGENTS.md) · [Русский](docs/memory/ru/AGENTS.md) · [हिन्दी](docs/memory/hi/AGENTS.md) · [Bahasa Indonesia](docs/memory/id/AGENTS.md) · [Tiếng Việt](docs/memory/vi/AGENTS.md) · [ไทย](docs/memory/th/AGENTS.md) · [Türkçe](docs/memory/tr/AGENTS.md) · [Polski](docs/memory/pl/AGENTS.md) · [Nederlands](docs/memory/nl/AGENTS.md) · [বাংলা](docs/memory/bn/AGENTS.md) · [Svenska](docs/memory/sv/AGENTS.md)

<!-- pl2pl-platforms:start -->
## リリース・移植時の確認事項 · 2026-12-21

1. 対応する運用方針と移植手順を読みます。README、PORTING、AGENTS、POLICY の日英両版で追加内容、例、オプション、進捗を同期し、既存履歴と自動生成ガイドのマーカーを保持します。
2. 再利用前に取得元のコミット、ライセンス、作業ツリー、プロジェクトの指示を確認します。隣接する `.pl2pl.md` と `.pl2pl.json` は案内に使い、取得したプログラムを自動実行しません。
3. アプリ層は Windows の RMojo と他環境の Mojo を移植先とします。RFaRea との連携を確認してから HP-UX の計算器を Python/Flask に移植します。未対応構文は明示します。
4. 変換、コンパイル、実行結果、インストールを別々に試験します。模擬環境、クロスビルド、実機、外部サービスの試験を区別します。関係する変更では生成35件と30言語×12カテゴリの表示を再確認します。
5. ステージした差分を確認し、個人パス、署名情報、取得したプロジェクト、DB は除外します。公開タグ、配布ファイル、チェックサムを照合してから公開を報告します。
<!-- pl2pl-platforms:end -->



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

<!-- pl2pl-native-self -->
## Windows 版の自己変換と RFaRea

Windows 版は pl2pl 自身の Rust の構文表から RMojo の変換規則を生成します。整数計算の本体、テストの組み合わせ、Web 条件式のコード生成を RMojo で処理し、RFaRea で履歴の見出しを描画します。CLI、入力検査、その他の変換器、aruaru-db は Rust に残ります。Web 条件式の検証はファイル全体の移植を保証しません。

出力には未使用のファイル名を指定してください。単体実行には RFaRea 対応の RMojo が必要です。最後のコマンドは履歴のあるディレクトリで実行すると results.html を再生成します。

```text
pl2pl self-port rmojo src/portable.rs converter.py
rmojo run converter.py
pl2pl test --out target/rmojo-check
pl2pl github results
```
