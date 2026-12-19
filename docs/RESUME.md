# Resume / 引っ越し用再開文 · 2026-12-19

https://github.com/aon-co-jp/pl2pl.git · git log -1 -- docs/RESUME.md

AGENTS、POLICY、PORTING、日英READMEを確認。35言語1190方向、見出し30形式870方向の往復とEdge描画30件、Rust 274件、Python・Rust・Node.js分類、Connect模擬と更新判定4件が合格。 [描画](RENDER.md) · [AI](AI-BRIDGE.md)。公開バイナリとVPS未更新。次は実モデルの隔離試験、各姉妹プロジェクトへの接続、Google検索再確認。Rnpm 6905cf0 は設計のみ。完成後の運用先は https://easy-web.tokyo/rnpm 。open-calendar 5f93a10 は実機検証が残る。

## Earlier evidence / 過去の記録

/ 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

WSL Ubuntu 24.04 で Julia 1.10.10、Nim 1.6.14、Crystal 1.11.2、Gleam 1.9.1（gleam_stdlib 0.44.0、Erlang OTP 25）が整数変数1個の往復試験に合格し、42、-8、0 を出力しました。Gleam の初回実行時にはパッケージの取得が必要です。

`bash tests/portable-extra.sh /path/to/pl2pl-portable`
