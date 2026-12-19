# pl2pl 開発・互換性ポリシー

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
