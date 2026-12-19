# pl2pl · راهنمای استفاده در مرورگر · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## راهنمای استفاده در مرورگر

[باز کردن مبدل](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · پس از بارگیری صفحه می‌توانید آفلاین کار کنید. فایل‌های مبدأ روی رایانهٔ شما می‌مانند.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — فایل‌ها، پوشه یا پوشهٔ والد را انتخاب کنید. در حالت آخر، پروژه‌ای را از زیرپوشه‌های مستقیم انتخاب کنید. پوشه‌های اشتراکی در دسترس سیستم‌عامل نیز قابل استفاده‌اند.
2. **変換方法** — حالت را از جدول انتخاب کنید. حالت B زبان مبدأ را از پسوند فایل تشخیص می‌دهد. برای حالت‌های C تا F قالب مبدأ و مقصد را انتخاب و نمونه را امتحان کنید.
3. **open-cpu** — فهرست فایل‌ها و برآورد حافظه را بررسی کنید. حافظهٔ آزاد را به MiB وارد کنید تا در آستانهٔ ۸۰٪ هشدار بگیرید. در صورت کمبود، فایل‌ها را دسته‌بندی کنید.
4. **変換する → ZIP** — تبدیل را آغاز و فایل ZIP را دانلود کنید. گزارش و یادداشت‌های TODO را بررسی و کد خروجی را آزمایش کنید.

| ID | راهنمای استفاده در مرورگر | pl2pl |
| --- | --- | --- |
| A | تبدیل تکی | 20 + 10 |
| B | پوشهٔ چندزبانه | Rust · Python · Go · C · Fortran |
| C | عملیات حافظه | 13 → 156 |
| D | محاسبات عدد صحیح | 35 → 1,190 |
| E | عنوان ثابت | 7 → 42 |
| F | عنوان وابسته به متغیر | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

هر فایل جداگانه تبدیل می‌شود. وابستگی‌ها را جداگانه منتقل کنید و کل برنامه را بیازمایید.

### B · پوشهٔ چندزبانه

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · محاسبات عدد صحیح · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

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
