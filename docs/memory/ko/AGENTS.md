# pl2pl · 버퍼 연산 변환 · AGENTS

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

범위를 벗어난 읽기와 영역 중첩을 테스트하고 변환, 컴파일, 실행 결과를 각각 기록하세요.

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
