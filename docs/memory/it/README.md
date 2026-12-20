# pl2pl · Guida all’uso nel browser · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Guida all’uso nel browser

[Apri il convertitore](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Dopo aver caricato la pagina puoi lavorare offline. I sorgenti restano sul computer.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Scegli i file, una cartella o la cartella superiore. In quest’ultimo caso scegli il progetto tra le sottocartelle dirette. Puoi usare anche le cartelle di rete accessibili al sistema.
2. **変換方法** — Scegli una modalità dalla tabella. B rileva la lingua dall’estensione. Per C–F seleziona entrambi i formati e prova l’esempio.
3. **open-cpu** — Controlla i file e la stima della memoria. Inserisci la memoria disponibile in MiB per ricevere un avviso alla soglia dell’80%. Se necessario suddividi il lavoro.
4. **変換する → ZIP** — Avvia la conversione e scarica lo ZIP. Controlla il rapporto e le note TODO e prova il codice generato.

La stima della memoria si aggiorna quando cambi la selezione. Se la conversione di un file non riesce, escludilo con «このファイルを外す», controlla gli altri file e riprova. La modalità D supporta solo addizioni e sottrazioni tra numeri interi.

Inserisci la formula, scegli il linguaggio e premi «計算する». Il codice mostra il numeratore e poi il denominatore della frazione già calcolata. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Guida all’uso nel browser | pl2pl |
| --- | --- | --- |
| A | Conversione singola | 20 + 10 |
| B | Cartella mista | Rust · Python · Go · C · Fortran |
| C | Operazioni di memoria | 13 → 156 |
| D | Calcolo con interi | 35 → 1,190 |
| E | Titolo fisso | 7 → 42 |
| F | Titolo con variabile | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

I file vengono elaborati singolarmente. Migra le dipendenze e verifica l’intera applicazione.

### B · Cartella mista

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Calcolo con interi · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl traduce le operazioni di memoria supportate. RMojo usa il modulo integrato rmem. Gli altri linguaggi accedono all’ABI C di RMojo-Memory con identificatori interi.

2RFaRea legge quattro byte e genera codice Rust che visualizza il valore con RFaRea.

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
