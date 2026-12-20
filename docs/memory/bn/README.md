# pl2pl · ব্রাউজারে ব্যবহারের নির্দেশিকা · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## ব্রাউজারে ব্যবহারের নির্দেশিকা

[রূপান্তরকারী খুলুন](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · পৃষ্ঠা লোড হলে অফলাইনে কাজ করতে পারবেন। উৎস ফাইল আপনার কম্পিউটারেই থাকবে।

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — ফাইল, ফোল্ডার বা তার ওপরের ফোল্ডার বেছে নিন। ওপরের ফোল্ডার বাছলে তার সরাসরি অধীন প্রকল্পটি নির্বাচন করুন। সিস্টেম থেকে খোলা যায় এমন নেটওয়ার্ক ফোল্ডারও ব্যবহার করতে পারেন।
2. **変換方法** — সারণি থেকে মোড বেছে নিন। B এক্সটেনশন দেখে ভাষা শনাক্ত করে। C থেকে F পর্যন্ত উভয় ফরম্যাট বেছে নিয়ে উদাহরণটি চালান।
3. **open-cpu** — ফাইলের তালিকা ও আনুমানিক মেমরি দেখুন। খালি মেমরি MiB এককে লিখলে ৮০% ব্যবহারের পূর্বাভাসে সতর্কবার্তা পাবেন। প্রয়োজনে কাজ ভাগ করুন।
4. **変換する → ZIP** — রূপান্তর শুরু করে ZIP ডাউনলোড করুন। রিপোর্ট ও TODO চিহ্ন দেখে তৈরি কোড পরীক্ষা করুন।

ফাইল নির্বাচন বদলালে প্রয়োজনীয় মেমরির হিসাব আবার করা হয়। একসঙ্গে একাধিক ফাইল রূপান্তরের সময় কোনো ফাইলে সমস্যা হলে “このファイルを外す” চেপে সেটি বাদ দিন। বাকি ফাইলগুলো দেখে আবার চেষ্টা করুন। D মোডে শুধু পূর্ণসংখ্যার যোগ ও বিয়োগ করা যায়।

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) “数式を計算” ক্লিক করে ভাষা বাছুন। তারপর “計算する” ও “コードを保存” ক্লিক করুন। `(1.5 + 1/3) × 2^2 = 22/3`

| ID | ব্রাউজারে ব্যবহারের নির্দেশিকা | pl2pl |
| --- | --- | --- |
| A | একক রূপান্তর | 20 + 10 |
| B | মিশ্র ফোল্ডার | Rust · Python · Go · C · Fortran |
| C | মেমরি অপারেশন | 13 → 156 |
| D | পূর্ণসংখ্যার হিসাব | 35 → 1,190 |
| E | স্থির শিরোনাম | 7 → 42 |
| F | চলকযুক্ত শিরোনাম | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

প্রতিটি ফাইল আলাদাভাবে রূপান্তরিত হয়। নির্ভরতাগুলো আলাদা করে স্থানান্তর করে পুরো অ্যাপ পরীক্ষা করুন।

### B · মিশ্র ফোল্ডার

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · পূর্ণসংখ্যার হিসাব · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl সমর্থিত মেমরি অপারেশনগুলো রূপান্তর করে। RMojo নিজস্ব rmem মডিউল ব্যবহার করে। অন্য ভাষাগুলো পূর্ণসংখ্যার হ্যান্ডেল দিয়ে RMojo-Memory-এর C ABI কল করে।

2RFaRea চার বাইট পড়ে এমন Rust কোড তৈরি করে যা RFaRea দিয়ে মানটি দেখায়।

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
