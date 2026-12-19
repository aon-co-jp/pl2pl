# pl2pl · বাফার অপারেশন রূপান্তর · AGENTS

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

সীমার বাইরে পড়া এবং আংশিকভাবে মিলে যাওয়া অঞ্চল পরীক্ষা করুন। রূপান্তর, কম্পাইল ও চালানোর ফল আলাদাভাবে লিখুন।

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
