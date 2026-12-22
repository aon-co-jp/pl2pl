# RMojo-Memory

RMojo-Memory is een Rust-bibliotheek voor begrensde bytebuffers met een stabiele C-ABI op basis van integerhandles. Programma's wisselen handles, offsets, waarden en lengtes uit; ruwe pointers van de aanroeper worden nooit aan Rust doorgegeven. pl2pl gebruikt deze ABI als gedeeld contract voor ondersteunde geheugenbewerkingen.

## Taalinterfaces

De hieronder beschreven tests hebben Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby en GnuCOBOL uitgevoerd. Modular Mojo 1.3.0 heeft de Rust-bibliotheek via `OwnedDLHandle` geladen op Linux. Voor VC++ zijn een header en voorbeeld beschikbaar, maar MSVC is niet getest. Java, Go en de overige ABI-routes zijn alleen gedocumenteerd.

## Bewerkingen en limieten

- Alloceren en vrijgeven, vullen, kopiëren zonder overlap, overlapveilig verplaatsen, bytes vergelijken en little-endian `u32` lezen/schrijven.
- Maximaal 20.000.000 bytes per buffer, totaal 64 MiB en 4.096 handles.
- `memcpy` weigert overlappende gebieden; gebruik `memmove` als overlap mogelijk is. `memcmp` retourneert -1, 0 of 1.
- De ABI stelt geen ruwe Rust-pointers, `MaybeUninit` of ongecontroleerde layout-casts beschikbaar. Geef elke buffer vrij met `free`.

## Bouwen en testen

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

De bibliotheektest is uitgevoerd op WSL Ubuntu 24.04. Mojo 1.3.0 laadde de Rust-`cdylib` via `OwnedDLHandle` en printte `90`, `-1`, `120`, `305419896`. De pl2pl-matrix met twee invoeren slaagde voor Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby en GnuCOBOL; de gegenereerde code is niet met de officiële Mojo-compiler gebouwd. VC++, Java, Go en andere platformen zijn nog niet gecontroleerd.

Zie [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) en [RESUME.md](RESUME.md).
