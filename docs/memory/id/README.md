# pl2pl · Panduan penggunaan di peramban · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Panduan penggunaan di peramban

[Buka konverter](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Setelah halaman dimuat, Anda bisa bekerja luring. Berkas sumber tetap berada di komputer Anda.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Pilih berkas, folder, atau folder induk. Jika memilih folder induk, pilih proyek tepat di bawahnya. Folder jaringan yang dapat diakses sistem juga bisa digunakan.
2. **変換方法** — Pilih mode dari tabel. B mengenali bahasa dari ekstensi. Untuk C–F pilih kedua format dan coba contohnya.
3. **open-cpu** — Periksa daftar berkas dan perkiraan memori. Masukkan memori yang tersedia dalam MiB agar muncul peringatan pada ambang 80%. Bagi pekerjaan jika memori terbatas.
4. **変換する → ZIP** — Mulai konversi dan unduh ZIP. Periksa laporan dan penanda TODO, lalu uji kode yang dihasilkan.

Perkiraan kebutuhan memori diperbarui saat pilihan berkas berubah. Jika salah satu berkas gagal dikonversi, klik “このファイルを外す” untuk mengecualikannya, periksa berkas lain, lalu coba lagi. Mode D hanya mendukung penjumlahan dan pengurangan bilangan bulat.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) Klik “数式を計算”, pilih bahasa, lalu klik “計算する” dan “コードを保存”. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Panduan penggunaan di peramban | pl2pl |
| --- | --- | --- |
| A | Konversi individual | 20 + 10 |
| B | Folder campuran | Rust · Python · Go · C · Fortran |
| C | Operasi memori | 13 → 156 |
| D | Hitungan bilangan bulat | 35 → 1,190 |
| E | Judul statis | 7 → 42 |
| F | Judul dengan variabel | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Setiap berkas diproses terpisah. Pindahkan dependensi secara terpisah dan uji seluruh aplikasi.

### B · Folder campuran

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Hitungan bilangan bulat · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl menerjemahkan operasi memori yang didukung. RMojo memakai modul bawaan rmem. Bahasa lain memanggil ABI C RMojo-Memory dengan pengenal bilangan bulat.

2RFaRea membaca empat byte dan menghasilkan kode Rust untuk menampilkan nilainya dengan RFaRea.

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
