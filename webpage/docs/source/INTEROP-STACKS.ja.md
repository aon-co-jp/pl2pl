# 埋め込み言語・フレームワーク構成・Rust低メモリ連携

調査時点: 2026-12-19。ソースコード変換と、既存のコンパイル済み部品の呼び出しを区別します。ホスト言語の呼び出し側を書き換えただけで、埋め込みランタイムやネイティブ依存も変換できたとは扱いません。

## 組み込み・連携経路

| ホストアプリ | 既存Go部品 | 既存Rust部品 | 変換方針 |
|---|---|---|---|
| Java | Goの `c-shared` / cgo を狭いC ABIの背後に置くか、別プロセスのConnect/gRPCサービスにする。JNI/JNAの接着コードはホスト専用 | C ABIを公開する `cdylib`、または別プロセスのConnect/gRPCサービス。JNI/JNAの接着コードはホスト専用 | 対応構文のJava制御コードとアダプターだけを変換する。Go/Rust部品は依存として残し、ABI・ビルド・実行要件を報告する。 |
| PHP | FrankenPHPのGo拡張、またはGo共有ライブラリアダプター。PHPランタイムと拡張ロード環境を確認 | PHP専用拡張には `ext-php-rs`、PHP FFIが有効ならC ABIライブラリ | PHPパッケージやフレームワークの境界を保つ。共有ホスティングでFFIが有効とは仮定しない。 |
| Python | Go `c-shared` を薄いC ABIラッパー経由で使うか、分離したConnect/gRPCサービスにする | Python専用モジュールにはPyO3/maturin、または安定したC ABIに `ctypes` / CFFI | PythonパッケージAPIをラッパーとして保ち、インタープリター、wheel、OS、CPU構成を個別に試験する。 |
| Mojo / RMojo | プロセス分離には生成Connect/gRPCクライアントを優先。直接C ABIアダプターはMojoとRMojoを別々に試験 | 共通の低レベル経路は `RMojo-Memory` の整数ハンドルC ABI。公式Mojoの `OwnedDLHandle` とRMojoのネイティブ実装は別経路 | 公式Mojoでの動作からRMojoを、またはRMojoから公式Mojoを推定しない。 |

Java・PHP・Pythonプロジェクト内からGo/Rustソースや部品が見つかった場合は、ネイティブ依存として扱います。 `go.mod`、`cgo`、`Cargo.toml`、`JNI`、`FFI`、`ctypes`、拡張宣言などから境界を検出し、呼び出し方を維持して不明なABIは未解決として記録します。呼び出し元の書き換えでネイティブ実行ファイルまで変換したとは主張しません。

## 変換先アプリの構成

サービスごとに主サーバーフレームワークを1つ選びます。所有範囲が明確なら、別サービスに異なるフレームワークを使い、ConnectRPC/gRPC、GraphQL Federation、イベント連携で接続できます。これにより複数サーバーの重複起動やルート所有者の曖昧さを防ぎます。

| 構成 | 役割と連携境界 | 報告する制約 |
|---|---|---|
| Python + Django | Djangoアプリ。設定、ミドルウェア、ORM、WSGI/ASGI動作はDjangoアダプター内に保つ | DjangoとFastAPIのルート意味論は同一ではない。既存のDjango変換は部分対応。 |
| Python + FastAPI | Python ASGIサーバーアプリ。他サービスには生成Connect/gRPCクライアントを使う | 依存性注入、Pydanticモデル、ミドルウェア、非同期動作は検証済み範囲だけ保持する。 |
| Python + RFastAPI | Python互換の記述面を持つRustサーバー／ランタイム | FastAPIとの互換性は検証済み部分を明記し、すべてのASGI/Pythonパッケージが動くと仮定しない。 |
| Mojo + RFaRea | RFaReaのGraphQL操作・合成機能を使うMojo UI/クライアント | RFaReaはバックエンドサーバーではない。公式Mojoコンパイラーと対象ABIは別に試験する。 |
| RMojo + RFastAPI | Python互換境界を確認した範囲でRMojoアプリコードからRFastAPIランタイムを使う。未確認ならConnect/gRPCで接続 | RMojoのPython構文は部分対応。CPythonパッケージ互換を推定しない。 |
| Mojo + RFaRea / RMojo + RFaRea | 永続化・信頼済みGraphQL操作を通じたクライアント側合成 | 公式MojoとRMojoは別ターゲットとして扱う。REST APIは追加しない。 |
| Rust + Axum / Rust + Poem | RustサービスのサーバーとしてAxumまたはPoemを選ぶ | 明確なアダプター境界なしに一つのサーバーへ両方を重ねない。新しい内部REST APIは対象外。 |
| Rust + RPoem | Poem互換のRustサーバーエコシステムとしてRPoemを使う | 互換性はプロジェクト・機能単位で、上流Poemとの試験が必要。 |
| Rust + RPoRea | RPoemとReaxtを統合するRust製Web基盤 | サービス境界はGraphQL Federation/Connect/gRPC。同梱される姉妹依存を個別に検証する。 |

Node.jsは実行環境、NestJSはサーバーフレームワークです。Django、FastAPI、RFastAPI、Axum、Poem、RPoem、RPoReaは一つのアプリに重ねるものではなく、サービスごとの選択肢です。Reaxt/RFaReaによるクライアント合成はサーバーフレームワークとは別の層です。

## Rust低メモリ操作の共通利用

他言語から `RMojo-Memory` の整数ハンドルC ABIを呼び出します。ハンドル、オフセット、長さ、スカラー値を渡し、Rust `Vec` の生ポインターやRustレイアウト構造体を言語間契約にしません。Rust側でハンドル・整数変換・範囲を検査します。`memcpy` は重複範囲を拒否し、重複を意図する場合は `memmove` を使います。外国語ソースから `MaybeUninit`、任意のポインター演算、`bytemuck`、`zerocopy` のメモリ配置を推測しません。

現行の `pl2pl portable` メモリ部分集合は、RMojo、Python、Rust、C、C++、C#、F#、PHP、Perl、Ruby、および別アダプターのCOBOLの正規形式に対応します。往復変換ができても、各言語のコンパイラー／ランタイムで動く証明にはなりません。

## この環境での確認（2026-12-19）

- pl2pl単体テスト280件、CからRustのgcc/rustc差分試験64 fixtureが合格しました。追加した `memcpy.c` も比較対象です。
- 2種類の入力について、11形式間の全方向変換（合計242経路）が往復一致しました。
- 2入力ともPython、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby、GnuCOBOLで実行し、数値結果が一致しました。COBOLは符号付き固定幅表示のため、比較時に整数値へ正規化しています。表示文字列は異なります。
- 別途WSLでModular Mojo 1.3.0を実行し、`OwnedDLHandle`で`RMojo-Memory`を読み込むサンプルを確認しました。ただし`pl2pl`が生成するMojoソースは公式コンパイラーでコンパイルしていません。Java、Go、Django/FastAPIアプリのビルド、Axum/Poem/RPoem/RPoReaサーバー互換、Android、macOS、iOSもこのマトリクスでは未確認です。スニペット単位のFFI確認は、アプリ全体や各プラットフォームの互換性を示すものではありません。

## 調査資料

- [GoからJavaをJNIで呼ぶjnigi](https://github.com/timob/jnigi)
- [FrankenPHPのPHP用Go拡張](https://github.com/php/frankenphp/blob/main/docs/extensions.md)
- [共有ライブラリ経由でPHPからGoを使うphp-go](https://github.com/arnaud-lb/php-go)
- [Rust製PHP拡張ext-php-rs](https://github.com/extphprs/ext-php-rs)
- [GnuCOBOLの静的・動的CALL規則](https://gnucobol.sourceforge.io/doc/gnucobol.html)
- [InfoQ C2Rust移行の教訓](https://www.infoq.com/jp/news/2020/09/c2rust-transpiler/)
- [BigGo「CからRustへの自動変換：約束と危険性」](https://finance.biggo.jp/news/202511030804_Automatic_C_to_Rust_Translation_Debate)
