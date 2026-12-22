# RMojo-Memory

RMojo-Memory, sınırlandırılmış bayt arabellekleri için Rust kitaplığıdır ve tamsayı tanıtıcılarına dayalı kararlı bir C ABI sunar. Programlar yalnızca tanıtıcı, ofset, değer ve uzunluk alışverişi yapar; çağıranın ham işaretçileri Rust'a aktarılmaz. pl2pl, desteklenen bellek işlemleri için bu ABI'yi ortak sözleşme olarak kullanır.

## Dil arayüzleri

Aşağıdaki testlerde Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby ve GnuCOBOL çalıştırıldı. Modular Mojo 1.3.0, Linux'ta `OwnedDLHandle` ile Rust kitaplığını yükledi. VC++ için başlık ve örnek var, ancak MSVC test edilmedi. Java, Go ve diğer ABI yolları yalnızca belgelenmiştir.

## İşlemler ve sınırlar

- Ayırma ve serbest bırakma, doldurma, çakışmayan kopyalama, çakışmaya güvenli taşıma, bayt karşılaştırma ve little-endian `u32` okuma/yazma.
- Arabellek başına en çok 20.000.000 bayt, toplam 64 MiB ve 4.096 tanıtıcı.
- `memcpy` çakışan bölgeleri reddeder; çakışma olasılığında `memmove` kullanın. `memcmp` -1, 0 veya 1 döndürür.
- ABI ham Rust işaretçilerini, `MaybeUninit` veya doğrulanmamış düzen dönüşümlerini dışarı açmaz. Her arabellek için `free` çağırın.

## Derleme ve test

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

Kitaplık testi WSL Ubuntu 24.04 üzerinde çalıştırıldı. Mojo 1.3.0, `OwnedDLHandle` ile Rust `cdylib` dosyasını yükleyip `90`, `-1`, `120`, `305419896` yazdırdı. pl2pl iki girdili matrisi Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby ve GnuCOBOL için geçti; üretilen kod resmi Mojo derleyicisiyle derlenmedi. VC++, Java, Go ve diğer platformlar doğrulanmadı.

[README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) ve [RESUME.md](RESUME.md) belgelerine bakın.
