# pl2pl · Tarayıcı kullanım kılavuzu · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Tarayıcı kullanım kılavuzu

[Dönüştürücüyü aç](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Sayfa yüklendikten sonra çevrimdışı çalışabilirsiniz. Kaynak dosyalar bilgisayarınızda kalır.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Dosyaları, klasörü veya üst klasörü seçin. Üst klasörü seçtiyseniz bir alt düzeydeki projeyi seçin. Sistemin erişebildiği ağ klasörlerini de kullanabilirsiniz.
2. **変換方法** — Tablodan bir mod seçin. B, kaynak dili uzantıdan belirler. C–F için iki biçimi de seçip örneği deneyin.
3. **open-cpu** — Dosya listesini ve tahmini bellek ihtiyacını kontrol edin. %80 eşiğinde uyarı almak için kullanılabilir belleği MiB cinsinden girin. Gerekirse işlemi gruplara ayırın.
4. **変換する → ZIP** — Dönüşümü başlatın ve ZIP dosyasını indirin. Raporu ve TODO notlarını inceleyip üretilen kodu sınayın.

Dosya seçimi değiştiğinde bellek gereksinimi yeniden hesaplanır. Dosyalardan biri dönüştürülemezse “このファイルを外す” ile o dosyayı seçimden çıkarın, kalanları kontrol edip yeniden deneyin. D modu yalnızca tam sayılarda toplama ve çıkarma işlemlerini destekler.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) “数式を計算” seçeneğine tıklayın, dili seçin ve sırasıyla “計算する” ve “コードを保存” düğmelerine tıklayın. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Tarayıcı kullanım kılavuzu | pl2pl |
| --- | --- | --- |
| A | Tekil dönüşüm | 20 + 10 |
| B | Karma klasör | Rust · Python · Go · C · Fortran |
| C | Bellek işlemleri | 13 → 156 |
| D | Tamsayı hesabı | 35 → 1,190 |
| E | Sabit başlık | 7 → 42 |
| F | Değişkene bağlı başlık | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Dosyalar ayrı ayrı dönüştürülür. Bağımlılıkları ayrıca taşıyıp uygulamanın tamamını sınayın.

### B · Karma klasör

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Tamsayı hesabı · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl desteklenen bellek işlemlerini dönüştürür. RMojo yerleşik rmem modülünü kullanır. Diğer diller RMojo-Memory kütüphanesinin C ABI arayüzünü tamsayı tanıtıcılarıyla çağırır.

2RFaRea dört bayt okur ve değeri RFaRea ile gösteren Rust kodu üretir.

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
