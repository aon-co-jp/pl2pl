# pl2pl · Conversión de operaciones con búferes · AGENTS

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

Prueba las lecturas fuera de los límites y los intervalos solapados. Registra por separado los resultados de conversión, compilación y ejecución.

Rust

```sh
# pl2pl
cargo test --locked --bin pl2pl
# RFaRea
cargo test --locked --lib --no-default-features --features memory
# RMojo-Memory
cargo test --locked
# 2RFaRea
cargo test --locked
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
