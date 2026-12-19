# pl2pl · تحويل عمليات الذاكرة · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

يحوّل pl2pl عمليات الذاكرة المدعومة. يستخدم RMojo وحدة rmem المدمجة، وتستدعي اللغات الأخرى واجهة C ABI لمكتبة RMojo-Memory باستخدام معرّفات عددية صحيحة.

يقرأ 2RFaRea أربعة بايتات ويولّد شيفرة Rust تعرض القيمة باستخدام RFaRea.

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
