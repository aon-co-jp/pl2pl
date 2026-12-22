# RMojo-Memory

RMojo-Memory è una libreria Rust per buffer di byte con limiti e ABI C stabile basata su handle interi. I programmi scambiano handle, offset, valori e lunghezze; i puntatori grezzi del chiamante non vengono mai passati a Rust. pl2pl usa questa ABI come contratto comune per le operazioni di memoria supportate.

## Interfacce per linguaggio

Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby e GnuCOBOL sono stati eseguiti nei test descritti sotto. Modular Mojo 1.3.0 ha caricato la libreria Rust tramite `OwnedDLHandle` su Linux. VC++ dispone di header ed esempio, ma MSVC non è stato verificato. Java, Go e le altre interfacce ABI sono solo documentate.

## Operazioni e limiti

- Allocazione e rilascio, riempimento, copia senza sovrapposizione, spostamento sicuro con sovrapposizione, confronto di byte e lettura/scrittura `u32` little-endian.
- Massimo di 20.000.000 byte per buffer, 64 MiB complessivi e 4.096 handle.
- `memcpy` rifiuta le regioni sovrapposte; usare `memmove` se possono sovrapporsi. `memcmp` restituisce -1, 0 o 1.
- L’ABI non espone puntatori Rust grezzi, `MaybeUninit` o cast di layout non verificati. Rilasciare ogni buffer con `free`.

## Compilazione e test

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Il test della libreria è stato eseguito su WSL Ubuntu 24.04. Mojo 1.3.0 ha caricato la `cdylib` Rust con `OwnedDLHandle` e ha stampato `90`, `-1`, `120` e `305419896`. La matrice pl2pl con due input è passata con Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby e GnuCOBOL; non ha compilato il codice generato con il compilatore ufficiale Mojo. VC++, Java, Go e le altre piattaforme restano da verificare.

Vedere [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) e [RESUME.md](RESUME.md).
