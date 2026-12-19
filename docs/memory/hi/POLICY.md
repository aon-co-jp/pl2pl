# pl2pl · बफ़र संक्रियाओं का रूपांतरण · POLICY

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

ABI के ज़रिए रॉ पॉइंटर न भेजें। सीमाएँ स्पष्ट न हों तो रूपांतरण रोक दें। आधिकारिक Mojo और RMojo की अलग-अलग जाँच करें।

RMojo-Memory

```text
rmem_alloc → rmem_write_u32_le → rmem_read_u32_le → rmem_free
rmem_memcpy(h, 1, h, 0, 3) → -4  (len = 4)
rmem_memmove(h, 1, h, 0, 3) → 0  (len = 4)
```

[README](README.md) · [PORTING](PORTING.md) · [AGENTS](AGENTS.md) · [POLICY](POLICY.md)
