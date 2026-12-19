# pl2pl · تبدیل عملیات حافظه · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

ابزار pl2pl عملیات حافظه‌ای را که پشتیبانی می‌کند تبدیل می‌کند. RMojo از ماژول داخلی rmem استفاده می‌کند و زبان‌های دیگر با شناسه‌های عدد صحیح به رابط C ABI کتابخانهٔ RMojo-Memory دسترسی دارند.

ابزار 2RFaRea چهار بایت می‌خواند و برای نمایش مقدار با RFaRea کد Rust تولید می‌کند.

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
