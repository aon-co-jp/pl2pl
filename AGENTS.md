# pl2pl — Codex / ChatGPT

## Working in pl2pl

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

The portable calculator accepts a single integer variable. Compare printed values after conversion and test overflow rejection at ±1000000000.

Keep offline conversion, compiler checks and execution results separate.

ポータブル計算例で扱える整数変数は1個です。変換前後の出力を比較し、±1000000000 が拒否されることも確認します。

オフライン変換、コンパイル、実行の結果を分けて記録します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.
