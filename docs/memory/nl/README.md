# pl2pl · Handleiding voor de browser · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Handleiding voor de browser

[Converter openen](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Zodra de pagina is geladen, kun je offline werken. De bronbestanden blijven op je computer.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Selecteer bestanden, een map of de bovenliggende map. Kies in het laatste geval een project uit de direct onderliggende mappen. Je kunt ook toegankelijke netwerkmappen gebruiken.
2. **変換方法** — Kies een modus uit de tabel. B herkent de taal aan de extensie. Kies voor C–F beide formaten en probeer het voorbeeld.
3. **open-cpu** — Controleer de bestanden en het geschatte geheugengebruik. Vul het beschikbare geheugen in MiB in voor een waarschuwing bij 80%. Splits de taak zo nodig op.
4. **変換する → ZIP** — Start de conversie en download het ZIP-bestand. Controleer het rapport en de TODO-markeringen en test de gegenereerde code.

De geheugenschatting wordt bijgewerkt zodra je de selectie wijzigt. Als de conversie van een bestand mislukt, sluit je het uit met ‘このファイルを外す’. Controleer de overige bestanden en probeer het opnieuw. In modus D kun je alleen gehele getallen optellen en aftrekken.

Voer de formule in, kies de programmeertaal en klik op ‘計算する’. De code toont eerst de teller en dan de noemer van de vooraf berekende breuk. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Handleiding voor de browser | pl2pl |
| --- | --- | --- |
| A | Afzonderlijke conversie | 20 + 10 |
| B | Gemengde map | Rust · Python · Go · C · Fortran |
| C | Geheugenbewerkingen | 13 → 156 |
| D | Gehele getallen | 35 → 1,190 |
| E | Vaste kop | 7 → 42 |
| F | Kop met variabele | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Bestanden worden afzonderlijk verwerkt. Migreer de afhankelijkheden apart en test de volledige toepassing.

### B · Gemengde map

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Gehele getallen · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl vertaalt ondersteunde geheugenbewerkingen. RMojo gebruikt de ingebouwde module rmem. Andere talen roepen de C-ABI van RMojo-Memory aan met gehele getallen als handles.

2RFaRea leest vier bytes en genereert Rust-code die de waarde met RFaRea weergeeft.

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
