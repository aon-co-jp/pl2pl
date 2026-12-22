# RFaRea 移植ガイド / Porting guide

Rust memory interoperability · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)


## RGraphQL の移植と検証 / Porting and testing RGraphQL

`rfarea::cosmo::Gateway` は登録したフィールドをコールバックに振り分けます。RPoRea と異なり、独立したプロセス内の実装です。

`rfarea::cosmo::Gateway` dispatches registered fields to a callback. Its in-process implementation is independent of RPoRea.

以下のリポジトリを同じ親ディレクトリに配置し、`RFaRea` のルートで実行します。

Check out the following repositories as siblings and run the commands from `RFaRea`.

`RFaRea`

```sh
cargo test --locked
cargo run --locked --example gateway
cargo build --locked --release --target wasm32-unknown-unknown
```

移植時は旧関数と新しい入口で同じ Query と Mutation を比較します。Subscription の構文は新しい入口で検証します。同梱版の更新では `crates/rgraphql/SOURCE` の参照先とソースを照合してください。両方の保存処理で未定義変数や構文エラーを拒否し、ハッシュから旧文書を復元できることを確認します。

Compare query and mutation results through both APIs. Test subscription parsing through the new facade. For bundled builds, compare sources against `crates/rgraphql/SOURCE`. Verify rejection of undefined variables and syntax errors on both write paths and confirm retrieval by existing hashes.

パーサー比較は正常7例の操作数とフラグメント数、不正3例の拒否を対象とします。実行結果の完全一致や通信性能を保証する試験ではありません。

Parser comparison covers operation and fragment counts for seven valid inputs and rejection of three malformed inputs. It does not establish execution parity or throughput.

## 環境 / Environment

Rust 1.88 以上を基準に、依存が要求する安定版を使います。Windows x64 では MSVC のリンカーが必要です。初回ビルドでは Cargo と [RStd](https://github.com/aon-co-jp/RStd) への接続が必要です。open-cosmo の別途クローンは不要です。

Use stable Rust meeting all dependency requirements with 1.88 as the upstream minimum. Windows x64 needs the MSVC linker. First builds fetch Cargo dependencies and [RStd](https://github.com/aon-co-jp/RStd). The open-cosmo sources ship in this repository.

## ネイティブ / Native

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --manifest-path vendor/open-cosmo/Cargo.toml
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --example gateway
cargo build --locked --release
```

Rust からは `rfarea::cosmo::Gateway` を使用します。初期化時に SDL と操作を登録し、認可後に操作 ID を渡します。例は選択されたクエリを表示して終了します。外部サービスやポートは不要です。

Use `rfarea::cosmo::Gateway` from Rust. Register trusted SDL and operations during startup and dispatch IDs after authorization. The example prints the selected query and exits. No service or listening port is required.

## ブラウザー・モバイル / Browser and mobile

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
cargo tree --locked --target wasm32-unknown-unknown
```

`target/wasm32-unknown-unknown/release/rfarea.wasm` の `grid_cell(offset, index, columns)` は0始まりの位置を返します。入力不正やオーバーフロー時は -1 です。WASM 側はサーバー機能を含みません。Android・iOS のネイティブ移植ではソケット、スレッド、依存サイズを別途検証します。

The `grid_cell(offset, index, columns)` export in `target/wasm32-unknown-unknown/release/rfarea.wasm` returns a zero-based position or -1 on invalid input or overflow. WASM excludes the server. Native Android and iOS ports need independent socket, thread and dependency-size tests.

## 上流更新 / Updating upstream

### 日本語

1. [SOURCE](vendor/open-cosmo/SOURCE) のリビジョンを確認し、専用ブランチで3クレートと両ライセンスを更新します。
2. 縮小したワークスペース設定と両方の Cargo.lock を照合し、上記の試験を実行します。
3. 型名とフィールド名の削除、未登録操作の拒否、更新失敗時の履歴保持を確認します。サブグラフや Protobuf を配備する場合は事前に `wgc subgraph check` を実行します。

### English

1. Check the revision in [SOURCE](vendor/open-cosmo/SOURCE). Update the three crates and both licenses on a dedicated branch.
2. Review the reduced workspace manifest and both Cargo.lock files. Run the checks above.
3. Verify removal detection, unknown operation rejection and preserved history on failures. Require `wgc subgraph check` before deploying subgraph or Protobuf changes.

## 比較方法 / Comparing builds

```powershell
(cargo tree --locked --prefix none -e normal | ForEach-Object { ($_ -split ' ')[0] } | Sort-Object -Unique).Count
Get-Item target/wasm32-unknown-unknown/release/rfarea.wasm | Select-Object Length
```

同じツールチェーンとターゲットで比較します。未使用コードはリンク時に除去されるため、サーバーの性能判断には実際に操作を実行する負荷試験が必要です。

Compare revisions with the same toolchain and target. Linking can discard unused code. Measure server performance under actual operation traffic.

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

After relocation, rebuild the shared library and point `RFAREA_LIB` to the new file before testing Python.

移行後は共有ライブラリを再ビルドし、`RFAREA_LIB` を新しいファイルに設定して Python を検証します。

## 2026-12-16 / Verification on drive F / F ドライブでの再検証

On drive F, seven default tests, four tests without default features and two Python tests passed using the rebuilt DLL.

F ドライブで既定構成7件、既定機能を外した構成4件、再ビルドした DLL を使う Python 2件が合格しました。

Set RFAREA_LIB to the rebuilt DLL before running the binding tests.

バインディング試験では RFAREA_LIB に再ビルドした DLL を指定します。

~~~sh
cargo test --locked --no-default-features
~~~

## 2026-12-17 / Android device check

Android ARM64 was built with the NDK and run on the connected Android 15 (API 35) device. Rust text escaping, grid bounds and the exported C ABI passed.

NDK で Android ARM64 版をビルドし、接続済みの Android 15（API 35）実機で実行しました。Rust の文字列エスケープ、グリッド境界値、公開 C ABI のテストが合格しました。

~~~sh
cargo build --locked --no-default-features --target aarch64-linux-android
~~~

## Web runtime selection / Web実行方式

Prefer static HTML for non-interactive pages. Use Hyper + Tokio for request-specific rendering and secrets, JavaScript for ordinary interaction, and WASM for offline or explicitly marked high-frequency controls. Keep frame-sensitive work local and send only committed state through trusted GraphQL or generated ConnectRPC/gRPC. Browser delivery uses compiled HTML/CSS/JavaScript and same-origin WASM glue, with a registered JavaScript fallback. Measure frame time and input delay; 60 FPS is a target, not a guarantee. Reaxt and RFaRea expose related but separately tested selection layers. RHTML, RCSS, RJavaScript, RTypeScript and RBootStrap require compatible build adapters before use.

非対話ページには静的HTMLを優先します。リクエスト依存の描画や秘密情報にはHyper + Tokio、通常の操作にはJavaScript、オフラインまたは明示した高頻度操作にはWASMを使います。フレーム時間に敏感な処理は端末内に置き、確定した状態だけを許可済みGraphQLまたは生成済みConnectRPC/gRPCで送ります。ブラウザーにはビルド済みHTML/CSS/JavaScriptと同一オリジンのWASM glue を配信し、登録済みJavaScriptへフォールバックします。フレーム時間と入力遅延を測定します。60 FPSは目標であり保証値ではありません。ReaxtとRFaReaの選択層は関連していますが、個別に試験します。RHTML、RCSS、RJavaScript、RTypeScript、RBootStrapは互換ビルドアダプターがある場合に使用します。

## RFaRea — migration checklist / 移行時の確認

`choose` defaults to static HTML without client code, Hyper + Tokio for request-dependent work, JavaScript for ordinary interaction, and WASM for offline or explicitly marked high-frequency work. Test defaults, explicit overrides and the registered JavaScript fallback.

`choose` の既定値は、非対話ページの静的 HTML、リクエスト依存処理の Hyper + Tokio、通常操作の JavaScript、オフラインまたは明示した高頻度処理の WASM です。既定値、明示指定、JavaScript フォールバックを検証します。

Record the revision, environment, expected and actual results. / 対象コミット、環境、期待値、実測値を記録します。

## RFaRea — proposed migration trial / 移行試験案

Preserve task-level `choose` defaults. Treat delivery of prebuilt HTML and activation of a WASM control as separate decisions. Review `rfarea_render_text` at the C boundary.

Check output capacity and UTF-8 byte lengths before copying. No direct Reaxt or RFastAPI dependency is required.

タスク単位の `choose` の既定値を維持します。生成済み HTML の配信と WASM 部品の起動を個別に判断し、C 境界の `rfarea_render_text` を点検します。

コピー前に出力容量と UTF-8 のバイト長を確認します。Reaxt や RFastAPI への直接依存は不要です。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

Automatic selection reduces configuration. Explicit placement makes performance predictable but needs ongoing review.

自動選択は設定を減らせます。明示指定は性能を予測しやすい反面、継続的な見直しが必要です。

**Trial proposal / 試行案**

Keep task defaults and compare overrides on slow networks and offline launches. Document each justified override.

タスク別の既定値を維持し、低速回線とオフライン起動で明示指定と比較して例外の根拠を残します。

Record the baseline, identical input, observed difference and reversal condition. / 基準構成、共通入力、実測差、元に戻す条件を記録します。

## VersionLessAPI migration / 移行手順

### 日本語
1. 変更対象と現行利用者を調査し、追加項目の互換性を検査します。
2. 任意フィールド・別名・新しい操作を先に追加し、既存の呼び出しを保ちます。
3. テストとスキーマ互換性検査を実施し、非推奨項目の利用状況を計測します。
4. 利用ゼロと移行手順を確認した後に限り、削除を別変更として提案します。

### English
1. Identify affected contracts and consumers, then check compatibility for proposed additions.
2. Add optional fields, aliases or operations first while preserving existing callers.
3. Run tests and schema compatibility checks, and measure use of deprecated contracts.
4. Propose removal separately, only after confirming zero usage and a documented migration path.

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