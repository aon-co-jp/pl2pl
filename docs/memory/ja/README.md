# pl2pl · ブラウザー版の使い方 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## ブラウザー版の使い方

[変換画面を開く](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · 読み込み後はオフラインでも使えます。ソースはPC内で処理されます。

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — ファイル、フォルダー、または親フォルダーを選びます。親を選んだら直下のプロジェクトを指定します。OSから開ける共有フォルダーも使えます。
2. **変換方法** — 下の表から変換方法を選びます。B は拡張子で変換元を判定します。C〜F は変換元と変換先を選び、入力例で試せます。
3. **open-cpu** — 対象一覧と推定必要メモリを確認します。空き容量を MiB で入力すると、その80%以上が必要な場合に警告します。不足時は分割してください。
4. **変換する → ZIP** — 「変換する」を押し、完了後に ZIP を保存します。変換レポートと TODO を確認して、生成コードをテストしてください。

対象一覧でチェックを変更すると必要メモリを再計算します。複数件のうち1件で失敗した場合は「このファイルを外す」を押し、残りを確認して再度変換してください。D の演算は整数の加減算のみです。小数・分数・乗除算は未対応です。

数式パネルで式と言語を指定し「計算する」を押します。生成コードは計算済みの分子と分母を順に表示します。 `(1.5 + 1/3) × 2^2 = 22/3`

| ID | ブラウザー版の使い方 | pl2pl |
| --- | --- | --- |
| A | 個別変換 | 20 + 10 |
| B | 混在フォルダー | Rust · Python · Go · C · Fortran |
| C | メモリ操作 | 13 → 156 |
| D | 整数計算 | 35 → 1,190 |
| E | 固定見出し | 7 → 42 |
| F | 変数付き見出し | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

ファイル単位で処理します。依存関係の移植やアプリ全体の動作は保証しません。

### B · 混在フォルダー

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · 整数計算 · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl は対応するメモリ操作を変換します。RMojo は組み込みの rmem を使い、外部言語からは RMojo-Memory の C ABI を整数ハンドルで呼び出します。

2RFaRea は4バイトを読み取り、数値を表示する RFaRea の Rust コードを生成します。

RFaRea · memory

```rust
use rfarea::memory::{bytes, render_le, Buffer, MemoryError};

fn main() -> Result<(), MemoryError> {
    let mut data = [0_u8; 5];
    assert!(bytes::copy(&mut data[1..], &305419896_u32.to_le_bytes()));
    let direct = render_le(&data, 1)?;

    let mut buffer = Buffer::new(5)?;
    buffer.write_le(1, 305419896)?;
    let managed = buffer.render_le(1)?;
    assert_eq!(direct, managed);
    println!("{direct}");
    Ok(())
}
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
