# pl2pl · Руководство для браузера · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Руководство для браузера

[Открыть конвертер](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · После загрузки страницы можно работать без сети. Исходные файлы остаются на компьютере.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Выберите файлы, папку или родительскую папку. В последнем случае выберите проект из вложенных папок первого уровня. Можно использовать сетевые папки, доступные системе.
2. **変換方法** — Выберите режим в таблице. B определяет язык по расширению. Для C–F выберите оба формата и попробуйте пример.
3. **open-cpu** — Проверьте список файлов и оценку памяти. Укажите доступную память в MiB, чтобы получить предупреждение при достижении 80 %. При необходимости разделите файлы на группы.
4. **変換する → ZIP** — Запустите преобразование и скачайте ZIP. Проверьте отчёт и пометки TODO, затем протестируйте полученный код.

| ID | Руководство для браузера | pl2pl |
| --- | --- | --- |
| A | Отдельное преобразование | 20 + 10 |
| B | Смешанная папка | Rust · Python · Go · C · Fortran |
| C | Операции с памятью | 13 → 156 |
| D | Целочисленные вычисления | 35 → 1,190 |
| E | Статический заголовок | 7 → 42 |
| F | Заголовок с переменной | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Файлы обрабатываются по отдельности. Перенесите зависимости и проверьте всё приложение.

### B · Смешанная папка

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Целочисленные вычисления · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl преобразует поддерживаемые операции с памятью. RMojo использует встроенный модуль rmem. Другие языки обращаются к C ABI библиотеки RMojo-Memory через целочисленные дескрипторы.

2RFaRea считывает четыре байта и создаёт код на Rust для вывода значения с помощью RFaRea.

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
