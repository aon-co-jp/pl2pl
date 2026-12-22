# RMojo-Memory

RMojo-Memory to biblioteka Rust ograniczonych buforów bajtowych ze stabilnym ABI C opartym na uchwytach całkowitych. Programy przekazują uchwyty, przesunięcia, wartości i długości; surowe wskaźniki wywołującego nie trafiają do Rust. pl2pl używa tego ABI jako wspólnego kontraktu dla obsługiwanych operacji pamięci.

## Interfejsy językowe

W opisanych niżej testach uruchomiono Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby i GnuCOBOL. Modular Mojo 1.3.0 załadował bibliotekę Rust przez `OwnedDLHandle` w systemie Linux. Dla VC++ dostępne są nagłówek i przykład, ale MSVC nie był testowany. Java, Go i pozostałe ścieżki ABI są tylko opisane.

## Operacje i limity

- Alokacja i zwalnianie, wypełnianie, kopiowanie bez nakładania, bezpieczne przy nakładaniu przenoszenie, porównywanie bajtów oraz odczyt/zapis `u32` little-endian.
- Maksymalnie 20 000 000 bajtów na bufor, łącznie 64 MiB i 4 096 uchwytów.
- `memcpy` odrzuca nakładające się obszary; gdy nakładanie jest możliwe, użyj `memmove`. `memcmp` zwraca -1, 0 lub 1.
- ABI nie udostępnia surowych wskaźników Rust, `MaybeUninit` ani niezweryfikowanych rzutowań układu. Każdy bufor zwalniaj przez `free`.

## Budowanie i testy

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Test biblioteki wykonano w WSL Ubuntu 24.04. Mojo 1.3.0 załadował Rust `cdylib` przez `OwnedDLHandle` i wypisał `90`, `-1`, `120`, `305419896`. Dwuwejściowa macierz pl2pl przeszła dla Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby i GnuCOBOL; kodu wynikowego nie kompilowano oficjalnym kompilatorem Mojo. VC++, Java, Go i pozostałe platformy nie są zweryfikowane.

Zobacz [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) i [RESUME.md](RESUME.md).
