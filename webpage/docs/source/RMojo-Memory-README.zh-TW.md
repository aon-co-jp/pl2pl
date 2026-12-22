# RMojo-Memory

RMojo-Memory 是 Rust 位元組緩衝區函式庫，提供有界配置與穩定的整數控制代碼 C ABI。程式只交換控制代碼、位移、數值與長度，不會將呼叫端的原始指標傳給 Rust。pl2pl 使用此 ABI 作為支援記憶體操作的通用契約。

## 語言介面

下列測試實際執行了 Rust、Python 3、RMojo、C、C++、C#、F#、PHP、Perl、Ruby 與 GnuCOBOL。Linux 上的 Modular Mojo 1.3.0 透過 `OwnedDLHandle` 載入 Rust 函式庫。VC++ 有標頭與範例，但未測試 MSVC。Java、Go 與其他 ABI 路徑僅有文件說明。

## 操作與限制

- 配置、釋放、填入、不重疊複製、支援重疊的移動、位元組比較，以及小端序 `u32` 讀寫。
- 每個緩衝區最多 20,000,000 位元組；總量最多 64 MiB；最多 4,096 個控制代碼。
- `memcpy` 拒絕重疊區域；可能重疊時使用 `memmove`。`memcmp` 回傳 -1、0 或 1。
- ABI 不公開 Rust 原始指標、`MaybeUninit` 或未檢查的配置轉換。每個緩衝區都應呼叫 `free` 釋放。

## 建置與測試

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

函式庫測試在 WSL Ubuntu 24.04 執行。Mojo 1.3.0 透過 `OwnedDLHandle` 載入 Rust `cdylib`，輸出 `90`、`-1`、`120`、`305419896`。pl2pl 雙輸入矩陣通過 Python、Rust、RMojo、C、C++、C#、F#、PHP、Perl、Ruby 與 GnuCOBOL；該矩陣未使用官方 Mojo 編譯器編譯產生碼。VC++、Java、Go 與其他平台仍未驗證。

請參閱 [README.md](README.md)、[README.japan.md](README.japan.md)、[AGENTS.md](AGENTS.md)、[POLICY.md](POLICY.md)、[PORTING.md](PORTING.md) 與 [RESUME.md](RESUME.md)。
