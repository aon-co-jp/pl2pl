# RMojo-Memory

RMojo-Memory es una biblioteca Rust de buffers de bytes con límites y una ABI C estable basada en identificadores enteros. Los programas intercambian identificadores, desplazamientos, valores y longitudes; nunca pasan punteros sin procesar del llamador a Rust. pl2pl usa esta ABI como contrato común para las operaciones de memoria admitidas.

## Rutas por lenguaje

Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby y GnuCOBOL se ejecutaron en las pruebas descritas abajo. Modular Mojo 1.3.0 cargó la biblioteca Rust mediante `OwnedDLHandle` en Linux. VC++ tiene cabecera y ejemplo, pero MSVC no se probó. Java, Go y las demás rutas ABI solo están documentadas.

## Operaciones y límites

- Reserva y liberación, relleno, copia sin solapamiento, movimiento seguro con solapamiento, comparación de bytes y lectura/escritura `u32` little-endian.
- Máximo de 20.000.000 bytes por buffer, 64 MiB totales y 4.096 identificadores.
- `memcpy` rechaza regiones solapadas; use `memmove` cuando puedan solaparse. `memcmp` devuelve -1, 0 o 1.
- La ABI no expone punteros Rust sin procesar, `MaybeUninit` ni conversiones de diseño no verificadas. Libere cada buffer con `free`.

## Compilar y probar

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

La prueba de la biblioteca se ejecutó en WSL Ubuntu 24.04. Mojo 1.3.0 imprimió `90`, `-1`, `120` y `305419896` al usar `OwnedDLHandle`. La matriz de dos entradas de pl2pl pasó con Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby y GnuCOBOL; no compiló el código generado con el compilador oficial de Mojo. VC++, Java, Go y otras plataformas siguen sin verificarse.

Consulte [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) y [RESUME.md](RESUME.md).
