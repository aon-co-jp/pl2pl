# RFaRea — Development policy

Rust memory interoperability · [日本語](docs/memory/ja/POLICY.md) · [English](docs/memory/en/POLICY.md) · [العربية](docs/memory/ar/POLICY.md) · [فارسی](docs/memory/fa/POLICY.md) · [Українська](docs/memory/uk/POLICY.md) · [Español](docs/memory/es/POLICY.md) · [Français](docs/memory/fr/POLICY.md) · [Deutsch](docs/memory/de/POLICY.md) · [Português](docs/memory/pt/POLICY.md) · [Italiano](docs/memory/it/POLICY.md) · [简体中文](docs/memory/zh-CN/POLICY.md) · [繁體中文](docs/memory/zh-TW/POLICY.md) · [한국어](docs/memory/ko/POLICY.md) · [Русский](docs/memory/ru/POLICY.md) · [हिन्दी](docs/memory/hi/POLICY.md) · [Bahasa Indonesia](docs/memory/id/POLICY.md) · [Tiếng Việt](docs/memory/vi/POLICY.md) · [ไทย](docs/memory/th/POLICY.md) · [Türkçe](docs/memory/tr/POLICY.md) · [Polski](docs/memory/pl/POLICY.md) · [Nederlands](docs/memory/nl/POLICY.md) · [বাংলা](docs/memory/bn/POLICY.md) · [Svenska](docs/memory/sv/POLICY.md)


## RGraphQL の互換性方針 / RGraphQL compatibility policy

`rfarea::cosmo::Gateway` は登録したフィールドをコールバックに振り分けます。RPoRea と異なり、独立したプロセス内の実装です。

`rfarea::cosmo::Gateway` dispatches registered fields to a callback. Its in-process implementation is independent of RPoRea.

内部・外部とも REST API を使用しません。VersionLessAPI では open-cosmo と登録済み GraphQL 操作を優先し、使用中のフィールドを維持します。廃止は利用実績を確認して段階的に行います。スキーマまたは Protobuf を配備する前に `wgc subgraph check` を実施します。

Do not use internal or external REST APIs. Use open-cosmo with trusted GraphQL operations under VersionLessAPI. Keep active fields compatible, check usage before retirement and run `wgc subgraph check` before deploying schema or Protobuf changes.

`RGraphQL::check` の上限は262144バイト、終端を含む16384トークン、深さ64、フラグメント64件です。登録時に一部の不正入力を除外できますが、正当な大規模文書も上限を超えれば拒否されます。移行前に既存操作を再検査します。認可・型検証・コスト制御は別途必須です。

`RGraphQL::check` limits input to 262144 bytes, 16384 tokens including EOF, depth 64 and 64 fragments. Preflight filters some invalid input but may reject legitimate large documents. Recheck existing operations before migration. Authorization, schema validation and cost controls remain necessary.

同梱は依存の固定に有効ですが、修正の取り込みが必要です。更新は専用ブランチで試験し、失敗時は直前の検証済み版を維持します。構造化データは RJSON を優先します。

Bundling pins dependencies but requires explicit updates. Test changes on a dedicated branch and retain the last verified revision on failure. Prefer RJSON for structured data.

## 2026-12-16 / Compatibility checks / 互換性検証

Keep render_text limited to HTML text nodes. Check grid_cell bounds across bindings.

render_text は HTML テキストノード専用です。各言語で grid_cell の範囲チェックを検証します。

~~~sh
cargo test --locked
cargo build --locked --no-default-features
python tests/test_bindings.py
~~~

## 2026-12-16 / Work paused / 作業停止時点の記録

Test text escaping and grid bounds independently of server features. Static markup checks do not cover events.

サーバー機能とは独立に文字列のエスケープとグリッドの境界値を検証します。静的マークアップの検査ではイベント処理は対象外です。

## 2026-12-16 / Verification on drive F / F ドライブでの再検証

Verify server and minimal builds separately.

サーバー構成と最小構成を分けて検証します。

## 2026-12-17 / Android device check

The device test exercised the Rust library and C ABI. It did not verify the Python extension on Android.

実機試験では Rust ライブラリと C ABI を検証しました。Android 上の Python 拡張は対象外です。

## Web runtime selection / Web実行方式

Prefer static HTML for non-interactive pages. Use Hyper + Tokio for request-specific rendering and secrets, JavaScript for ordinary interaction, and WASM for offline or explicitly marked high-frequency controls. Keep frame-sensitive work local and send only committed state through trusted GraphQL or generated ConnectRPC/gRPC. Browser delivery uses compiled HTML/CSS/JavaScript and same-origin WASM glue, with a registered JavaScript fallback. Measure frame time and input delay; 60 FPS is a target, not a guarantee. Reaxt and RFaRea expose related but separately tested selection layers. RHTML, RCSS, RJavaScript, RTypeScript and RBootStrap require compatible build adapters before use.

非対話ページには静的HTMLを優先します。リクエスト依存の描画や秘密情報にはHyper + Tokio、通常の操作にはJavaScript、オフラインまたは明示した高頻度操作にはWASMを使います。フレーム時間に敏感な処理は端末内に置き、確定した状態だけを許可済みGraphQLまたは生成済みConnectRPC/gRPCで送ります。ブラウザーにはビルド済みHTML/CSS/JavaScriptと同一オリジンのWASM glue を配信し、登録済みJavaScriptへフォールバックします。フレーム時間と入力遅延を測定します。60 FPSは目標であり保証値ではありません。ReaxtとRFaReaの選択層は関連していますが、個別に試験します。RHTML、RCSS、RJavaScript、RTypeScript、RBootStrapは互換ビルドアダプターがある場合に使用します。

## RFaRea — acceptance criteria / 判定基準

An explicit runtime wins. Verify browser execution separately from selection tests.

実行環境の明示指定を優先します。選択ロジックとブラウザー上の実行は別々に検証します。

## RFaRea — design review / 設計審査

Check output capacity and UTF-8 byte lengths before copying. No direct Reaxt or RFastAPI dependency is required.

コピー前に出力容量と UTF-8 のバイト長を確認します。Reaxt や RFastAPI への直接依存は不要です。

Use one versionless Cosmo graph with trusted operations or generated ConnectRPC. No REST. Before subgraph or Protobuf deployment, run `wgc subgraph check` in CI. Deprecate fields and verify zero usage before removal.

通信には Cosmo の単一グラフと許可済み操作または生成した ConnectRPC を使い、REST と版別経路は設けません。サブグラフや Protobuf の配備前に CI で `wgc subgraph check` を実行します。項目は非推奨化し、利用ゼロを確認してから削除します。

Prefer safe slices. Document allocation bounds, alignment, initialized length, overlap and ownership before any unsafe access.

安全なスライスを優先し、unsafe 操作の前に確保範囲、整列、初期化済みの長さ、領域の重複、所有権を明記します。

## Open choice / 未決の選択肢

Automatic selection reduces configuration. Explicit placement makes performance predictable but needs ongoing review.

自動選択は設定を減らせます。明示指定は性能を予測しやすい反面、継続的な見直しが必要です。

Keep the current default until the trial in PORTING.md records benefits, costs and a rollback path. / PORTING.md の試行で利点、費用、戻し方を記録するまでは現行の既定値を維持します。

## VersionLessAPI / Versionless API contract

### 日本語
このリポジトリの新しい通信契約に URL や操作名の版番号を追加しません。後方互換な追加を優先し、削除候補は非推奨化して利用状況を確認します。既存の版付き経路・識別子は現在の利用者を壊さず、互換名や移行アダプターを通じて段階的に整理します。ライブラリの SemVer は配布物の互換性を表し、通信契約を版別に分ける理由にはしません。REST は導入せず、対象に応じて許可済み GraphQL 操作、ConnectRPC/gRPC、またはライブラリの型付き API を使います。

### English
Do not add version numbers to new routes or operation names in this repository. Prefer backward-compatible additions and deprecate removal candidates while collecting usage data. Keep existing versioned routes and identifiers working for current consumers; migrate them gradually through compatibility names or adapters. Library SemVer describes package compatibility and does not justify versioning the wire contract. Do not introduce REST; use trusted GraphQL operations, ConnectRPC/gRPC, or typed library APIs as appropriate.

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. A Tauri v2-shaped invoke bridge is included, but it does not import or run Tauri; the host supplies an allowlisted IPC/RPC transport. Do not add REST APIs.

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri v2 と同じ invoke 呼び出し形のブリッジを含みますが、Tauri 自体は使いません。ホストが許可リスト付きの IPC/RPC transport を注入します。REST API は追加しません。

## Tauri v2-compatible invoke surface

This implements the Tauri v2-shaped invoke(command, args) call contract without importing, linking or running Tauri v2. The browser module createTauriV2Compat(allowlist, transport) validates an explicit command allowlist and forwards calls to a host-supplied IPC or ConnectRPC transport. It never reads Tauri globals. RFaRea provides TauriV2Commands for registering Rust handlers, listing the allowlist and dispatching bounded JSON argument text. The host owns the transport, parsing, authorization and command registration.

Example:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const compat = createTauriV2Compat(["save_draft"], transport);
await compat.invoke("save_draft", { id: "draft-42" });
~~~

This is API-shape compatibility only. A browser without an injected host transport gets an explicit error; use the app's registered GraphQL or ConnectRPC transport where needed. Test with node --test tests/tauri.test.mjs and, in RFaRea, cargo test --lib tauri_compat::tests.

## Tauri v2互換の invoke 呼び出し面

Tauri v2 と同じ invoke(command, args) の呼び出し契約を実装します。Tauri v2 を import、リンク、起動しません。ブラウザーモジュール createTauriV2Compat(allowlist, transport) は明示的なコマンド許可リストを検証し、ホストから渡された IPC または ConnectRPC transport へ呼び出しを転送します。Tauri のグローバル変数は参照しません。RFaRea の TauriV2Commands は Rust ハンドラーの登録、許可リストの取得、サイズ制限付き JSON 引数テキストの振り分けを行います。transport、パース、認可、コマンド登録はホスト側が担当します。

例:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const compat = createTauriV2Compat(["save_draft"], transport);
await compat.invoke("save_draft", { id: "draft-42" });
~~~

これは API の呼び出し形だけの互換性です。ホスト transport が注入されていないブラウザーでは明示的なエラーになります。必要に応じてアプリに登録した GraphQL または ConnectRPC transport を使います。試験は node --test tests/tauri.test.mjs、RFaRea では cargo test --lib tauri_compat::tests も実行します。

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