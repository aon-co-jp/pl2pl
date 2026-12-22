# pl2pl 移植・相互変換ガイド

Rust のメモリ操作と相互変換 · [日本語](docs/memory/ja/PORTING.md) · [English](docs/memory/en/PORTING.md) · [العربية](docs/memory/ar/PORTING.md) · [فارسی](docs/memory/fa/PORTING.md) · [Українська](docs/memory/uk/PORTING.md) · [Español](docs/memory/es/PORTING.md) · [Français](docs/memory/fr/PORTING.md) · [Deutsch](docs/memory/de/PORTING.md) · [Português](docs/memory/pt/PORTING.md) · [Italiano](docs/memory/it/PORTING.md) · [简体中文](docs/memory/zh-CN/PORTING.md) · [繁體中文](docs/memory/zh-TW/PORTING.md) · [한국어](docs/memory/ko/PORTING.md) · [Русский](docs/memory/ru/PORTING.md) · [हिन्दी](docs/memory/hi/PORTING.md) · [Bahasa Indonesia](docs/memory/id/PORTING.md) · [Tiếng Việt](docs/memory/vi/PORTING.md) · [ไทย](docs/memory/th/PORTING.md) · [Türkçe](docs/memory/tr/PORTING.md) · [Polski](docs/memory/pl/PORTING.md) · [Nederlands](docs/memory/nl/PORTING.md) · [বাংলা](docs/memory/bn/PORTING.md) · [Svenska](docs/memory/sv/PORTING.md)


この文書は [PORTING.md](PORTING.md) の日本語向け作業ガイドです。既存の変換器の履歴と細かな仕様は英語版PORTINGを参照してください。

## 変換工程

1. 入力プロジェクトの言語、フレームワーク、ビルドマニフェスト、ネイティブ拡張、FFI、プロセス呼び出しを棚卸しします。
2. 実行可能なホストコード、Go/Rustなどの依存部品、ビルド時ツール、実行環境を分類します。見つからないABIや型・長さ・所有権情報は推測せず診断します。
3. 対応する構文を中間表現へ写し、元のホスト言語から別のホスト／サーバー構成へ移す部分と、既存Go/Rustモジュールを呼び続ける境界を別々に出力します。
4. 一つのサービスにつき主サーバーを一つ選びます。サービス間はGraphQL Federation、ConnectRPC/gRPC、イベントを使い、RESTは新設しません。
5. C ABI/JNI/PyO3などのバインディング、各コンパイラー実行、出力比較を個別に検証します。未実行のターゲットは未確認と記録します。

## 主要な移行先

- DjangoからはDjangoの設定・ORM・ミドルウェアを持つPythonアプリとして扱います。FastAPI/RFastAPIへ移す場合は別のサーバー設計として変換します。
- FastAPIとRFastAPIは別ランタイムです。互換検証に合格した機能だけを移植対象とします。
- RustサービスはAxum、Poem、RPoemから一つを選択できます。RPoReaはRPoem+Reaxtの統合先として扱い、同梱する姉妹依存の版と動作を確認します。
- Mojo+RFaRea、RMojo+RFaReaはクライアント側GraphQL合成です。RFaReaはサーバーではありません。
- RMojo+RFastAPIはPython互換コードをRustサーバーへ接続する構成です。CPythonモジュールの動作をRMojoでも確認できるまではConnect/gRPCなど明示的な境界を使います。
- Java/PHP/PythonからGo/Rustを使う既存アプリでは、ネイティブモジュールを残した混在移行を可能にします。全面的な言語置換とは区別します。

## 低メモリ操作の移植

`memcpy`、`memmove`、`memset`、`memcmp`、初期化状態、構造体レイアウトを個別に識別します。安全な範囲情報を得られるときだけスライスや配列へ変換します。範囲が不明な生ポインターは明示的な危険箇所として残します。他言語からRust処理を使う場合は検査付き整数ハンドルABIを優先します。

現在の正規メモリスニペット対応・試験状態は [連携構成カタログ](docs/INTEROP-STACKS.ja.md) に記録します。往復変換の成功と各ターゲットの実行成功は別の証拠です。

## CからRustへの変換

C2Rust形式の出力は移行の第一段階です。C2Rust方針のとおり、生成結果がコンパイル可能でもメモリ安全とは限りません。元のCとRustを同じfixtureで実行し、出力を比較してから段階的に安全なRustへ改善します。
