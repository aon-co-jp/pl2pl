# Resume / 引っ越し用再開文 · 2026-12-19

https://github.com/aon-co-jp/pl2pl.git · checkout `pl2pl-fix`; `git status -sb` before editing.

AGENTS、POLICY、PORTING、英日READMEとC2Rust/連携カタログを更新中。今回の確認: `cargo test --locked --bin pl2pl` 280件合格、C2Rust gcc/rustc差分64 fixture合格、2入力のメモリ変換・実行マトリクスはPython、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby、GnuCOBOLで一致。Perl FFI、.NET 8、Modular Mojo 1.3.0をWSLに用意。公式Mojoの`RMojo-Memory/examples/demo.mojo`はRust共有ライブラリを`OwnedDLHandle`で読み込み成功。F#生成のインデントを修正。日英文書と20言語READMEを整備。VPSの両サイトは動画変更をビルド・再起動済み。

次の作業: `pl2pl-fix`と`RMojo-Memory`の差分を確認してコミット・GitHub pushし、pl2plの英日文書ページをVPSへ配置・HTTP確認する。公式Mojoでpl2pl生成`.mojo`を実行する試験、MSVC/VC++、Java、Go、モバイル各ターゲットは未確認。公式Mojoの独立ライブラリ例が通ったことから生成コード互換を推定しない。 [描画](RENDER.md) · [AI](AI-BRIDGE.md)。Rnpmは設計のみ、運用先は https://easy-web.tokyo/rnpm 。open-calendarは実機検証が残る。

## Earlier evidence / 過去の記録

/ 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

WSL Ubuntu 24.04 で Julia 1.10.10、Nim 1.6.14、Crystal 1.11.2、Gleam 1.9.1（gleam_stdlib 0.44.0、Erlang OTP 25）が整数変数1個の往復試験に合格し、42、-8、0 を出力しました。Gleam の初回実行時にはパッケージの取得が必要です。

`bash tests/portable-extra.sh /path/to/pl2pl-portable`
