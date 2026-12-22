# RMojo-Memory

RMojo-Memory 是 Rust 字节缓冲区库，提供有界分配和稳定的整数句柄 C ABI。程序只交换句柄、偏移、数值和长度，不会把调用方的原始指针传给 Rust。pl2pl 使用此 ABI 作为受支持内存操作的通用契约。

## 语言接口

下述测试实际运行了 Rust、Python 3、RMojo、C、C++、C#、F#、PHP、Perl、Ruby 和 GnuCOBOL。Linux 上的 Modular Mojo 1.3.0 通过 `OwnedDLHandle` 加载了 Rust 库。VC++ 有头文件和示例，但未测试 MSVC。Java、Go 和其他 ABI 路径仅有文档说明。

## 操作与限制

- 分配、释放、填充、不重叠复制、支持重叠的移动、字节比较，以及小端 `u32` 读写。
- 每个缓冲区最多 20,000,000 字节；总量最多 64 MiB；最多 4,096 个句柄。
- `memcpy` 拒绝重叠区域；可能重叠时使用 `memmove`。`memcmp` 返回 -1、0 或 1。
- ABI 不公开 Rust 原始指针、`MaybeUninit` 或未经检查的布局转换。每个缓冲区都应调用 `free` 释放。

## 构建与测试

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

库测试在 WSL Ubuntu 24.04 中运行。Mojo 1.3.0 通过 `OwnedDLHandle` 加载 Rust `cdylib`，输出 `90`、`-1`、`120`、`305419896`。pl2pl 两输入矩阵通过了 Python、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby 和 GnuCOBOL；该矩阵没有用官方 Mojo 编译器编译生成代码。VC++、Java、Go 和其他平台仍未验证。

参见 [README.md](README.md)、[README.japan.md](README.japan.md)、[AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、[PORTING.md](PORTING.md) 和 [RESUME.md](RESUME.md)。
