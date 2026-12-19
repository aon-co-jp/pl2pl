# pl2pl · การแปลงคำสั่งจัดการบัฟเฟอร์ · POLICY

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

ห้ามส่งพอยน์เตอร์ดิบผ่าน ABI หากระบุขอบเขตไม่ได้ให้ปฏิเสธการแปลง ทดสอบ Mojo รุ่นทางการและ RMojo แยกกัน

RMojo-Memory

```text
rmem_alloc → rmem_write_u32_le → rmem_read_u32_le → rmem_free
rmem_memcpy(h, 1, h, 0, 3) → -4  (len = 4)
rmem_memmove(h, 1, h, 0, 3) → 0  (len = 4)
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
