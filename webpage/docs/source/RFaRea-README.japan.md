<!-- memory-guides:start -->
**[23言語の相互変換ガイド](0-LATEST-GUIDES.md)** · [README](docs/memory/ja/README.md) · [PORTING](docs/memory/ja/PORTING.md) · [AGENTS](docs/memory/ja/AGENTS.md) · [POLICY](docs/memory/ja/POLICY.md)

最近更新されたガイド · [全92件を更新順で見る](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[操作説明書・開発編・セキュリティ](https://easy-web.tokyo/pl2pl/docs/RFaRea-catalog.html)


# RFaRea

[他言語からの利用](#rust-のメモリ操作を他言語から使う) · Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


## RFaRea でメモリを読み取る

オプションの `memory` 機能を有効にすると、リトルエンディアンの符号なし32ビット整数を10進数で表示できます。どちらの方法も指定位置から4バイトを読み、`Text` で描画します。RMojo-Memory は特定のコミットに固定しており、サーバーは不要です。

| 判断基準 | Rust のスライスを借用 | 整数ハンドルを使用 |
| --- | --- | --- |
| 適した場面 | パケットやファイルの内容など、Rust 側ですでにバイト列を持っている。 | 同じ RMojo-Memory の管理領域を使う外部言語と連携する。または自動解放されるバッファを所有したい。 |
| 機能 | `render_le(&data, offset)` で直接読み取る。`bytes` モジュールで埋め込み、コピー、移動、比較もできる。 | `Buffer::new` でゼロ初期化し、`write_le` と `render_le` で読み書きする。既存のハンドルには `render_handle` を使う。 |
| メリット | 入力の登録、別バッファの確保、管理領域のロックが不要。Rust が借用期間を検査する。 | 生のアドレスを渡さず、整数で他言語からバッファを参照できる。呼び出すたびにハンドルと範囲を検査する。 |
| デメリット | 呼び出し側でデータを保持し、書き込みとの競合を避ける必要がある。Rust のスライスをそのまま C ABI に渡せない。 | 確保、ハンドル検索、共有ロックの負荷がある。書き込みと読み取りの間に別の操作が入ることがある。 |
| 寿命 | 読み取りが終わると借用も終了する。 | `Buffer` は破棄時に自動解放する。借りたハンドルは元の所有者が利用中の有効性を保ち、最後に一度だけ解放する。 |

Rust 側にデータがある場合はスライスがおすすめです。両方式とも表示用の文字列を確保するため、常にメモリ使用量が減るとは限りません。ハンドルは発行元の管理領域でのみ有効です。同じプロセスでも、別途ロードした共有ライブラリと静的リンクしたクレートでは管理領域が異なる場合があります。外部から受け取ったハンドル番号だけでアクセスを許可しないでください。

無効なハンドルや管理領域の障害は `MemoryError(-2)`、範囲外は `MemoryError(-3)`、容量不足は `MemoryError(-5)` です。領域が重なる移動には `bytes::move_bytes(&mut data, 1, 0..3, true)` を使います。`false` を渡すと重複を拒否します。次の例はオフセット1から読み、`305419896` を表示します。

```rust
use rfarea::memory::{bytes, render_le, Buffer, MemoryError};

fn main() -> Result<(), MemoryError> {
    let mut data = [0_u8; 5];
    assert!(bytes::copy(&mut data[1..], &305419896_u32.to_le_bytes()));
    let direct = render_le(&data, 1)?;

    let mut buffer = Buffer::new(5)?;
    buffer.write_le(1, 305419896)?;
    let managed = buffer.render_le(1)?;
    assert_eq!(direct, managed);
    println!("{direct}");
    Ok(())
}
```

```sh
cargo run --locked --no-default-features --features memory --example memory
cargo test --locked --no-default-features --features memory --lib
```


## RGraphQL の統合と互換性 / RGraphQL integration and compatibility

`rfarea::cosmo::Gateway` は登録したフィールドをコールバックに振り分けます。RPoRea と異なり、独立したプロセス内の実装です。

`rfarea::cosmo::Gateway` dispatches registered fields to a callback. Its in-process implementation is independent of RPoRea.

| 基盤 / Project | 機能・互換性 / Integration | 利点 / Benefit | 制約 / Cost |
| --- | --- | --- | --- |
| RGraphQL | 公開 API と構文解析 / Parsing and public API | 実行環境に依存しない事前検証 / Framework-independent checks | 型検証と実行は範囲外 / No schema validation or execution |
| open-cosmo | 登録前に同梱ソースを実行 / Bundled source runs on registration | 不正な文書の保存を防ぐ / Reject invalid documents before storage | 更新ごとに同期が必要 / Copies must track upstream |
| RPoem | 同じ登録処理をソースで同梱 / Same registration path in source | サーバー側でも同じ判定 / Consistent server decisions | 別の依存環境でも要試験 / Separate dependency graph to test |
| RPoRea | RPoem の登録処理を再公開 / Re-export RPoem registration | パーサーの重複なし / No extra parser copy | 兄弟リポジトリの配置が必要 / Requires sibling checkouts |
| RFaRea | open-cosmo のコア・合成・履歴のみ / Core, composition and registry only | WASM にサーバー依存を含めない / No server dependencies in WASM | RGraphQL の自動検査は未接続 / No automatic RGraphQL checks |

Query、Mutation、Subscription の構文を扱います。open-cosmo と RPoem は自動登録と明示登録に同じ検査を適用します。既存のハッシュ参照や直接実行には追加検査を行いません。完全な GraphQL 互換性や性能向上は未確認です。

RGraphQL parses query, mutation and subscription syntax. Both registration paths in open-cosmo and RPoem share the same checks. Existing hash lookups and direct execution are unchanged. Full conformance and performance gains remain unverified.

[RGraphQL](https://github.com/aon-co-jp/RGraphQL) · [移植と試験 / Porting and tests](PORTING.md) · [運用方針 / Policy](POLICY.md)

Rust で FastAPI 風の入力検証、React 風のコンポーネント、Next.js 風のサーバー描画、Nest.js 風の依存性注入を組み合わせる試作です。RFastAPI と Reaxt は直接使用しません。4製品との完全互換性、性能、安全性は未検証です。

A Rust prototype combining FastAPI-style input validation, React-inspired components, Next.js-style server rendering and Nest.js-inspired dependency injection. It has no direct RFastAPI or Reaxt dependency. Full compatibility, performance and security remain unverified.

## 実行方式 / Runtime policy

非対話ページはクライアントコードのない静的 HTML を優先し、リクエストごとのデータ・認証・秘密情報を扱う処理は Hyper + Tokio に置きます。通常の対話操作は JavaScript モジュールを使い、オフライン処理または高頻度操作だけを WASM にします。WASM はフレームごとの通信をなくすために端末内で操作し、確定操作だけをサーバーへ送ります。ブラウザー向けにはビルド済みの同一オリジン JS/WASM glue を配信し、WASM 不可または起動失敗時は登録済み JavaScript にフォールバックします。明示指定を自動選択より優先します。60 FPS は保証ではなく、端末別の入力遅延・フレーム落ちを計測する目標です。プレビューはループバック接続に限定します。

Prefer static HTML without client code for non-interactive pages. Keep request-specific data, authentication and secrets in Hyper + Tokio. Use JavaScript modules for ordinary interactions and WASM only for offline or high-frequency work. WASM handles those interactions locally without per-frame network calls; submit committed changes to the server. Browsers receive compiled same-origin JavaScript/WASM glue, with a registered JavaScript fallback when WASM is unavailable or fails to start. Explicit choices override automatic selection. 60 FPS is a measurement target, not a guarantee. Measure input delay and dropped frames on representative devices. The preview is limited to loopback.

## 通信方針 / VersionLessAPI

内部と外部の REST API を禁止します。open-cosmo 経由の登録済み GraphQL 操作と単一の後方互換スキーマを前提とします。構造化データには [RJSON](https://github.com/aon-co-jp/RJSON) light を優先します。ローカルの HTML プレビューには API を設けていません。

No REST clients or endpoints, including third-party integrations. Plan for trusted GraphQL operations through open-cosmo and one backward-compatible schema. Prefer [RJSON](https://github.com/aon-co-jp/RJSON) light for structured data. The local HTML preview exposes no API.

## open-cosmo の同梱範囲 / Bundled open-cosmo components

[open-cosmo](https://github.com/aon-co-jp/open-cosmo/tree/1ba813a2ae9dbf1355e341e33db0599b1fc3f32a) のうち、下記の3クレートを [vendor/open-cosmo](vendor/open-cosmo) にソースで同梱しています。ネイティブ版の既定の依存です。WASM には含めません。REST 専用の単体ルーターは起動しません。

The native build includes three source crates from [open-cosmo](https://github.com/aon-co-jp/open-cosmo/tree/1ba813a2ae9dbf1355e341e33db0599b1fc3f32a) under [vendor/open-cosmo](vendor/open-cosmo). WASM excludes them. The standalone REST router is never launched.

| Crate | 実装範囲 | Current scope |
| --- | --- | --- |
| `open-runo-core` | 共有型とエラー | Shared types and errors |
| `open-runo-federation` | SDL から型名とフィールド名を抽出し、合成と削除検出を行う | Extract, merge and check type and field names for removals |
| `open-runo-schema-registry` | プロセス内でローカルの履歴を管理 | In-memory schema history for the local stage |

### 登録から実行まで / Registration and dispatch

#### 日本語

1. `Gateway::register` で信頼済み SDL を登録します。既存の型・フィールド名が消える更新は拒否し、旧状態を維持します。
2. `trust_query` で操作 ID、サービス、引数のないスカラー項目を結び付けます。この形に適合することは登録側で確認します。
3. `dispatch` は登録済み ID からサービスとクエリを選び、呼び出し側の関数に渡します。認証、権限確認、実際の通信は呼び出し側の責任です。

#### English

1. Register trusted SDL with `Gateway::register`. Removing previously known type or field names fails without replacing the previous state.
2. Use `trust_query` to bind an operation ID to a service and a no-argument scalar field. The registrant must verify this field shape.
3. `dispatch` gives the selected service and query to a callback for a registered ID. The caller handles authentication, authorization and transport.

```sh
cargo run --locked --example gateway
```

```text
calendar -> query { currentYear }
```

[実行例 / Example](examples/gateway.rs) · [統合試験 / Integration tests](tests/cosmo.rs) · [移植手順 / Porting](PORTING.md)

## 設計比較 / Design comparison

**現時点の推奨**　端末内の処理は Rust または WASM で実行します。複数サービスでスキーマを共有する場合は open-cosmo を使い、ローカル専用アプリ向けには同梱ソースを残したまま Cargo 機能で依存を外せる方式を次の検証候補とします。

**Current recommendation** — Use Rust or WASM for local work and open-cosmo for shared service schemas. Evaluate a Cargo feature that lets local applications skip compiling the bundled components.

### 通信と実行場所 / Communication and execution

| 方式 / Approach | 適する用途 / Best fit | メリット / Benefit | デメリット / Trade-off | 状態 / Status |
| --- | --- | --- | --- | --- |
| Rust 直接呼び出し / Direct calls | 入力検証・計算 / Validation and computation | 通信・変換が不要 / No transport or encoding | 他言語には接続層が必要 / Other languages need bindings | 実装済み / Implemented |
| Rust WASM | 端末内の描画計算 / Local layout | オフラインで再利用 / Reusable offline | ホストとのデータ受け渡しが必要 / Requires a host interface | グリッド位置計算のみ / Grid positioning only |
| Hyper + Tokio | サーバー描画 / Server rendering | サーバー側でデータを処理 / Data can stay on the server | サーバー運用と接続管理が必要 / Requires server and connection management | ローカル HTML プレビュー / Local HTML preview |
| open-cosmo + GraphQL | 複数サービスの情報を画面別に取得 / Select fields across services | 共通スキーマと操作 ID を共有 / Shared schema and operation IDs | 認可・負荷制限・互換性検査が必要 / Requires authorization, cost limits and compatibility checks | 登録・合成・振り分けのみ / Registration, composition and dispatch only |
| gRPC / ConnectRPC | サービス間通信 / Service calls | 型付きコードを生成可能 / Typed client generation | コード生成と配布の管理が必要 / Generation and distribution overhead | 検討中 / Proposed |

Hyper + Tokio と GraphQL は併用できます。前者は通信と非同期処理を支え、後者は取得するデータの形を定めます。REST API は対象外です。

Hyper + Tokio can provide transport and asynchronous execution for GraphQL, which defines the data a client requests. REST APIs are excluded.

### open-cosmo の同梱方式 / Packaging open-cosmo

| 選択肢 / Option | メリット / Benefit | デメリット / Cost |
| --- | --- | --- |
| 現行のネイティブ標準同梱 / Native default | 同じ版をすぐ利用可能 / Ready to use at a fixed revision | ローカル専用アプリも依存をビルド / Local-only apps compile extra dependencies |
| 提案・Cargo 機能で切替 / Proposed Cargo feature | ソースを同梱しつつ用途別に依存を削減 / Keep bundled source and omit unused dependencies | 有効・無効の両方を要検証 / Test both configurations |
| 提案・別プロセス / Proposed standalone gateway | 複数アプリで運用を集約 / Centralize operations across apps | 通信・認証・障害対応が増加 / More transport, authentication and failure handling |

### 実測比較 / Measured comparison

| Windows x64 | 同梱前 / Before (`6a6b4fb`) | 同梱後 / Bundled | 解釈 / Interpretation |
| --- | ---: | ---: | --- |
| 通常依存の名前数 / Unique normal dependency names | 24 | 37 | 自身を含み13増 / Includes root, up by 13 |
| Release WASM | 403 B | 403 B | サーバー依存を除外 / Server dependencies excluded |
| Release DLL | 9,216 B | 9,216 B | 未使用コードは除去され得る / Unused code may be stripped |
| サーバー応答時間・メモリ / Server latency and memory | 未測定 / Unmeasured | 未測定 / Unmeasured | 実運用に近い負荷試験が必要 / Requires representative traffic |

### 多言語対応 / Language integration

| 利用側 / Consumer | 接続案 / Interface | メリット / Benefit | デメリット / Trade-off | 状態 / Status |
| --- | --- | --- | --- | --- |
| Rust | `rfarea` crate | 型を直接共有 / Shared Rust types | Rust のビルド環境が必要 / Requires Rust toolchain | 実装済み / Implemented |
| TypeScript / RTypeScript | WASM + 生成型 / WASM and generated types | UI と計算を分離 / Separate UI and computation | 型定義の同期が必要 / Type definitions must track exports | WASM あり、SDK 未実装 / WASM available, SDK pending |
| Python | ctypes + C ABI | 既存処理から呼び出せる / Callable from existing workflows | OS 別のビルド / Platform builds | `render_text`, `grid_cell` |
| Mojo / RMojo | std.python / Rust | Rust の計算処理を共有 / Reuse Rust computation | 実行系による違い / Runtime differences | `render_text`, `grid_cell` |

### 制約と次の検証 / Limits and next checks

戻り値の型、必須引数、null 許容性の変更は検出できません。履歴は終了時に失われます。完全な GraphQL 実行、永続化、分散クエリ計画、TypeScript・RTypeScript・Python・Mojo・RMojo の共通 SDK は未実装です。Rust の `Operation` による入力検証は独立した機能です。

Return types, required arguments and nullability changes are unchecked. History is lost at shutdown. Full GraphQL execution, persistence, distributed query planning and shared SDKs for TypeScript, RTypeScript, Python, Mojo and RMojo are pending. Rust `Operation` input validation is separate.

## 技術選択 / Technology selection

Claude、ChatGPT、Gemini、DeepSeek で [AI.md](AI.md) を共通のプロジェクト指示として使用します。自動で読み込まれない場合は添付してください。AI は初回にまとめて選択を促します。指定がなければ用途別に選びます。以下は必要時の優先順位です。コンパイラやフレームワークの実行互換性は未検証です。

Use [AI.md](AI.md) with Claude, ChatGPT, Gemini and DeepSeek. Attach it to project instructions when automatic discovery is unavailable. The assistant requests one initial choice when appropriate. Use task defaults otherwise. The following fallback preferences are implemented as selection rules. Compiler and framework interoperability has yet to be tested.

- RHTML > HTML5
- RCSS > CSS3
- RTypeScript > TypeScript > RJavaScript > JavaScript
- RBootStrap > Bootstrap

## 検証 / Verification

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --locked --release --target wasm32-unknown-unknown
```

## Python・Mojo・RMojo からの利用 / Python, Mojo and RMojo

Linux での例です。Python と Mojo は同じ共有ライブラリを使います。RMojo の内蔵モジュール対応版は Rust コードを直接呼び出すため、共有ライブラリと Python は不要です。

On Linux, Python and Mojo use the same shared library. RMojo builds with native `rfarea` support call Rust directly without a shared library or Python.

```sh
cargo build --locked --no-default-features
export RFAREA_LIB="$PWD/target/debug/librfarea.so"
export PYTHONPATH="$PWD/python"
python3 tests/framework.py
mojo tests/framework.mojo
rmojo run tests/framework.mojo
```

`render_text` は最大 1 MiB の UTF-8 文字列を HTML テキスト用にエスケープします。属性値やスクリプトには使用しないでください。`grid_cell` は無効な座標に対して `-1` を返します。既定のビルドにはサーバー機能が含まれます。

`render_text` escapes up to 1 MiB of UTF-8 for HTML text nodes. Do not use it for attributes or scripts. `grid_cell` returns `-1` for invalid coordinates. Default builds include server support.

## 2026-12-16 / Compatibility checks / 互換性検証

Windows passed seven Rust tests and two Python binding tests. For Python set PYTHONPATH to python and RFAREA_LIB to the absolute path of the built shared library.

Windows で Rust 7件と Python バインディング2件が合格しました。Python では PYTHONPATH に python、RFAREA_LIB に生成した共有ライブラリの絶対パスを設定します。

~~~sh
cargo test --locked
cargo build --locked --no-default-features
python tests/test_bindings.py
~~~

## 2026-12-16 / Work paused / 作業停止時点の記録

At `970e19e`, seven Rust tests and two Python tests passed. RMojo pins this revision. The static heading generated by pl2pl passed Rust type checking.

`970e19e` で Rust 7件と Python 2件が合格しました。RMojo はこのコミットを固定参照します。pl2pl が生成した静的見出しも Rust の型検査に合格しました。

## 2026-12-16 / Verification on drive F / F ドライブでの再検証

On drive F, seven default tests, four tests without default features and two Python tests passed using the rebuilt DLL.

F ドライブで既定構成7件、既定機能を外した構成4件、再ビルドした DLL を使う Python 2件が合格しました。

## 2026-12-17 / Android device check

NDK で Android ARM64 版をビルドし、接続済みの Android 15（API 35）実機で実行しました。Rust の文字列エスケープ、グリッド境界値、公開 C ABI のテストが合格しました。

## 互換性の確認

`choose` の既定値は、非対話ページの静的 HTML、リクエスト依存処理の Hyper + Tokio、通常操作の JavaScript、オフラインまたは明示した高頻度処理の WASM です。既定値、明示指定、JavaScript フォールバックを検証します。

[PORTING.md](PORTING.md) · [POLICY.md](POLICY.md) · [AGENTS.md](AGENTS.md)

## 設計案

タスク単位の `choose` の既定値を維持します。生成済み HTML の配信と WASM 部品の起動を個別に判断し、C 境界の `rfarea_render_text` を点検します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## 未決の選択肢

自動選択は設定を減らせます。明示指定は性能を予測しやすい反面、継続的な見直しが必要です。

**試行案** — タスク別の既定値を維持し、低速回線とオフライン起動で明示指定と比較して例外の根拠を残します。

## VPS · aruaru-db

VPS の通常運用では aruaru-db だけを使います。MongoDB は接続確認用に設定済みで、通常は停止しています。二重書き込みは無効です。

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and stays stopped during normal operation. Dual writes are disabled.

## VersionLessAPI 方針

/v1 などの版付き経路を追加せず、既存利用者との互換性を保ちながら公開 API を進化させます。任意フィールドや操作を追加し、既存フィールドと動作を維持します。削除前に非推奨化し、利用状況で使用ゼロを確認して移行手順を文書化します。パッケージのリリース番号と通信契約の版は分けます。既存の版付き識別子は段階移行中の互換名として維持します。サービス通信では、関係するリポジトリにおいて open-cosmo の許可済み GraphQL 操作または生成済み ConnectRPC/gRPC を使います。REST ハンドラーとクライアントは追加しません。詳細は POLICY.md と PORTING.md を参照してください。

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri v2 と同じ invoke 呼び出し形のブリッジを含みますが、Tauri 自体は使いません。ホストが許可リスト付きの IPC/RPC transport を注入します。REST API は追加しません。

## Tauri v2互換 invoke アダプター / Tauri v2-compatible invoke adapter

このアダプターは Tauri v2 の invoke(command, args) 呼び出し形との互換性を提供しますが、Tauri v2 を導入・起動せず、Tauri のグローバル変数も参照しません。createTauriV2Compat(allowlist, transport) は明示的な許可リストを検証し、ホストが注入する IPC または ConnectRPC transport に処理を渡します。transport がないブラウザーでは誤って HTTP 通信せず、初期化時にエラーになります。RFaRea の TauriV2Commands は Rust 側のコマンド登録と引数サイズ制限を提供します。認証・認可・JSON の解析・transport の実装はホスト側の責任です。

例:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const desktop = createTauriV2Compat(["save_draft"], transport);
await desktop.saveDraft({ id: "draft-42" });
~~~

ブリッジの試験は node --test tests/tauri.test.mjs で実行します。Tauri のないブラウザーでは利用不可エラーを返すため、用途に応じて登録済み GraphQL または ConnectRPC に切り替えてください。

## 通常の Web ホストで使う Tauri 互換コマンド

`createReaxtConnectTransport(routes, options)` を使うと、VPS から配信する通常のブラウザーでも `createTauriV2Compat` を利用できます。許可した各コマンドを明示的に登録済みの Reaxt Connect 形式の単項メソッドに対応付け、同一オリジンの `fetch`、Cookie、JSON、CSRF 用 `x-reaxt: 1` ヘッダーで呼び出します。Tauri は使わず、REST API も作りません。VPS 側では対応するメソッドを登録し、認証・認可を実施してください。ブラウザー内の許可リストはセキュリティ境界ではありません。既定の接続先は現在のオリジンで、`baseUrl` にパス接頭辞を指定できます。

~~~js
import { createReaxtConnectTransport, createTauriV2Compat } from "/_adaptive/tauri.mjs";
const routes = { saveDraft: { service: "drafts.DraftService", method: "Save" } };
const transport = createReaxtConnectTransport(routes);
const commands = createTauriV2Compat(Object.keys(routes), transport);
await commands.invoke("saveDraft", { id: "draft-42" });
~~~

RFaRea の `serve_adaptive` はループバック専用のプレビューサーバーです。VPS で公開する場合は、本番用 RPoem ホストに Reaxt アプリをマウントし、対応する Connect 形式のメソッドをそこで登録します。このアダプターは通常の Web ページから利用できますが、それだけで Tauri の Rust コマンドを公開するものではありません。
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
