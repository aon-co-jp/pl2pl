<!-- memory-guides:start -->
**[Interoperability guides in 23 languages](0-LATEST-GUIDES.md)** · [README](docs/memory/en/README.md) · [PORTING](docs/memory/en/PORTING.md) · [AGENTS](docs/memory/en/AGENTS.md) · [POLICY](docs/memory/en/POLICY.md)

Recently updated guides · [All 92 guides by latest change](0-LATEST-GUIDES.md)

- 2026-12-19 · [日本語 / README](docs/memory/ja/README.md)
- 2026-12-19 · [日本語 / PORTING](docs/memory/ja/PORTING.md)
- 2026-12-19 · [日本語 / AGENTS](docs/memory/ja/AGENTS.md)
- 2026-12-19 · [日本語 / POLICY](docs/memory/ja/POLICY.md)
- 2026-12-19 · [English / README](docs/memory/en/README.md)
<!-- memory-guides:end -->

[User guide, development and security](https://easy-web.tokyo/pl2pl/docs/RFaRea-catalog.html)


# RFaRea

[Calling from other languages](#using-rust-memory-operations-from-other-languages) · Rust memory interoperability · [日本語](docs/memory/ja/README.md) · [English](docs/memory/en/README.md) · [العربية](docs/memory/ar/README.md) · [فارسی](docs/memory/fa/README.md) · [Українська](docs/memory/uk/README.md) · [Español](docs/memory/es/README.md) · [Français](docs/memory/fr/README.md) · [Deutsch](docs/memory/de/README.md) · [Português](docs/memory/pt/README.md) · [Italiano](docs/memory/it/README.md) · [简体中文](docs/memory/zh-CN/README.md) · [繁體中文](docs/memory/zh-TW/README.md) · [한국어](docs/memory/ko/README.md) · [Русский](docs/memory/ru/README.md) · [हिन्दी](docs/memory/hi/README.md) · [Bahasa Indonesia](docs/memory/id/README.md) · [Tiếng Việt](docs/memory/vi/README.md) · [ไทย](docs/memory/th/README.md) · [Türkçe](docs/memory/tr/README.md) · [Polski](docs/memory/pl/README.md) · [Nederlands](docs/memory/nl/README.md) · [বাংলা](docs/memory/bn/README.md) · [Svenska](docs/memory/sv/README.md)


## Reading memory with RFaRea

Enable the optional `memory` feature to render an unsigned 32-bit little-endian value as decimal text. Both paths read four bytes at a byte offset and render through `Text`. The feature adds a pinned RMojo-Memory dependency. It requires no server.

| Decision | Borrowed Rust slice | Integer handle |
| --- | --- | --- |
| Best fit | The bytes already belong to your Rust code, for example a packet or file buffer. | A native binding already uses a buffer in the same RMojo-Memory store, or you want an owned buffer with automatic cleanup. |
| Operations | `render_le(&data, offset)` reads directly. The `bytes` module provides fill, copy, move and comparison. | `Buffer::new` allocates zeroed storage. Use `write_le` and `render_le`. Call `render_handle` for an existing handle. |
| Benefits | No registration, extra input buffer or global store lock. Rust checks the borrow lifetime. | Other languages can refer to bytes by an integer without sharing raw addresses. Rust checks the handle and range on each call. |
| Costs | The caller must retain the data and coordinate mutable access. A Rust slice is unsuitable as a C ABI argument. | Allocation, handle lookup and a shared mutex add overhead. Separate writes and reads are not atomic as a group. |
| Lifetime | The borrow ends after the read. | Dropping `Buffer` frees its storage. For a borrowed handle, the original owner must keep it alive and free it exactly once. |

Prefer a slice for data already in Rust. Both paths allocate output text. Neither is a general guarantee of lower memory use. A handle is local to one store. A separately loaded shared library and a statically linked crate may have different stores even in the same process. Never accept untrusted handle numbers as access credentials.

An invalid handle or store failure returns `MemoryError(-2)`, an invalid range returns `MemoryError(-3)`, and capacity exhaustion returns `MemoryError(-5)`. For an overlapping move, use `bytes::move_bytes(&mut data, 1, 0..3, true)`. Passing `false` rejects overlap. The example reads at offset 1 and prints `305419896`.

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

Android ARM64 was built with the NDK and run on the connected Android 15 (API 35) device. Rust text escaping, grid bounds and the exported C ABI passed.

## Compatibility check

`choose` defaults to static HTML without client code, Hyper + Tokio for request-dependent work, JavaScript for ordinary interaction, and WASM for offline or explicitly marked high-frequency work. Test defaults, explicit overrides and the registered JavaScript fallback.

[PORTING.md](PORTING.md) · [POLICY.md](POLICY.md) · [AGENTS.md](AGENTS.md)

## Design proposal

Preserve task-level `choose` defaults. Treat delivery of prebuilt HTML and activation of a WASM control as separate decisions. Review `rfarea_render_text` at the C boundary.

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice

Automatic selection reduces configuration. Explicit placement makes performance predictable but needs ongoing review.

**Trial proposal** — Keep task defaults and compare overrides on slow networks and offline launches. Document each justified override.

## VPS · aruaru-db

VPS の通常運用では aruaru-db だけを使います。MongoDB は接続確認用に設定済みで、通常は停止しています。二重書き込みは無効です。

The VPS uses aruaru-db alone. MongoDB is configured for connection tests and stays stopped during normal operation. Dual writes are disabled.

## Versionless API policy

Evolve each public API surface compatibly without adding versioned routes such as /v1. Add optional fields and operations, keep existing fields and behavior, and deprecate before removal. Remove a deprecated contract only after usage data confirms it is unused and a migration path is documented. Keep package release versions separate from wire-contract versions. Preserve existing versioned identifiers as compatibility aliases during staged migrations. Use trusted GraphQL operations through open-cosmo or generated ConnectRPC/gRPC where this repository participates in service communication. Do not introduce REST handlers or clients. See POLICY.md and PORTING.md.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. A Tauri v2-shaped invoke bridge is included, but it does not import or run Tauri; the host supplies an allowlisted IPC/RPC transport. Do not add REST APIs.

## Tauri v2-compatible invoke surface

This implements the Tauri v2-shaped invoke(command, args) call contract without importing, linking or running Tauri v2. The browser module createTauriV2Compat(allowlist, transport) validates an explicit command allowlist and forwards calls to a host-supplied IPC or ConnectRPC transport. It never reads Tauri globals. RFaRea provides TauriV2Commands for registering Rust handlers, listing the allowlist and dispatching bounded JSON argument text. The host owns the transport, parsing, authorization and command registration.

Example:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const compat = createTauriV2Compat(["save_draft"], transport);
await compat.invoke("save_draft", { id: "draft-42" });
~~~

This is API-shape compatibility only. A browser without an injected host transport gets an explicit error; use the app's registered GraphQL or ConnectRPC transport where needed. Test with node --test tests/tauri.test.mjs and, in RFaRea, cargo test --lib tauri_compat::tests.

## Tauri-shaped commands on a regular web host

`createReaxtConnectTransport(routes, options)` lets `createTauriV2Compat` run in an ordinary browser served from a VPS. It maps each allowed command to an explicitly registered Reaxt Connect-style unary method and uses same-origin `fetch`, cookies, JSON, and the `x-reaxt: 1` CSRF header. It does not use Tauri or create a REST API. The VPS host must register each mapped method and enforce authentication and authorization; the browser allowlist is not a security boundary. The default base URL is the current origin. A path prefix can be supplied with `baseUrl`.

~~~js
import { createReaxtConnectTransport, createTauriV2Compat } from "/_adaptive/tauri.mjs";
const routes = { saveDraft: { service: "drafts.DraftService", method: "Save" } };
const transport = createReaxtConnectTransport(routes);
const commands = createTauriV2Compat(Object.keys(routes), transport);
await commands.invoke("saveDraft", { id: "draft-42" });
~~~

RFaRea's `serve_adaptive` remains a loopback preview server. For public VPS hosting, mount the Reaxt app with the production RPoem host and register the mapped Connect-style methods there. This adapter is usable from a normal web page, but does not expose Tauri Rust commands by itself.
## Using Rust memory operations from other languages

For a single four-byte read, the host language usually suffices. Call RMojo-Memory to reuse a Rust-owned buffer across operations. Each call checks bounds and locks the store. Copying a range in one call reduces crossings compared with reading one byte at a time.

| Language or runtime | Direct access to local bytes | Calling Rust |
| --- | --- | --- |
| RFastAPI and Python | Check for exactly four bytes, then use `int.from_bytes(data, "little")`. | Call the ctypes wrapper in rmem.py from a Python function. The example below releases on exceptions. We imported RFastAPI and called Rust in the same process. Server load was not tested. |
| RMojo | Use the built-in rmem module. | See examples/rmojo.mojo. Keep built-in handles separate from external library handles. |
| Official Mojo | Check array bounds before reading local data. | Memory in rmem.mojo loads the Rust library with OwnedDLHandle. examples/demo.mojo frees on success. Add cleanup on exceptions in production. |
| PHP | Decode four bytes with `unpack('V', $data)[1]`. | examples/php/smoke.php uses FFI::cdef and releases in finally. Enable FFI only in trusted environments. |
| Perl | Use `unpack('V', $data)`. | examples/perl/smoke.pl declares sint64 arguments and results with FFI::Platypus. |
| Java | Set ByteBuffer to LITTLE_ENDIAN and use Integer.toUnsignedLong. | examples/java/MemoryDemo.java uses the JDK 21 preview FFM API. Release the handle in finally before closing the arena. |
| C, C++, Ruby, C# and F# | Use local byte arrays or slices. | See include/rmojo_memory.h and the individual examples under examples/. C ABI parameters and results are signed 64-bit integers. |

Run these commands from the RMojo-Memory root on Linux. PHP and Perl print 65. Java prints 305419896. The Java test covers library calls. Java code generation by pl2pl remains unverified.

```sh
cargo build --release --locked
export RMEM_LIBRARY="$PWD/target/release/librmojo_memory.so"
php -d ffi.enable=1 examples/php/smoke.php
perl examples/perl/smoke.pl
javac --enable-preview --release 21 -d target examples/java/MemoryDemo.java
java --enable-preview --enable-native-access=ALL-UNNAMED -cp target MemoryDemo
```

Run Python in the same directory. Let the operator set the library path. Transfer values or bytes between processes and keep handles local.

```python
import rmem

def read_word():
    with rmem.buffer(4) as h:
        rmem.write_u32_le(h, 0, 305419896)
        return rmem.read_u32_le(h, 0)

print(read_word())
```

[RMojo-Memory examples](https://github.com/aon-co-jp/RMojo-Memory/tree/main/examples) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)
