# pl2pl · Посібник для браузера · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Посібник для браузера

[Відкрити конвертер](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Після завантаження сторінки можна працювати без мережі. Вихідні файли залишаються на комп’ютері.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Виберіть файли, теку або батьківську теку. В останньому випадку виберіть проєкт серед її безпосередніх підпапок. Доступні також мережеві теки, які відкриває система.
2. **変換方法** — Виберіть режим із таблиці. B визначає мову за розширенням. Для C–F виберіть обидва формати й спробуйте приклад.
3. **open-cpu** — Перевірте список файлів і оцінку пам’яті. Введіть обсяг вільної пам’яті в MiB, щоб отримати попередження за порога 80%. За потреби розділіть файли на групи.
4. **変換する → ZIP** — Запустіть перетворення й завантажте ZIP. Перегляньте звіт і позначки TODO, потім протестуйте створений код.

| ID | Посібник для браузера | pl2pl |
| --- | --- | --- |
| A | Окреме перетворення | 20 + 10 |
| B | Змішана тека | Rust · Python · Go · C · Fortran |
| C | Операції з пам’яттю | 13 → 156 |
| D | Цілочислова арифметика | 35 → 1,190 |
| E | Статичний заголовок | 7 → 42 |
| F | Заголовок зі змінною | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Файли обробляються окремо. Перенесіть залежності та перевірте весь застосунок.

### B · Змішана тека

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Цілочислова арифметика · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl перетворює підтримувані операції з пам’яттю. RMojo використовує вбудований модуль rmem, а інші мови звертаються до C ABI бібліотеки RMojo-Memory через цілочислові дескриптори.

2RFaRea зчитує чотири байти й генерує код на Rust для відображення значення за допомогою RFaRea.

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
