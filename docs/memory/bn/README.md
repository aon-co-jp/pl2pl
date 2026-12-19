# pl2pl · বাফার অপারেশন রূপান্তর · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

pl2pl সমর্থিত মেমরি অপারেশনগুলো রূপান্তর করে। RMojo নিজস্ব rmem মডিউল ব্যবহার করে। অন্য ভাষাগুলো পূর্ণসংখ্যার হ্যান্ডেল দিয়ে RMojo-Memory-এর C ABI কল করে।

2RFaRea চার বাইট পড়ে এমন Rust কোড তৈরি করে যা RFaRea দিয়ে মানটি দেখায়।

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
