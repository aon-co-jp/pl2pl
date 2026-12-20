# pl2pl · Guía de uso en el navegador · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Guía de uso en el navegador

[Abrir el conversor](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Tras cargar la página puedes trabajar sin conexión. Los archivos de origen permanecen en tu equipo.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Elige archivos, una carpeta o su carpeta superior. En este último caso, selecciona el proyecto entre las subcarpetas directas. También puedes usar carpetas de red accesibles desde el sistema.
2. **変換方法** — Elige un modo de la tabla. B detecta el origen por la extensión. En C–F, selecciona ambos formatos y prueba el ejemplo.
3. **open-cpu** — Revisa los archivos y la memoria estimada. Introduce la memoria disponible en MiB para recibir un aviso al alcanzar el 80 %. Si falta memoria, divide el trabajo en lotes.
4. **変換する → ZIP** — Inicia la conversión y descarga el ZIP. Revisa el informe y las marcas TODO, y prueba el código generado.

Al cambiar la selección se vuelve a estimar la memoria necesaria. Si falla un archivo del lote, pulsa «このファイルを外す» para excluirlo, revisa los demás y vuelve a intentarlo. El modo D solo permite sumar y restar números enteros.

Introduce la fórmula, elige el idioma de programación y pulsa «計算する». El código muestra el numerador y el denominador de la fracción ya calculada. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Guía de uso en el navegador | pl2pl |
| --- | --- | --- |
| A | Conversión individual | 20 + 10 |
| B | Carpeta mixta | Rust · Python · Go · C · Fortran |
| C | Operaciones de memoria | 13 → 156 |
| D | Cálculo con enteros | 35 → 1,190 |
| E | Encabezado fijo | 7 → 42 |
| F | Encabezado con variable | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Los archivos se procesan por separado. Migra las dependencias y comprueba la aplicación completa.

### B · Carpeta mixta

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Cálculo con enteros · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl traduce las operaciones de memoria admitidas. RMojo usa el módulo integrado rmem. Los enlaces de otros lenguajes llaman a la ABI de C de RMojo-Memory con identificadores enteros.

2RFaRea lee cuatro bytes y genera código Rust que muestra el valor mediante RFaRea.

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
