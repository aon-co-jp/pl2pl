# RMojo-Memory

RMojo-Memory เป็นไลบรารี Rust สำหรับบัฟเฟอร์ไบต์ที่มีขอบเขต พร้อม C ABI แบบแฮนเดิลจำนวนเต็มที่เสถียร โปรแกรมแลกเปลี่ยนเฉพาะแฮนเดิล ออฟเซ็ต ค่า และความยาว โดยไม่ส่งพอยน์เตอร์ดิบจากผู้เรียกเข้า Rust pl2pl ใช้ ABI นี้เป็นสัญญาร่วมสำหรับการทำงานกับหน่วยความจำที่รองรับ

## อินเทอร์เฟซภาษา

การทดสอบด้านล่างรัน Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby และ GnuCOBOL แล้ว Modular Mojo 1.3.0 โหลดไลบรารี Rust ผ่าน `OwnedDLHandle` บน Linux ส่วน VC++ มีเฮดเดอร์และตัวอย่าง แต่ยังไม่ได้ทดสอบ MSVC สำหรับ Java, Go และเส้นทาง ABI อื่นมีเพียงเอกสาร

## การทำงานและขีดจำกัด

- จัดสรรและคืนหน่วยความจำ เติมค่า คัดลอกแบบไม่ทับซ้อน ย้ายแบบรองรับการทับซ้อน เปรียบเทียบไบต์ และอ่าน/เขียน `u32` แบบ little-endian
- สูงสุด 20,000,000 ไบต์ต่อบัฟเฟอร์ รวม 64 MiB และ 4,096 แฮนเดิล
- `memcpy` ปฏิเสธช่วงที่ทับซ้อนกัน หากอาจทับซ้อนให้ใช้ `memmove`; `memcmp` คืนค่า -1, 0 หรือ 1
- ABI ไม่เปิดเผยพอยน์เตอร์ดิบของ Rust, `MaybeUninit` หรือการแปลงเลย์เอาต์ที่ไม่ได้ตรวจสอบ ต้องเรียก `free` สำหรับทุกบัฟเฟอร์

## สร้างและทดสอบ

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

ทดสอบไลบรารีบน WSL Ubuntu 24.04 โดย Mojo 1.3.0 โหลด Rust `cdylib` ผ่าน `OwnedDLHandle` และพิมพ์ `90`, `-1`, `120`, `305419896` เมทริกซ์ pl2pl สองอินพุตผ่าน Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby และ GnuCOBOL โดยไม่ได้คอมไพล์โค้ดที่สร้างด้วยคอมไพเลอร์ Mojo ทางการ VC++, Java, Go และแพลตฟอร์มอื่นยังไม่ได้ตรวจสอบ

ดู [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) และ [RESUME.md](RESUME.md)
