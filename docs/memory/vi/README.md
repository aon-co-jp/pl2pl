# pl2pl · Hướng dẫn sử dụng trên trình duyệt · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Hướng dẫn sử dụng trên trình duyệt

[Mở trình chuyển đổi](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Sau khi tải trang, bạn có thể làm việc ngoại tuyến. Tệp nguồn vẫn nằm trên máy tính của bạn.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Chọn tệp, thư mục hoặc thư mục cha. Nếu chọn thư mục cha, hãy chọn dự án trong các thư mục con trực tiếp. Bạn cũng có thể dùng thư mục mạng mà hệ điều hành truy cập được.
2. **変換方法** — Chọn chế độ trong bảng. B nhận diện ngôn ngữ qua phần mở rộng. Với C–F, chọn cả hai định dạng và thử ví dụ.
3. **open-cpu** — Kiểm tra danh sách tệp và bộ nhớ ước tính. Nhập bộ nhớ khả dụng theo MiB để nhận cảnh báo khi đạt 80%. Nếu thiếu bộ nhớ, hãy chia nhỏ công việc.
4. **変換する → ZIP** — Bắt đầu chuyển đổi và tải ZIP. Xem báo cáo và các mục TODO, rồi kiểm thử mã đã tạo.

Khi bạn thay đổi các tệp đã chọn, hệ thống sẽ ước tính lại dung lượng bộ nhớ cần dùng. Nếu không chuyển đổi được một tệp trong nhóm, hãy nhấn “このファイルを外す” để bỏ qua tệp đó, kiểm tra các tệp còn lại rồi thử lại. Chế độ D chỉ hỗ trợ cộng và trừ số nguyên.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) Nhấp vào “数式を計算”, chọn ngôn ngữ rồi nhấp vào “計算する” và “コードを保存”. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Hướng dẫn sử dụng trên trình duyệt | pl2pl |
| --- | --- | --- |
| A | Chuyển đổi riêng | 20 + 10 |
| B | Thư mục hỗn hợp | Rust · Python · Go · C · Fortran |
| C | Thao tác bộ nhớ | 13 → 156 |
| D | Tính toán số nguyên | 35 → 1,190 |
| E | Tiêu đề tĩnh | 7 → 42 |
| F | Tiêu đề có biến | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Từng tệp được xử lý riêng. Hãy chuyển các thành phần phụ thuộc và kiểm thử toàn bộ ứng dụng.

### B · Thư mục hỗn hợp

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Tính toán số nguyên · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl chuyển đổi các thao tác bộ nhớ được hỗ trợ. RMojo dùng mô-đun rmem tích hợp. Các ngôn ngữ khác gọi ABI C của RMojo-Memory bằng mã định danh kiểu số nguyên.

2RFaRea đọc bốn byte và tạo mã Rust để hiển thị giá trị bằng RFaRea.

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
