# RMojo-Memory

RMojo-Memory सीमित बाइट-बफ़र के लिए Rust लाइब्रेरी है। इसमें पूर्णांक हैंडल पर आधारित स्थिर C ABI है। प्रोग्राम केवल हैंडल, ऑफ़सेट, मान और लंबाई साझा करते हैं; कॉलर के कच्चे पॉइंटर Rust को नहीं दिए जाते। pl2pl समर्थित मेमोरी ऑपरेशनों के साझा अनुबंध के रूप में इस ABI का उपयोग करता है।

## भाषा इंटरफ़ेस

नीचे बताए गए परीक्षणों में Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby और GnuCOBOL चलाए गए। Linux पर Modular Mojo 1.3.0 ने `OwnedDLHandle` से Rust लाइब्रेरी लोड की। VC++ के लिए हेडर और उदाहरण हैं, पर MSVC का परीक्षण नहीं हुआ। Java, Go और अन्य ABI मार्ग केवल दस्तावेज़ित हैं।

## ऑपरेशन और सीमाएँ

- आवंटन/मुक्ति, भरना, बिना ओवरलैप कॉपी, ओवरलैप-सुरक्षित मूव, बाइट तुलना, और little-endian `u32` पढ़ना/लिखना।
- हर बफ़र अधिकतम 20,000,000 बाइट, कुल 64 MiB और 4,096 हैंडल।
- `memcpy` ओवरलैप वाले क्षेत्र अस्वीकार करता है; ओवरलैप संभव हो तो `memmove` उपयोग करें। `memcmp` -1, 0 या 1 देता है।
- ABI कच्चे Rust पॉइंटर, `MaybeUninit` या बिना जाँचे लेआउट कास्ट प्रकाशित नहीं करता। हर बफ़र को `free` करें।

## बिल्ड और परीक्षण

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

लाइब्रेरी परीक्षण WSL Ubuntu 24.04 पर चला। Mojo 1.3.0 ने `OwnedDLHandle` से Rust `cdylib` लोड किया और `90`, `-1`, `120`, `305419896` प्रिंट किए। pl2pl की दो-इनपुट मैट्रिक्स Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby और GnuCOBOL पर सफल रही; इसमें आधिकारिक Mojo कंपाइलर से जनरेटेड कोड कंपाइल नहीं हुआ। VC++, Java, Go और अन्य प्लेटफ़ॉर्म अभी अप्रमाणित हैं।

[README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) और [RESUME.md](RESUME.md) देखें।
