# pl2pl · バッファの変換 · POLICY

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

生ポインターを ABI に渡さず、境界を確認できない変換は拒否します。公式 Mojo と RMojo は個別に検証します。

RMojo-Memory

```text
rmem_alloc → rmem_write_u32_le → rmem_read_u32_le → rmem_free
rmem_memcpy(h, 1, h, 0, 3) → -4  (len = 4)
rmem_memmove(h, 1, h, 0, 3) → 0  (len = 4)
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
