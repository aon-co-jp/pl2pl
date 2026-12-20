# pl2pl · Instrukcja obsługi w przeglądarce · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Instrukcja obsługi w przeglądarce

[Otwórz konwerter](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Po załadowaniu strony można pracować offline. Pliki źródłowe pozostają na komputerze.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Wybierz pliki, folder lub folder nadrzędny. W ostatnim przypadku wybierz projekt bezpośrednio w nim. Możesz też użyć folderów sieciowych dostępnych w systemie.
2. **変換方法** — Wybierz tryb z tabeli. B rozpoznaje język po rozszerzeniu. W trybach C–F wybierz oba formaty i wypróbuj przykład.
3. **open-cpu** — Sprawdź listę plików i szacowane zużycie pamięci. Wpisz dostępną pamięć w MiB, aby otrzymać ostrzeżenie przy 80%. W razie potrzeby podziel zadanie na części.
4. **変換する → ZIP** — Uruchom konwersję i pobierz ZIP. Przejrzyj raport i oznaczenia TODO, a potem przetestuj wygenerowany kod.

Zmiana zaznaczenia powoduje ponowne oszacowanie zapotrzebowania na pamięć. Jeśli konwersja jednego z plików się nie powiedzie, pomiń go przyciskiem „このファイルを外す”, sprawdź pozostałe i spróbuj ponownie. Tryb D obsługuje tylko dodawanie i odejmowanie liczb całkowitych.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) Kliknij „数式を計算”, wybierz język, a następnie kliknij „計算する” i „コードを保存”. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Instrukcja obsługi w przeglądarce | pl2pl |
| --- | --- | --- |
| A | Konwersja pojedyncza | 20 + 10 |
| B | Folder mieszany | Rust · Python · Go · C · Fortran |
| C | Operacje na pamięci | 13 → 156 |
| D | Arytmetyka całkowita | 35 → 1,190 |
| E | Stały nagłówek | 7 → 42 |
| F | Nagłówek ze zmienną | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Każdy plik jest przetwarzany osobno. Przenieś zależności oddzielnie i sprawdź całą aplikację.

### B · Folder mieszany

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Arytmetyka całkowita · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl przekształca obsługiwane operacje na pamięci. RMojo korzysta z wbudowanego modułu rmem. Inne języki wywołują funkcje ABI języka C w bibliotece RMojo-Memory za pomocą uchwytów całkowitoliczbowych.

2RFaRea odczytuje cztery bajty i generuje kod w języku Rust, który wyświetla wartość za pomocą RFaRea.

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
