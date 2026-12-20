# pl2pl · Guia de uso no navegador · README

[pl2pl](https://github.com/aon-co-jp/pl2pl) · [RFaRea](https://github.com/aon-co-jp/RFaRea) · [RMojo-Memory](https://github.com/aon-co-jp/RMojo-Memory) · [2RFaRea](https://github.com/aon-co-jp/2RFaRea)

## Guia de uso no navegador

[Abrir o conversor](https://easy-web.tokyo/pl2pl/docs/ja.html#usage) · Depois de carregar a página, você pode trabalhar offline. Os arquivos de origem permanecem no computador.

1. **ファイルを選ぶ / フォルダーを選ぶ / 親から選ぶ** — Escolha arquivos, uma pasta ou a pasta pai. Neste último caso, selecione o projeto nas subpastas imediatas. Também é possível usar pastas de rede acessíveis pelo sistema.
2. **変換方法** — Escolha um modo na tabela. B identifica a origem pela extensão. Em C–F, escolha os dois formatos e experimente o exemplo.
3. **open-cpu** — Confira os arquivos e a estimativa de memória. Informe a memória disponível em MiB para receber um aviso a partir de 80%. Se necessário, processe em lotes.
4. **変換する → ZIP** — Inicie a conversão e baixe o ZIP. Confira o relatório e as marcações TODO e teste o código gerado.

A estimativa de memória é atualizada ao alterar a seleção. Se a conversão de um arquivo falhar, clique em “このファイルを外す” para excluí-lo do lote, confira os demais e tente novamente. O modo D só permite somar e subtrair números inteiros.

[🖱️](https://easy-web.tokyo/pl2pl/docs/ja.html#mouse-help) Clique em “数式を計算”, escolha a linguagem e clique em “計算する” e “コードを保存”. `(1.5 + 1/3) × 2^2 = 22/3`

| ID | Guia de uso no navegador | pl2pl |
| --- | --- | --- |
| A | Conversão individual | 20 + 10 |
| B | Pasta mista | Rust · Python · Go · C · Fortran |
| C | Operações de memória | 13 → 156 |
| D | Cálculo com inteiros | 35 → 1,190 |
| E | Título fixo | 7 → 42 |
| F | Título com variável | 30 → 870 |

UTF-8 · ≤ 200 × 1 MiB · Σ ≤ 10 MiB · `PL2PL-REPORT.txt`

Os arquivos são processados individualmente. Migre as dependências e verifique o aplicativo completo.

### B · Pasta mista

`main.c` → `c2rust/main.rs`
`main.py` → `py2rust/main.rs`

### D · Cálculo com inteiros · Python → Rust

```python
x = 40
x += 2
print(x)
```

→ `42`

---

O pl2pl traduz as operações de memória compatíveis. O RMojo usa o módulo integrado rmem. Outras linguagens acessam a ABI C do RMojo-Memory com identificadores inteiros.

O 2RFaRea lê quatro bytes e gera código Rust para exibir o valor com o RFaRea.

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
