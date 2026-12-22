# RMojo-Memory

RMojo-Memory adalah pustaka Rust untuk buffer byte berbatas dengan C ABI stabil berbasis handle bilangan bulat. Program hanya bertukar handle, offset, nilai, dan panjang; pointer mentah dari pemanggil tidak pernah diberikan ke Rust. pl2pl memakai ABI ini sebagai kontrak bersama untuk operasi memori yang didukung.

## Antarmuka bahasa

Pengujian di bawah menjalankan Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, dan GnuCOBOL. Modular Mojo 1.3.0 memuat pustaka Rust melalui `OwnedDLHandle` di Linux. VC++ memiliki header dan contoh, tetapi MSVC belum diuji. Java, Go, dan jalur ABI lainnya hanya didokumentasikan.

## Operasi dan batas

- Alokasi dan pelepasan, pengisian, salin tanpa tumpang tindih, pemindahan aman saat tumpang tindih, perbandingan byte, serta baca/tulis `u32` little-endian.
- Maksimum 20.000.000 byte per buffer, total 64 MiB, dan 4.096 handle.
- `memcpy` menolak wilayah yang tumpang tindih; gunakan `memmove` bila tumpang tindih mungkin terjadi. `memcmp` mengembalikan -1, 0, atau 1.
- ABI tidak mengekspos pointer mentah Rust, `MaybeUninit`, atau cast layout yang belum diperiksa. Lepaskan setiap buffer dengan `free`.

## Build dan pengujian

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Pengujian pustaka dijalankan pada WSL Ubuntu 24.04. Mojo 1.3.0 memuat Rust `cdylib` melalui `OwnedDLHandle` dan mencetak `90`, `-1`, `120`, `305419896`. Matriks dua input pl2pl lolos pada Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby, dan GnuCOBOL; kode yang dihasilkan tidak dikompilasi dengan compiler resmi Mojo. VC++, Java, Go, dan platform lain belum diverifikasi.

Lihat [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md), dan [RESUME.md](RESUME.md).
