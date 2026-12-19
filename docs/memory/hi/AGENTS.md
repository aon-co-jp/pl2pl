# pl2pl · बफ़र संक्रियाओं का रूपांतरण · AGENTS

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

सीमा से बाहर पढ़ने और एक-दूसरे पर चढ़ते क्षेत्रों का परीक्षण करें। रूपांतरण, संकलन और निष्पादन के परिणाम अलग-अलग दर्ज करें।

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
