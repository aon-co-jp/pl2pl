# pl2pl · 緩衝區操作轉換 · PORTING

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

若範圍重疊，請使用 memmove。移植前後應分別比對位元組序列與讀取的數值。

2RFaRea

```text
78 56 34 12 → u32le → 305419896
80 00 00 01 → i16be → -32768, 1
-32768, 1 → --reverse --batch --format i16be → 80 00 00 01
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
