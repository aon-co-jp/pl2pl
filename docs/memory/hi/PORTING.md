# pl2pl · बफ़र संक्रियाओं का रूपांतरण · PORTING

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

यदि दोनों क्षेत्रों का कोई हिस्सा साझा है तो memmove का उपयोग करें। पोर्ट करने से पहले और बाद के बाइट और पढ़े गए मान की तुलना करें।

2RFaRea

```text
78 56 34 12 → u32le → 305419896
80 00 00 01 → i16be → -32768, 1
-32768, 1 → --reverse --batch --format i16be → 80 00 00 01
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
