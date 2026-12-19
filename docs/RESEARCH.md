

# Evidence / 調査記録 · 2026-12-19

[Offline registry / オフライン台帳](../registry/research.json)

- [gleam](https://github.com/gleam-lang/stdlib) — js-executed
- [nim](https://github.com/nim-lang/Nim) — roundtrip
- [crystal](https://github.com/crystal-lang/crystal) — roundtrip
- [julia](https://github.com/JuliaLang/julia) — roundtrip
- [typescript](https://github.com/microsoft/TypeScript) — node-executed
- [wisp](https://github.com/gleam-wisp/wisp) — candidate
- [nestjs](https://github.com/nestjs/nest) — candidate

GitHub search confirmed gleam-lang/stdlib. Google returned HTTP 200 without a verifiable matching result. / GitHub 検索で gleam-lang/stdlib を確認。Google は応答のみで検索結果未確認。

Gleam 1.19.2 + gleam_stdlib 1.3.2 (JavaScript) and TypeScript via Node 26.5.0 printed 42 and -8. Erlang escript failed during compilation. / 両者の出力は 42 と -8。Erlang は escript のコンパイル中に失敗。

## 2026-12-19 / Runtime checks / 実行試験

Julia 1.10.10, Nim 1.6.14, Crystal 1.11.2 and Gleam 1.9.1 (gleam_stdlib 0.44.0, Erlang OTP 25) passed the one-variable calculator round trip and printed 42, -8 and 0 on WSL Ubuntu 24.04. The first Gleam run needs package access.

WSL Ubuntu 24.04 で Julia 1.10.10、Nim 1.6.14、Crystal 1.11.2、Gleam 1.9.1（gleam_stdlib 0.44.0、Erlang OTP 25）が整数変数1個の往復試験に合格し、42、-8、0 を出力しました。Gleam の初回実行時にはパッケージの取得が必要です。

`bash tests/portable-extra.sh /path/to/pl2pl-portable`

## Renderer evidence / 描画記録

[30 renderers](RENDER.md) · [AI sources](AI-BRIDGE.md) · GitHub search matched [React](https://github.com/facebook/react), [Vue](https://github.com/vuejs/core), [Phoenix LiveView](https://github.com/phoenixframework/phoenix_live_view). Google results unverified. / Google検索結果は未確認です。
