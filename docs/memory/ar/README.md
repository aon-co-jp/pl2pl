# pl2pl · دليل الاستخدام في المتصفح · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## دليل الاستخدام في المتصفح

[فتح أداة التحويل](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · يمكنك العمل دون اتصال بعد تحميل الصفحة. تبقى ملفات المصدر على جهازك.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — اختر الملفات أو المجلد أو المجلد الأب. إذا اخترت المجلد الأب، فحدّد مشروعًا ضمنه مباشرة. يمكنك أيضًا استخدام مجلد مشترك متاح لنظام التشغيل.
2. **変換方法** — اختر وضعًا من الجدول. يحدّد B المصدر من امتداد الملف. في الأوضاع من C إلى F حدّد صيغتي المصدر والهدف وجرّب المثال.
3. **open-cpu** — راجع قائمة الملفات والذاكرة المقدّرة. أدخل الذاكرة المتاحة بوحدة MiB لتلقّي تحذير عند بلوغ 80% منها. قسّم الملفات إلى دفعات عند الحاجة.
4. **変換する → ZIP** — ابدأ التحويل ثم نزّل ملف ZIP. راجع التقرير وملاحظات TODO واختبر الشيفرة الناتجة.

يتحدّث تقدير الذاكرة عند تغيير الملفات المحددة. إذا تعذّر تحويل ملف ضمن مجموعة، اضغط على «このファイルを外す» لاستبعاده، ثم راجع بقية الملفات وأعد المحاولة. يقتصر الوضع D على جمع الأعداد الصحيحة وطرحها.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) انقر على «数式を計算»، واختر لغة ثم اضغط على «計算する» واحفظ الشيفرة بالنقر على «コードを保存». `(1.5 + 1/3) × 2^2 = 22/3`

| ID | دليل الاستخدام في المتصفح | pl2pl |
| --- | --- | --- |
| A | تحويل فردي | 20 + 10 |
| B | مجلد متعدد اللغات | Rust · Python · Go · C · Fortran |
| C | عمليات الذاكرة | 13 → 156 |
| D | حساب الأعداد الصحيحة | 35 → 1,190 |
| E | عنوان ثابت | 7 → 42 |
| F | عنوان مرتبط بمتغيّر | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

يُحوَّل كل ملف على حدة. انقل التبعيات بشكل مستقل واختبر التطبيق كاملًا.

### B · مجلد متعدد اللغات

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · حساب الأعداد الصحيحة · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

يحوّل pl2pl عمليات الذاكرة المدعومة. يستخدم RMojo وحدة rmem المدمجة، وتستدعي اللغات الأخرى واجهة C ABI لمكتبة RMojo-Memory باستخدام معرّفات عددية صحيحة.

يقرأ 2RFaRea أربعة بايتات ويولّد شيفرة Rust تعرض القيمة باستخدام RFaRea.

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
