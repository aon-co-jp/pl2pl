# pl2pl · ブラウザー版の使い方 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## ブラウザー版の使い方

[変換画面を開く](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · 読み込み後はオフラインでも使えます。ソースはPC内で処理されます。

### マウスで変換する

[図を見ながら操作する](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help)

| 変換したいもの | 最初にクリック | 次にすること |
| --- | --- | --- |
| 1つのファイル | ファイルを選ぶ | ファイル名をダブルクリック |
| フォルダーの中身 | フォルダーを選ぶ | フォルダー名を1回クリックして決定 |
| 親フォルダーの中の1プロジェクト | 親から選ぶ | 親を指定して「直下のプロジェクト」から名前を選択 |

共有先は選択画面の「ネットワーク」か接続済みドライブを開きます。ブラウザーに確認が出たら、フォルダー名と件数を確認して続行します。

1. **変換方法** の右端をクリックします。複数の言語をまとめるときは B を選び、変換先をクリックします。
2. **変換するファイルを確認・変更** を開き、ホイールで一覧を動かします。不要な行のチェックを外し、51件目以降は「次へ」をクリックします。
3. **open-cpu** の推定必要メモリを確認します。空き容量を MiB で入力すると、その80%以上が必要な場合に警告が出ます。対象を減らして再確認します。
4. **変換する** をクリックし、完了したら **変換結果をダウンロード（ZIP）** を押します。ZIP 内の `PL2PL-REPORT.txt` と TODO を確認します。失敗時はファイル名を確認して「このファイルを外す」を押し、残りを再度変換できます。

### 数式とベクトルを試す

ファイル選択は不要です。上部の **数式を計算** をクリックし、言語を選びます。初期値 `(1.5 + 1/3) × 2^2` のまま **計算する** を押すと `22/3` と表示されます。**コードを保存** をクリックします。

**微分・積分・ベクトル** をクリックし、演算を「内積」にします。`1,2,3` と `4,5,6` で **計算する** を押すと `32` です。言語を選び、保存リンクをクリックします。生成コードは35言語と Fortran に対応します。丸め誤差が生じる場合があります。Bash には awk が必要です。ファイル変換 D は整数の加減算に限られます。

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
