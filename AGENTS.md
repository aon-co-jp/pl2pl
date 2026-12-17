# pl2pl — Codex / ChatGPT

## Working in pl2pl

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

The portable calculator accepts a single integer variable. Compare printed values after conversion and test overflow rejection at ±1000000000.

Keep offline conversion, compiler checks and execution results separate.

ポータブル計算例で扱える整数変数は1個です。変換前後の出力を比較し、±1000000000 が拒否されることも確認します。

オフライン変換、コンパイル、実行の結果を分けて記録します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.

## pl2pl — proposal review / 設計案の確認

Treat aruaru-llm recommendations as advisory. Flag unsupported Hook lifecycles and overlapping memory copies for manual review.

aruaru-llm の提案は判断材料とし、未対応の Hook ライフサイクルと領域が重なるコピーは手動確認の対象にします。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)
