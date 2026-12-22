# RMojo-Memory

RMojo-Memory مكتبة Rust لمخازن بايتات محدودة، وتوفّر ABI ثابتًا بلغة C يعتمد على معرّفات صحيحة. تتبادل البرامج المعرّفات والإزاحات والقيم والأطوال فقط؛ ولا تمرّر مؤشرات المستدعي الخام إلى Rust. يستخدم pl2pl هذه الواجهة كعقد موحّد لعمليات الذاكرة المدعومة.

## واجهات اللغات

شغّلت الاختبارات الموضّحة أدناه Rust وPython 3 وRMojo وC وC++ وC# وF# وPHP وPerl وRuby وGnuCOBOL. حمّل Modular Mojo 1.3.0 مكتبة Rust عبر `OwnedDLHandle` على Linux. يتوفر لـ VC++ ملف ترويسة ومثال، لكن لم يُختبر MSVC. مسارات Java وGo وواجهات ABI الأخرى موثّقة فقط.

## العمليات والحدود

- تخصيص وتحرير، تعبئة، نسخ دون تداخل، نقل آمن عند التداخل، مقارنة بايتات، وقراءة/كتابة `u32` بترتيب little-endian.
- الحد الأقصى 20,000,000 بايت لكل مخزن، و64 MiB إجمالًا، و4,096 معرّفًا.
- يرفض `memcpy` المناطق المتداخلة؛ استخدم `memmove` عند احتمال التداخل. يعيد `memcmp` إحدى القيم -1 أو 0 أو 1.
- لا تكشف ABI مؤشرات Rust الخام أو `MaybeUninit` أو تحويلات تخطيط غير مفحوصة. حرّر كل مخزن باستخدام `free`.

## البناء والاختبار

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

نُفذ اختبار المكتبة في WSL Ubuntu 24.04. حمّل Mojo 1.3.0 ملف Rust `cdylib` باستخدام `OwnedDLHandle` وطبع `90` و`-1` و`120` و`305419896`. نجحت مصفوفة pl2pl ذات مدخلين مع Python وRust وRMojo وC وC++ وC# وF# وPHP وPerl وRuby وGnuCOBOL؛ ولم تُبنَ الشيفرة المولّدة بمترجم Mojo الرسمي. ما زالت VC++ وJava وGo والمنصات الأخرى غير متحققة.

راجع [README.md](README.md) و[README.japan.md](README.japan.md) و[AGENTS.md](AGENTS.md) و[POLICY.md](POLICY.md) و[PORTING.md](PORTING.md) و[RESUME.md](RESUME.md).
