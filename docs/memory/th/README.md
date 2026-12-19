# pl2pl · คู่มือการใช้งานผ่านเบราว์เซอร์ · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## คู่มือการใช้งานผ่านเบราว์เซอร์

[เปิดเครื่องมือแปลง](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · เมื่อโหลดหน้าเว็บแล้ว คุณทำงานแบบออฟไลน์ได้ ไฟล์ต้นฉบับจะอยู่ในคอมพิวเตอร์ของคุณ

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — เลือกไฟล์ โฟลเดอร์ หรือโฟลเดอร์หลัก หากเลือกโฟลเดอร์หลัก ให้เลือกโครงการจากโฟลเดอร์ย่อยระดับแรก ใช้โฟลเดอร์เครือข่ายที่ระบบเข้าถึงได้ด้วย
2. **変換方法** — เลือกโหมดจากตาราง โหมด B ระบุภาษาจากนามสกุลไฟล์ ส่วน C–F ให้เลือกทั้งรูปแบบต้นทางและปลายทางแล้วลองตัวอย่าง
3. **open-cpu** — ตรวจสอบรายการไฟล์และหน่วยความจำโดยประมาณ ป้อนหน่วยความจำที่ใช้ได้เป็น MiB เพื่อรับคำเตือนเมื่อถึง 80% หากไม่พอ ให้แบ่งงานเป็นชุด
4. **変換する → ZIP** — เริ่มแปลงและดาวน์โหลด ZIP ตรวจรายงานและรายการ TODO แล้วทดสอบโค้ดที่ได้

| ID | คู่มือการใช้งานผ่านเบราว์เซอร์ | pl2pl |
| --- | --- | --- |
| A | แปลงแยก | 20 + 10 |
| B | โฟลเดอร์หลายภาษา | Rust · Python · Go · C · Fortran |
| C | การจัดการหน่วยความจำ | 13 → 156 |
| D | การคำนวณจำนวนเต็ม | 35 → 1,190 |
| E | หัวเรื่องคงที่ | 7 → 42 |
| F | หัวเรื่องที่ผูกกับตัวแปร | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

ระบบแปลงทีละไฟล์ โปรดย้ายส่วนที่ต้องใช้ร่วมกันแยกต่างหากและทดสอบทั้งแอป

### B · โฟลเดอร์หลายภาษา

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · การคำนวณจำนวนเต็ม · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl แปลงคำสั่งจัดการหน่วยความจำที่รองรับ RMojo ใช้โมดูล rmem ในตัว ส่วนภาษาอื่นเรียก C ABI ของ RMojo-Memory ผ่านแฮนเดิลที่เป็นจำนวนเต็ม

2RFaRea อ่านข้อมูลสี่ไบต์แล้วสร้างโค้ด Rust เพื่อแสดงค่าด้วย RFaRea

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
