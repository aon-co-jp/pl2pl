# pl2pl · Browser user guide · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Browser user guide

[Open the converter](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Once the page loads, you can work offline. Source files stay on your PC.

### Convert files with the mouse

[Open the illustrated controls](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help)

| Input | Click first | Next action |
| --- | --- | --- |
| One file | ファイルを選ぶ | Double-click the file name |
| A folder | フォルダーを選ぶ | Click the folder once and confirm |
| One project in a parent folder | 親から選ぶ | Select the parent and choose the project under 直下のプロジェクト |

For a network share, open Network or a mapped drive in the picker. Check the folder and file count before confirming a browser prompt.

1. Click the arrow beside **変換方法**. For mixed languages choose B, then click the target language.
2. Expand **変換するファイルを確認・変更**. Scroll with the mouse wheel and clear unwanted checkboxes. Click 次へ for the next 50 files.
3. Review the **open-cpu** estimate. Enter available MiB to receive a warning at 80% or above. Reduce the selection and check again.
4. Click **変換する**. Once complete, click **変換結果をダウンロード（ZIP）**. Read `PL2PL-REPORT.txt` and check the TODOs. If one file fails, review its name and click このファイルを外す to exclude it before retrying.

### Try a formula or vector

No files are needed. Click **数式を計算** at the top and pick a language. Leave `(1.5 + 1/3) × 2^2` in place and click **計算する** to see `22/3`. Click **コードを保存**.

Click **微分・積分・ベクトル** and select 内積 (dot product). With `1,2,3` and `4,5,6`, click **計算する** to see `32`. Pick a language and click the save link. Generated programs support 35 languages plus Fortran. Rounding may affect results. Bash requires awk. File conversion mode D handles integer addition and subtraction only.

| ID | Browser user guide | pl2pl |
| --- | --- | --- |
| A | Individual conversion | 20 + 10 |
| B | Mixed folder | Rust · Python · Go · C · Fortran |
| C | Memory operations | 13 → 156 |
| D | Integer arithmetic | 35 → 1,190 |
| E | Static heading | 7 → 42 |
| F | Bound heading | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Files are converted individually. Migrate dependencies separately and verify the whole application.

### B · Mixed folder

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Integer arithmetic · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl translates supported memory operations. RMojo uses its built-in rmem module. Foreign bindings call the RMojo-Memory C ABI with integer handles.

2RFaRea reads four bytes and generates Rust code that displays the value using RFaRea.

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
