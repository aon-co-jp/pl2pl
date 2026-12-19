

# Resume / 引っ越し用再開文 · 2026-12-19

https://github.com/aon-co-jp/pl2pl.git

Base de682681413fdbb170d79e98beb81ae65873b9dc. Locate this change with git log -1 -- docs/RESUME.md. Check local changes and remote HEAD before continuing.

AGENTS、POLICY、PORTING、日英READMEを読み、REST不使用で継続。軽量計算器25言語、Rust 6試験、600方向の往復、WSLで従来8言語と無出力Goが合格。追加分の実行結果は [調査記録](RESEARCH.md) を参照。公開版は未検証。

次は新しい OTP で Gleam 1.19.2 を再検証。Google 検索を再確認し、Wisp・NestJS、Mojo、姉妹プロジェクトの変換と共通IR、aruaru-db と aruaru-llm の組み合わせ判定を継続。各回の変更・未検証事項・push・VPS・公開状況と再開文を更新。

## 2026-12-19 / Runtime checks / 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

WSL Ubuntu 24.04 で Julia 1.10.10、Nim 1.6.14、Crystal 1.11.2、Gleam 1.9.1（gleam_stdlib 0.44.0、Erlang OTP 25）が整数変数1個の往復試験に合格し、42、-8、0 を出力しました。Gleam の初回実行時にはパッケージの取得が必要です。

`bash tests/portable-extra.sh /path/to/pl2pl-portable`
