# pl2pl · Anleitung für den Browser · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Anleitung für den Browser

[Konverter öffnen](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Nach dem Laden der Seite können Sie offline arbeiten. Die Quelldateien bleiben auf Ihrem Rechner.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Wählen Sie Dateien, einen Ordner oder dessen übergeordneten Ordner aus. Wählen Sie im letzten Fall das Projekt aus den direkten Unterordnern. Auch erreichbare Netzwerkfreigaben sind möglich.
2. **変換方法** — Wählen Sie einen Modus aus der Tabelle. B erkennt die Sprache an der Dateiendung. Wählen Sie bei C–F beide Formate und testen Sie das Beispiel.
3. **open-cpu** — Prüfen Sie die Dateiliste und den geschätzten RAM-Bedarf. Geben Sie den verfügbaren Speicher in MiB an, um ab 80 % gewarnt zu werden. Teilen Sie große Aufträge bei Bedarf auf.
4. **変換する → ZIP** — Starten Sie die Konvertierung und laden Sie das ZIP-Archiv herunter. Prüfen Sie den Bericht und die TODO-Hinweise und testen Sie den erzeugten Code.

Bei jeder Änderung der Dateiauswahl wird der Speicherbedarf neu geschätzt. Scheitert die Verarbeitung einer Datei, schließen Sie diese mit „このファイルを外す“ aus, prüfen Sie die übrigen Dateien und versuchen Sie es erneut. Modus D unterstützt nur die Addition und Subtraktion ganzer Zahlen.

Geben Sie die Formel ein, wählen Sie die Sprache und klicken Sie auf „計算する“. Der Code gibt zuerst den Zähler und dann den Nenner des vorberechneten Bruchs aus. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Anleitung für den Browser | pl2pl |
| --- | --- | --- |
| A | Einzelkonvertierung | 20 + 10 |
| B | Gemischter Ordner | Rust · Python · Go · C · Fortran |
| C | Speicheroperationen | 13 → 156 |
| D | Ganzzahlrechnung | 35 → 1,190 |
| E | Feste Überschrift | 7 → 42 |
| F | Überschrift mit Variable | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Dateien werden einzeln verarbeitet. Übertragen Sie die Abhängigkeiten separat und prüfen Sie die gesamte Anwendung.

### B · Gemischter Ordner

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Ganzzahlrechnung · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl übersetzt unterstützte Speicheroperationen. RMojo nutzt das integrierte Modul rmem. Andere Sprachen greifen über ganzzahlige Handles auf die C-ABI von RMojo-Memory zu.

2RFaRea liest vier Bytes und erzeugt Rust-Code, der den Wert mit RFaRea anzeigt.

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
