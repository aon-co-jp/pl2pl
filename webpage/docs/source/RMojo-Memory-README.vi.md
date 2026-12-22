# RMojo-Memory

RMojo-Memory là thư viện Rust cho bộ đệm byte có giới hạn, với C ABI ổn định dùng handle số nguyên. Các chương trình chỉ trao đổi handle, độ lệch, giá trị và độ dài; không truyền con trỏ thô của bên gọi vào Rust. pl2pl dùng ABI này làm hợp đồng chung cho các thao tác bộ nhớ được hỗ trợ.

## Giao diện theo ngôn ngữ

Các bài kiểm tra dưới đây đã chạy Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby và GnuCOBOL. Modular Mojo 1.3.0 tải thư viện Rust qua `OwnedDLHandle` trên Linux. VC++ có header và ví dụ nhưng chưa thử MSVC. Java, Go và các tuyến ABI khác mới chỉ được mô tả.

## Thao tác và giới hạn

- Cấp phát/giải phóng, điền giá trị, sao chép không chồng lấn, di chuyển an toàn khi chồng lấn, so sánh byte, đọc/ghi `u32` little-endian.
- Tối đa 20.000.000 byte mỗi bộ đệm, tổng 64 MiB và 4.096 handle.
- `memcpy` từ chối vùng chồng lấn; dùng `memmove` nếu có thể chồng lấn. `memcmp` trả về -1, 0 hoặc 1.
- ABI không công khai con trỏ thô Rust, `MaybeUninit` hay phép ép kiểu bố cục chưa kiểm tra. Gọi `free` cho từng bộ đệm.

## Biên dịch và kiểm thử

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Kiểm thử thư viện chạy trên WSL Ubuntu 24.04. Mojo 1.3.0 tải Rust `cdylib` bằng `OwnedDLHandle` và in `90`, `-1`, `120`, `305419896`. Ma trận hai đầu vào của pl2pl đạt với Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby và GnuCOBOL; ma trận không biên dịch mã sinh ra bằng compiler Mojo chính thức. VC++, Java, Go và các nền tảng khác chưa được xác minh.

Xem [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) và [RESUME.md](RESUME.md).
