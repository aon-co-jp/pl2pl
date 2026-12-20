# pl2pl · Browser user guide · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Browser user guide

[Open the converter](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Once the page loads, you can work offline. Source files stay on your PC.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Select files, a folder or its parent. For a parent folder, choose a project directly inside it. Network shares accessible to your OS also work.
2. **変換方法** — Choose a mode from the table. B detects sources by extension. For C–F, choose both formats and try the sample input.
3. **open-cpu** — Review the files and estimated RAM. Enter available MiB for a warning at 80% usage. Split the input if memory is tight.
4. **変換する → ZIP** — Start conversion, then download the ZIP. Review the report and TODOs and test the generated code.

Change the checked files to update the memory estimate. If one file fails in a batch, select “このファイルを外す” to exclude it, review the remaining files and retry. Mode D supports integer addition and subtraction only. Decimals, fractions, multiplication and division are unsupported.

In the formula panel, enter an expression, choose a language and click “計算する”. The code prints the precomputed numerator and denominator in that order. `(1.5 + 1/3) × 2^2 = 22/3`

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
