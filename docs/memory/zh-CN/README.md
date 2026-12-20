# pl2pl · 浏览器版操作指南 · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## 浏览器版操作指南

[打开转换器](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · 页面加载完成后即可离线使用。源文件保留在本机。

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — 选择文件、文件夹或上级文件夹。如果选择上级文件夹，请在其直接子目录中选择项目。也可以选择系统能访问的网络共享文件夹。
2. **変換方法** — 根据下表选择模式。B 按扩展名识别源语言。使用 C 至 F 时，请选择源格式和目标格式，并试用示例。
3. **open-cpu** — 检查文件列表和预计内存用量。输入可用内存（MiB）后，预计用量达到 80% 时会收到警告。内存不足时请分批处理。
4. **変換する → ZIP** — 开始转换并下载 ZIP。查看报告和 TODO 标记，然后测试生成的代码。

更改勾选的文件后，系统会重新估算所需内存。批量转换时，如果某个文件转换失败，请点击“このファイルを外す”将其排除，核对其余文件后重试。D 模式仅支持整数加减法。

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) 点击“数式を計算”，选择编程语言，依次点击“計算する”和“コードを保存”。 `(1.5 + 1/3) × 2^2 = 22/3`

| ID | 浏览器版操作指南 | pl2pl |
| --- | --- | --- |
| A | 单独转换 | 20 + 10 |
| B | 混合语言文件夹 | Rust · Python · Go · C · Fortran |
| C | 内存操作 | 13 → 156 |
| D | 整数运算 | 35 → 1,190 |
| E | 静态标题 | 7 → 42 |
| F | 绑定变量的标题 | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

文件逐个转换。请另行迁移依赖项并验证整个应用。

### B · 混合语言文件夹

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · 整数运算 · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

pl2pl 可转换受支持的内存操作。RMojo 使用内置的 rmem 模块，其他语言可通过整数句柄调用 RMojo-Memory 的 C ABI。

2RFaRea 读取四个字节，生成使用 RFaRea 显示数值的 Rust 代码。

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
