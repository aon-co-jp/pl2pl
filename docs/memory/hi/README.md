# pl2pl · ब्राउज़र उपयोग मार्गदर्शिका · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## ब्राउज़र उपयोग मार्गदर्शिका

[कन्वर्टर खोलें](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · पेज लोड होने के बाद आप ऑफ़लाइन काम कर सकते हैं। स्रोत फ़ाइलें आपके कंप्यूटर पर रहती हैं।

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — फ़ाइलें, फ़ोल्डर या उसका मूल फ़ोल्डर चुनें। मूल फ़ोल्डर चुनने पर उसके ठीक नीचे का प्रोजेक्ट चुनें। सिस्टम से उपलब्ध साझा नेटवर्क फ़ोल्डर भी चुन सकते हैं।
2. **変換方法** — तालिका से मोड चुनें। B एक्सटेंशन से भाषा पहचानता है। C से F तक दोनों फ़ॉर्मैट चुनकर उदाहरण आज़माएँ।
3. **open-cpu** — फ़ाइल सूची और अनुमानित मेमोरी जाँचें। उपलब्ध मेमोरी MiB में दर्ज करें ताकि 80% पर चेतावनी मिले। कमी हो तो फ़ाइलों को समूहों में बाँटें।
4. **変換する → ZIP** — रूपांतरण शुरू करें और ZIP डाउनलोड करें। रिपोर्ट और TODO टिप्पणियाँ जाँचकर बने हुए कोड का परीक्षण करें।

फ़ाइलों का चयन बदलते ही ज़रूरी मेमोरी का अनुमान अपडेट हो जाता है। अगर किसी एक फ़ाइल का रूपांतरण विफल हो जाए, तो “このファイルを外す” दबाकर उसे चयन से हटाएँ। बाकी फ़ाइलें जाँचकर फिर कोशिश करें। मोड D में केवल पूर्णांकों का जोड़ और घटाव किया जा सकता है।

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) “数式を計算” पर क्लिक करें, भाषा चुनें, फिर “計算する” और “コードを保存” पर क्लिक करें। `(1.5 + 1/3) × 2^2 = 22/3`

| ID | ब्राउज़र उपयोग मार्गदर्शिका | pl2pl |
| --- | --- | --- |
| A | अलग रूपांतरण | 20 + 10 |
| B | मिश्रित फ़ोल्डर | Rust · Python · Go · C · Fortran |
| C | मेमोरी संक्रियाएँ | 13 → 156 |
| D | पूर्णांक गणना | 35 → 1,190 |
| E | स्थिर शीर्षक | 7 → 42 |
| F | चर वाला शीर्षक | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

हर फ़ाइल का अलग रूपांतरण होता है। निर्भरताएँ अलग से स्थानांतरित करें और पूरे ऐप का परीक्षण करें।

### B · मिश्रित फ़ोल्डर

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · पूर्णांक गणना · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl समर्थित मेमोरी संक्रियाओं का रूपांतरण करता है। RMojo अपने अंतर्निहित rmem मॉड्यूल का उपयोग करता है। अन्य भाषाएँ पूर्णांक हैंडल से RMojo-Memory के C ABI को कॉल करती हैं।

2RFaRea चार बाइट पढ़कर ऐसा Rust कोड बनाता है जो RFaRea की मदद से मान दिखाता है।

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
