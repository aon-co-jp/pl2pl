# pl2pl · 瀏覽器版操作指南 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## 瀏覽器版操作指南

[開啟轉換工具](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · 頁面載入後即可離線使用。原始檔案會留在本機。

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — 選取檔案、資料夾或上一層資料夾。若選取上一層，請從直屬子資料夾中挑選專案。也可以使用系統能存取的網路共用資料夾。
2. **変換方法** — 依下表選擇模式。B 會根據副檔名判斷來源語言。使用 C 至 F 時，請選取來源與目標格式並試用範例。
3. **open-cpu** — 確認檔案清單與預估記憶體用量。輸入可用記憶體（MiB）後，預估用量達 80% 時會出現警告。若記憶體不足，請分批處理。
4. **変換する → ZIP** — 開始轉換並下載 ZIP。檢查報告與 TODO 標記，再測試產生的程式碼。

變更勾選的檔案後，系統會重新估算所需記憶體。批次轉換時，若有檔案轉換失敗，請按「このファイルを外す」排除該檔案，確認其餘檔案後再試一次。D 模式僅支援整數加減法。

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) 按一下「数式を計算」，選擇程式語言，再依序按「計算する」和「コードを保存」。 `(1.5 + 1/3) × 2^2 = 22/3`

| ID | 瀏覽器版操作指南 | pl2pl |
| --- | --- | --- |
| A | 個別轉換 | 20 + 10 |
| B | 混合語言資料夾 | Rust · Python · Go · C · Fortran |
| C | 記憶體操作 | 13 → 156 |
| D | 整數運算 | 35 → 1,190 |
| E | 靜態標題 | 7 → 42 |
| F | 繫結變數的標題 | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

檔案會逐一轉換。請另外移轉相依套件，並驗證整個應用程式。

### B · 混合語言資料夾

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · 整數運算 · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl 可轉換支援的記憶體操作。RMojo 使用內建的 rmem 模組，其他語言可透過整數控制代碼呼叫 RMojo-Memory 的 C ABI。

2RFaRea 讀取四個位元組，產生使用 RFaRea 顯示數值的 Rust 程式碼。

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
