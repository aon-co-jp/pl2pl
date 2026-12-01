> Nota: o PORTING.md em japonês na raiz do repositório é o original. Esta versão foi traduzida por IA e revisada por uma IA quanto à fluência de falante nativo; ainda não foi conferida por uma pessoa nativa.

# pl2pl – passagem de bastão
(As notas detalhadas anteriores estão em `docs/HISTORY-ja.md`, em japonês.)

## Onde estamos (2026-11-19)
- A versão 0.1.0 está publicada, com instaladores para Windows, Linux e Mac e testes na CI.
- PHP → FastAPI está testado de ponta a ponta com FastAPI real: rotas, Eloquent, construtor de consultas, Blade, middleware, relações e a família `@can`.
- O `pl2pl web` agora também reconhece PHP.
- O `pl2pl watch` encontra versões novas, testa, conserta problemas e envia um alerta se nada der certo. O GitHub também testa com as versões mais recentes toda noite e toda manhã.
- O `pl2pl ir` (versão de teste) coloca as rotas de PHP, Python e Java (Spring, JAX-RS, Servlet, Spark) numa forma comum e gera JSON, OpenAPI ou um esqueleto de FastAPI. A IR também carrega parâmetros com tipo, conteúdo das funções, modelos, middleware e templates, e o `pl2pl php` agora escreve sua saída pelo emissor comum em `src/ir_emit.rs` (saída inalterada em relação a antes; 49 verificações de ponta a ponta passam).
- A página de apresentação e download está no ar: <https://easy-web.tokyo/pl2pl/> (no VPS, estática). Também há um cartão na página inicial do easy-web.tokyo.
- COBOL_to e Java_to estão incorporados em `converters/`.

## O que falta (o mais importante primeiro)
1. **Verificar**: a chegada de um e-mail real (`version-control --test-notify`; este PC não tem configuração de SMTP), a correção automática via version-control `--loop` e um teste com o fastapi mais recente (a execução noturna no GitHub vai conferir).
2. Colocar tipos e conteúdo das funções na IR. Fazer a saída atual do FastAPI (`pl2pl php`) passar pela IR. Se a busca de rotas deixar coisas passarem, pensar em tree-sitter.
3. O `watch` foi testado com uma versão nova real: com fastapi 0.165.0 (starlette 1.10), `tests/run-php.sh` passou 49 verificações, então a versão testada do registro subiu para 0.165. Pendente: os novos laravel 13 / django 6.1 / spring-boot 4.1 continuam «não verificados», porque os testes de ponta a ponta não usam os frameworks reais (só relatório até existirem testes assim).
4. Programar num PC as execuções da noite e da manhã (ainda não feito: o comando de verificação não funciona neste PC e daria alarmes falsos; veja um exemplo no início de `scripts/pl2pl-watch.cmd`).
5. (Feito) Há um cartão do pl2pl na página inicial do easy-web.tokyo, já no ar em produção (open-easy-web `95cb1e7`; o binário antigo é `server/target/release/open-easy-web-server.before-pl2pl-card-20261119`).
6. PHP (feito, com limites): o `@php` do Blade agora converte atribuições e `++` `--` `+=` `-=` `*=` `/=` `.=` em `{% set %}`; `$attributes` funciona como saída, e também `->merge` (valores de texto ou expressões convertíveis), `->class([...])` (uma lista de textos), `->only` e `->except`; `morphToMany` (coluna de tipo na tabela intermediária); e os componentes do Blade escritos como classes (`app/View/Components/*.php`: os argumentos do construtor viram valores padrão e `_props`, e um `view('x.y')` dentro de `render()` é seguido) (55 verificações de ponta a ponta, 41 testes unitários). Ainda em aberto: os métodos públicos de uma classe de componente (um `{{ $method() }}` no seu template continua como TODO, e o relatório os conta), `->class()` com chaves (condicional) e `@php` com if/foreach ou chamadas de função (continua como TODO).
7. Integração com o aruaru-llm (feita): em 2026-11-19 incorporamos o aruaru-llm v0.2.5 e executamos um `pl2pl llm setup` de verdade. A escolha automática, 3B, falhou porque seus pesos são divididos em fragmentos (shards); por isso a instalação agora recua para o próximo modelo menor (não quando se fixa um). `GenerateQwen` devolve texto com qwen2.5-1.5b-instruct (cerca de 2,9 GB, na CPU). **`pl2pl php --explain`** (opcional; `--explain-max N`, padrão 3) acrescenta uma nota de IA sob cada item TODO do relatório. Medido: cerca de 2 minutos por item na CPU, e **a qualidade é fraca e às vezes errada** (1 de 2 errou o alvo), por isso vem desligado por padrão. Um aruaru-llm reiniciado não tem modelo escolhido (400), então escolhe primeiro um instalado. **Um modelo maior (cerca de 12 GB)**: o maior do catálogo do aruaru-llm é o 3B (cerca de 6,2 GB), e 3B e 7B vêm em vários arquivos fragmento que o instalador atual não consegue baixar. Primeiro vêm o suporte a fragmentos (no aruaru-llm) e a velocidade da CPU (já é tão lenta com 1.5B). Kokkos na GPU e kernels no open-cuda / open-directx continuam sem verificação. **GPU (verificado em 2026-11-19)**: numa GeForce GT 730 (2 GB, sm_35, driver 475 = classe CUDA 11.4), instalamos o nvcc do CUDA 11.8 sem direitos de administrador pelo micromamba (canal conda da NVIDIA), executamos um kernel CUDA simples e a saída de `pl2pl gpu --target open-cuda` (`vec_loop12.cu`) na GPU real, e vimos 0 divergências em relação à CPU (`tests/gpu-check.ps1`). Armadilhas: o MSVC 14.44 precisa de `-D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH` e `-allow-unsupported-compiler`; o PyPI não tem nvcc para Windows; o CUDA 12 não consegue mirar sm_35. **Continua sem verificação**: o backend CUDA do Kokkos e a execução no open-cuda (a implementação em Rust) e no open-directx.
8. Apagar os COBOL_to e Java_to originais (**sem volta: pedir antes a aprovação final**).
9. O proprietário escreve `docs/DESIGN.md`. Relemos `docs/LANGUAGES.md` em 2026-11-19 e não achamos nada fora do estado atual (Java e COBOL têm conversores). Continua sendo uma lista baseada em conhecimento, não conferida com uma busca nova na web.

## Testes
`bash tests/run-all.sh` (WSL) / `bash tests/run-php.sh` (PHP de ponta a ponta) / `cargo test --release`

## Mensagem para retomar
«Retomar F:\pl2pl. Seguir «O que falta» em PORTING.md de cima para baixo. Nunca esconder o que não puder ser reescrito: deixar um TODO. Verificar executando de verdade antes de dizer que terminou. Responder somente em japonês. Fazer commit e push a cada etapa e atualizar também o VPS.»

## Novidades da v0.2.1 (2026-11-20)
- Ao escolher `rpoem` / `rporea` em `pl2pl web --backend`, aparecem avisos (japonês e inglês): o RPoem já inclui recursos compatíveis com Tauri e WunderGraph Cosmo, tokio e WASM, então não os escolha à parte; HTML5 e CSS3 são usados, mas em pouca quantidade; JavaScript, TypeScript, Node.js e REST não são usados por projeto. O que for adicionado com `--also` e já estiver incluído é recusado (código de saída 2); o que está incluído mas ainda não é maduro pode ser escolhido, com um aviso.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` julga essa maturidade rodando testes de sondagem (registro: `registry/maturity.toml`). A opinião da IA do aruaru-llm nunca muda sozinha o veredito.
- Com pilhas diferentes de RPoem / RPoRea, `--also nodejs` (ou `next.js`) é aceito com um aviso: não impomos nossa regra de «sem Node.js», mas não o recomendamos. São listadas alternativas para a linguagem escolhida (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RS-Node.js e outras que não verificamos).
- Repositórios irmãos desenvolvidos juntos: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RS-TypeScript, RS-JavaScript, RS-Node.js e pl2pl. Quando um muda, os outros são conferidos no mesmo dia.
- `pl2pl info [ui|nojs|json|connect|shared] [--lang ...]` e `webpage/info.html` explicam os princípios de projeto do RPoRea / RPoem, com vantagens e desvantagens, em 11 idiomas.
- Os originais `COBOL_to` / `Java_to` foram mantidos (não apagados); as cópias incorporadas em `converters/` deram saída idêntica.

## Novidades (2026-11-22 a 2026-11-23)
- COBOL (`converters/cobol_to`): foram adicionados `SORT` (`USING` / `GIVING`, `INPUT` / `OUTPUT PROCEDURE`, `RELEASE`, `RETURN`), `MERGE`, `SEARCH` / `SEARCH ALL` e `INSPECT ... LEADING` / `CHARACTERS`. Os usos `COMP-3` e `COMP` agora também são lidos.
- SQL embutido: `EXEC SQL` (cursores, `FETCH`, `SELECT ... INTO`), `WHENEVER`, variáveis indicadoras (inclusive a forma com a palavra-chave `INDICATOR`), `SQLSTATE`, `EXECUTE IMMEDIATE` e `PREPARE` / `EXECUTE ... USING`. O Python gerado foi executado de verdade; no lado do Rust, a verificação foi feita só com um manipulador simulado.
- `EXEC CICS` (mínimo): `SEND TEXT` mostra texto, e `RETURN` / `ABEND` encerram o programa. Os outros comandos ficam como `TODO`. Os mapas BMS não são reproduzidos.
- Java (`converters/java_to`): referências a métodos, `Comparator`, `Collectors` e classes anônimas (todos os métodos são mantidos). No lado do Rust, as operações com List (`Vec`, `push`, acesso por índice, `for`) funcionam, e o Rust gerado passa no `cargo check` para spring, jaxrs, servlet e spark.
- Teste com o Spring PetClinic REST (um projeto que parte do OpenAPI): as rotas encontradas passaram de 1 para 37; o Python gerado tem 0 erros de sintaxe; as consultas derivadas (`Or`, `Like`, comparações, `OrderBy` etc.) rodam em um repositório em memória; o aplicativo pode ser importado (41 rotas); e os nomes de `this.field` agora coincidem, de modo que uma chamada percorre controlador → serviço → repositório.
- Ainda em aberto: gerar o repositório e o mapeador MapStruct (as chamadas param em um `TODO`), um banco de dados real, uma execução real do FastAPI gerado, os mapas e arquivos do CICS, e os corpos em Rust com Map ou Stream. Testes do pl2pl: 55 aprovados.

## 2026-11-25 Situação e pendências

Situação: uma ferramenta que reescreve programas antigos (COBOL, C, C++, Fortran, Java etc.) na linguagem e no framework que você escolher. Recentemente incorporou o suporte ao PetClinic do Java_to (ResponseEntity, Mapper, classes de dados pai) e a documentação em vários idiomas foi sincronizada. Pendente: verificar em um Mac e um iPhone de verdade (não temos esses aparelhos aqui). Traduções: feitas por IA, ainda não revisadas por falantes nativos.

## 2026-11-25 Adendo: sincronização dos conversores
Em `converters/cobol_to` foi incorporado o EXEC CICS LINK/XCTL → CALL do COBOL_to (`7d67bbf`) e, em `converters/java_to`, o operador ternário do Java_to (no corpo em Rust, `e9ac300`). Testes: Java_to 39, COBOL_to 25, pl2pl 55, todos aprovados. Pendente: Mac e iPhone de verdade; iniciar o FastAPI gerado com um banco de dados real.

## 2026-11-25 Adendo: a escolha entre várias implementações, fixada por um teste
Quando a interface de um repositório tem várias implementações, o gerador já preferia a que roda em memória (sem Jdbc nem Jpa no nome) e, se não houvesse, escolhia a primeira (a nota anterior de «não suportado» estava desatualizada). Agora isso está fixado pelo teste unitário `multiple_impls_prefer_non_db_one` (Java_to: 40 aprovados). Pendente: mapeadores complexos do MapStruct e iniciar com um banco de dados real.

## 2026-11-25 Adendo: suporte ao @Mapping do MapStruct
O `@Mapping(target=..., source="a.b")` (atributo de origem aninhado), o `ignore=true` e o `constant="..."` colocados nos métodos do mapeador agora são repassados ao `MapperBase._to(cls, src, rename, ignore, const)` do Python gerado. Coberto pelo teste unitário `mapstruct_mapping_annotations` (Java_to: 41 aprovados) e por uma verificação em execução (`owner.name` → `fullName`, ignore, constante). Pendente: a forma aninhada `@Mappings({...})`, `expression=`, `@MappingTarget` e iniciar com um banco de dados real.

<!-- directive-20261125-1130 -->
## 2026-11-25 Diretriz (sem confirmação até as 11:30)
Até 2026-11-25 11:30, o que estiver pendente avança automaticamente até ficar pronto, sem pedir confirmação. Mesmo que a demanda pareça pequena, a necessidade pareça baixa ou seja preciso refazer tudo do zero em grande escala, não se troca por outro caminho: refazemos de frente. Desenvolvidos em conjunto: COBOL_to, Java_to, RFastAPI, 2RFastAPI (converte outras linguagens e frameworks para um código compatível com o RFastAPI; Node.js e TypeScript são uma exceção opcional, e também é permitido não escolher nenhum dos dois), RMojo, RPoRea (RPoem e Reaxt integrados), 2RPoRea (converte outras linguagens e frameworks para o RPoRea) e Reaxt (React + Next.js + Nuxt.js + Nest.js integrados). Quando um muda, conferem-se os outros e atualizam-se README, CLAUDE, PORTING e POLICY em japonês e inglês no mesmo dia.

<!-- directive-20261125-mojo -->
## 2026-11-25 Adendo: o RFastAPI deve poder ser usado a partir do Mojo
O RFastAPI mantém a **especificação de poder ser usado a partir do Mojo** (sintaxe Python, núcleo em Rust, suporte a Mojo; no Windows, o Mojo de verdade dentro do WSL é acionado por meio do `compat/wsl-bridge` do RMojo). O resultado do 2RFastAPI também deve poder ser usado a partir do Mojo. Situação atual: `mojo/` é uma implementação de referência, e os servidores das etapas B e C são experimentais. Só o que foi realmente executado é chamado de «verificado». Seguimos automaticamente, sem pedir confirmação, até as 11:30.

## 2026-11-25 Adendo: c2rust com arrays e break/continue
O `pl2pl c2rust` agora entende arrays de tamanho fixo (`int a[8] = {...};`, `double w[4];`, com os valores iniciais que faltarem preenchidos com 0), leitura e escrita por índice (`a[j + 1]` vira `a[(j + 1) as usize]`), `break;`, `continue;` e `while (1)` como `loop`. Um exemplo com bubble sort e `while (1)` foi executado com gcc e rustc no WSL, e as saídas coincidiram exatamente (`1 2 3 4 5 7 8 9` / `6.00 12.00 9`). 56 testes unitários aprovados. Ainda não: ponteiros, structs, arrays de duas dimensões, passar arrays para funções e a conversão implícita entre inteiro e decimal (`k * 1.5` precisa ser escrito como `(double)k`).

## 2026-12-02 Atualização: BASIC, arquivos de processadores de texto, s390x, Fortran

- `pl2pl basic2rust` converte BASIC com números de linha (o núcleo comum do N88-BASIC, do MSX-BASIC e do Fujitsu F-BASIC) para Rust. Aceita matrizes de uma e duas dimensões (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP` e programas escritos sem espaços (`FORI=1TO3`). Com `--dialect n88|fbasic|msx|hitachi`, os comandos específicos de um modelo são apenas informados, não convertidos. Ainda não foi comparado com um BASIC real.
- Arquivos de processadores de texto: `pl2pl wp-backup` copia os arquivos byte a byte e os confere (lista SHA-256 em `WP-MANIFEST.tsv`). `pl2pl wp-extract` tira arquivos de imagens de disquete (FAT12, D88 e, com `--fbasic`, discos Fujitsu F-BASIC). `pl2pl wp-text` converte texto Shift_JIS para UTF-8, grava RTF (`--rtf`) e docx (`--docx`) e lê RTF e docx de volta. Os formatos próprios das máquinas dedicadas (Shoin, OASYS, Rupo) ainda não são lidos.
- `pl2pl basic-detok --format msx` e o leitor de F-BASIC devolvem a texto os arquivos BASIC em código intermediário. Ainda não foi testado com imagens de disco reais.
- O s390x (IBM Z, big-endian) foi verificado no QEMU: 45 exemplos do `c2rust`, as saídas do `basic2rust`, o `f2rust` (17 de 17) e a compilação cruzada de COBOL (`CROSS=s390x-linux-gnu bash build.sh`, 9 exemplos) coincidem com os resultados do x86_64. O hardware IBM Z real e o z/OS não foram verificados.
- O `f2rust` agora aceita DO com passo, laços aninhados e de zero voltas, a saída de `real` / `double precision`, `**`, matrizes de uma e duas dimensões, `parameter`, expressões que misturam reais e inteiros, funções intrínsecas, `do while`, `exit` / `cycle` e `logical`. Os exemplos f1 a f17 coincidem com o gfortran. Ainda não: `character`, sub-rotinas e funções, saída formatada.
- 88 testes unitários passam. Ainda em aberto: a leitura de arquivos N88-BASIC em código intermediário (é preciso uma tabela de tokens e arquivos salvos reais).
