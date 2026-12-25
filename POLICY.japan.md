# pl2pl 開発・互換性ポリシー

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/POLICY.md) · [English](docs/memory/en/POLICY.md) · [العربية](docs/memory/ar/POLICY.md) · [فارسی](docs/memory/fa/POLICY.md) · [Українська](docs/memory/uk/POLICY.md) · [Español](docs/memory/es/POLICY.md) · [Français](docs/memory/fr/POLICY.md) · [Deutsch](docs/memory/de/POLICY.md) · [Português](docs/memory/pt/POLICY.md) · [Italiano](docs/memory/it/POLICY.md) · [简体中文](docs/memory/zh-CN/POLICY.md) · [繁體中文](docs/memory/zh-TW/POLICY.md) · [한국어](docs/memory/ko/POLICY.md) · [Русский](docs/memory/ru/POLICY.md) · [हिन्दी](docs/memory/hi/POLICY.md) · [Bahasa Indonesia](docs/memory/id/POLICY.md) · [Tiếng Việt](docs/memory/vi/POLICY.md) · [ไทย](docs/memory/th/POLICY.md) · [Türkçe](docs/memory/tr/POLICY.md) · [Polski](docs/memory/pl/POLICY.md) · [Nederlands](docs/memory/nl/POLICY.md) · [বাংলা](docs/memory/bn/POLICY.md) · [Svenska](docs/memory/sv/POLICY.md)

<!-- pl2pl-platforms:start -->
## ソース管理・遠隔操作・配布 · 2026-12-21

### 通信

バージョン番号を付けない GraphQL の登録済み操作、または ConnectRPC/gRPC を使います。ゲートウェイは Cosmo、open-cosmo、RPoem、RPoRea を利用します。静的ページと API 操作は区別し、REST コントローラーを追加しません。各サービスのサーバーフレームワークは1つとします。利用中のフィールドは維持し、非推奨化後に利用ゼロを確認します。サブグラフまたは Protobuf のデプロイ前に `wgc subgraph check` を実行します。

### 保存とアクセス

通常の保存先は `pl2pl/[project]/repository` です。省略可能なプロジェクト名には `E-commerce（通販サイト）` などを使えます。リポジトリ名は翻訳せず、既存のフォルダは上書きしません。ローカルの aruaru-db と AI 用案内のパスは非公開です。公開サンプルのリポジトリ情報はパスワードなしで閲覧可能にできます。空き容量に応じて取得を制限し、出典を残し、部分検査をファイル全体の成功に含めません。

SSH は確認済みのホスト鍵と権限のあるアカウントを使います。認証情報の転送、AI の承認回避、デバッガーポートの公開、ソースの自動送信を行いません。モデルの推奨は参考情報として扱います。確認した成果物にチェックサムを付けて公開し、署名や動作環境の制限を明記します。
<!-- pl2pl-platforms:end -->



この文書は [POLICY.md](POLICY.md) の日本語版です。履歴は英語版の記録を参照してください。

## APIとサービス境界

- 新しい内部REST APIを追加しません。GraphQL Federation、ConnectRPC/gRPC、イベント連携を優先します。
- 必要な外部標準プロトコルは境界に限定し、内部での新規REST通信に広げません。
- サービスごとにサーバーフレームワークを一つ選択します。複数採用は別プロセスと明確な所有境界がある場合だけです。

## 変換・埋め込み依存

- Java/PHP/PythonのプロジェクトでGo/Rustへの参照やネイティブ部品が見つかったら、ソース、ビルド依存、実行時ブリッジを個別に識別します。
- ホスト側ラッパーの変換とGo/Rustコアの移植を区別し、C ABI、JNI、拡張、Connect/gRPCのどの境界を維持するか報告します。
- Python+Django、Python+FastAPI、Python+RFastAPI、Rust+Axum、Rust+Poem、Rust+RPoem、Rust+RPoReaは代替サーバー構成として扱います。Mojo/RMojo+RFaReaはクライアント合成、RMojo+RFastAPIは別途検証が必要な言語・サーバー連携です。
- RFaReaをサーバーとして扱いません。Node.jsは実行環境、NestJSはフレームワークとして区別します。

## Rust低メモリ操作

`RMojo-Memory` の整数ハンドルC ABIを共通経路とし、ハンドル・範囲・長さをRust内で検査します。任意のRustポインター、`Vec`内部表現、構造体レイアウトを他言語契約にしません。`memcpy` と重複許容の `memmove` を区別します。対応するソース変換と実行確認は [連携構成カタログ](docs/INTEROP-STACKS.ja.md) に記録します。

## 完了条件

「対応」は、変換、コンパイル、実行、挙動差分、セキュリティ審査のどこまで確認したかを明示します。成功したテストの入力・ツール版・OSを記録し、未確認機能を対応済みと記載しません。READMEは日英双方を同期します。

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
