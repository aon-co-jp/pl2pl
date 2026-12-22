# RMojo-Memory

RMojo-Memory ist eine Rust-Bibliothek für begrenzte Byte-Puffer mit einer stabilen, integerbasierten C-ABI. Programme übergeben Handles, Offsets, Werte und Längen; rohe Aufruferzeiger werden nie an Rust übergeben. pl2pl verwendet diese ABI als gemeinsamen Vertrag für unterstützte Speicheroperationen.

## Sprachschnittstellen

Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby und GnuCOBOL wurden in den unten beschriebenen Tests ausgeführt. Modular Mojo 1.3.0 lud die Rust-Bibliothek unter Linux über `OwnedDLHandle`. Für VC++ gibt es Header und Beispiel, MSVC wurde jedoch nicht getestet. Java, Go und weitere ABI-Wege sind nur dokumentiert.

## Operationen und Grenzen

- Allokieren und Freigeben, Füllen, Kopieren ohne Überlappung, überlappungssicheres Verschieben, Bytevergleich sowie Little-Endian-`u32` lesen und schreiben.
- Höchstens 20.000.000 Byte pro Puffer, insgesamt 64 MiB und 4.096 Handles.
- `memcpy` lehnt überlappende Bereiche ab; bei möglicher Überlappung `memmove` verwenden. `memcmp` liefert -1, 0 oder 1.
- Die ABI stellt keine rohen Rust-Zeiger, kein `MaybeUninit` und keine ungeprüften Layout-Casts bereit. Jeden Puffer mit `free` freigeben.

## Bauen und testen

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Der Bibliothekstest lief unter WSL Ubuntu 24.04. Mojo 1.3.0 lud die Rust-`cdylib` mit `OwnedDLHandle` und gab `90`, `-1`, `120` und `305419896` aus. Die Zwei-Eingaben-pl2pl-Matrix bestand mit Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby und GnuCOBOL; generierter Code wurde dabei nicht mit dem offiziellen Mojo-Compiler übersetzt. VC++, Java, Go und weitere Plattformen sind noch ungeprüft.

Siehe [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) und [RESUME.md](RESUME.md).
