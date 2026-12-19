# pl2pl · การแปลงคำสั่งจัดการบัฟเฟอร์ · AGENTS

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

ทดสอบการอ่านเกินขอบเขตและช่วงข้อมูลที่ทับซ้อนกัน แยกบันทึกผลการแปลง การคอมไพล์ และการรัน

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
