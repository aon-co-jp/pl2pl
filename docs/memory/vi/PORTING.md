# pl2pl · Chuyển đổi thao tác trên bộ đệm · PORTING

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

Dùng memmove khi các vùng nhớ chồng lấn. So sánh chuỗi byte và giá trị đọc được trước và sau khi chuyển đổi.

2RFaRea

```text
78 56 34 12 → u32le → 305419896
80 00 00 01 → i16be → -32768, 1
-32768, 1 → --reverse --batch --format i16be → 80 00 00 01
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
