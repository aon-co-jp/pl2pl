# pl2pl · Användarhandbok för webbläsaren · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Användarhandbok för webbläsaren

[Öppna konverteraren](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · När sidan har lästs in kan du arbeta offline. Källfilerna stannar på datorn.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Välj filer, en mapp eller dess överordnade mapp. I det sista fallet väljer du projektet bland de direkt underliggande mapparna. Du kan även använda nätverksmappar som systemet kommer åt.
2. **変換方法** — Välj ett läge i tabellen. B identifierar språket via filändelsen. För C–F väljer du båda formaten och provar exemplet.
3. **open-cpu** — Kontrollera filerna och det uppskattade minnesbehovet. Ange tillgängligt minne i MiB för att få en varning vid 80 %. Dela upp arbetet vid behov.
4. **変換する → ZIP** — Starta konverteringen och hämta ZIP-filen. Läs rapporten och TODO-markeringarna och testa den genererade koden.

Minnesbehovet beräknas på nytt när du ändrar urvalet. Om en fil inte kan konverteras väljer du ”このファイルを外す” för att utesluta den. Kontrollera resten och försök igen. Läge D stöder bara addition och subtraktion av heltal.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) Klicka på ”数式を計算”, välj språk och klicka på ”計算する” och sedan ”コードを保存”. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Användarhandbok för webbläsaren | pl2pl |
| --- | --- | --- |
| A | Enskild konvertering | 20 + 10 |
| B | Blandad mapp | Rust · Python · Go · C · Fortran |
| C | Minnesoperationer | 13 → 156 |
| D | Heltalsberäkning | 35 → 1,190 |
| E | Fast rubrik | 7 → 42 |
| F | Rubrik med variabel | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Filerna behandlas var för sig. Flytta beroenden separat och testa hela programmet.

### B · Blandad mapp

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Heltalsberäkning · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl översätter de minnesoperationer som stöds. RMojo använder den inbyggda modulen rmem. Andra språk anropar C-ABI:t i RMojo-Memory med heltal som handtag.

2RFaRea läser fyra byte och genererar Rust-kod som visar värdet med RFaRea.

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
