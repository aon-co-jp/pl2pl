# pl2pl · 버퍼 연산 변환 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

pl2pl은 지원하는 메모리 연산을 변환합니다. RMojo는 내장 rmem 모듈을 사용하며 다른 언어에서는 정수 핸들로 RMojo-Memory의 C ABI를 호출합니다.

2RFaRea는 4바이트를 읽고 RFaRea로 값을 표시하는 Rust 코드를 생성합니다.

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
