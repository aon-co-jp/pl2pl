# RMojo-Memory

RMojo-Memory é uma biblioteca Rust de buffers de bytes limitados com uma ABI C estável baseada em identificadores inteiros. Os programas trocam identificadores, deslocamentos, valores e tamanhos; ponteiros brutos do chamador nunca são passados ao Rust. O pl2pl usa essa ABI como contrato comum para as operações de memória compatíveis.

## Interfaces por linguagem

Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby e GnuCOBOL foram executados nos testes abaixo. O Modular Mojo 1.3.0 carregou a biblioteca Rust por `OwnedDLHandle` no Linux. VC++ tem cabeçalho e exemplo, mas o MSVC não foi testado. Java, Go e as demais rotas ABI estão apenas documentadas.

## Operações e limites

- Alocar e liberar, preencher, copiar sem sobreposição, mover com sobreposição segura, comparar bytes e ler/escrever `u32` little-endian.
- Até 20.000.000 bytes por buffer, 64 MiB no total e 4.096 identificadores.
- `memcpy` rejeita regiões sobrepostas; use `memmove` quando puderem se sobrepor. `memcmp` retorna -1, 0 ou 1.
- A ABI não expõe ponteiros Rust brutos, `MaybeUninit` nem conversões de layout sem validação. Libere cada buffer com `free`.

## Compilar e testar

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

O teste da biblioteca foi executado no WSL Ubuntu 24.04. O Mojo 1.3.0 carregou a `cdylib` Rust usando `OwnedDLHandle` e imprimiu `90`, `-1`, `120` e `305419896`. A matriz de duas entradas do pl2pl passou com Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby e GnuCOBOL; ela não compilou o código gerado com o compilador oficial do Mojo. VC++, Java, Go e outras plataformas ainda não foram verificados.

Consulte [README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) e [RESUME.md](RESUME.md).
