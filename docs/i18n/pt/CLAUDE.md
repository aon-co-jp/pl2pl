> Nota: o CLAUDE.md em japonês na raiz do repositório é o original. Esta versão foi traduzida por IA e revisada por uma IA quanto à fluência de falante nativo; ainda não foi conferida por uma pessoa nativa.

# pl2pl – notas de desenvolvimento
- **Papel**: uma ferramenta que reescreve código entre linguagens, frameworks e sistemas operacionais (feita em Rust, em `src/`). As linguagens de origem estão em `docs/LANGUAGES.md` e as combinações em `docs/COMBINATIONS.md`. O proprietário escreve o projeto em `docs/DESIGN.md`, aos poucos. **Nunca invente a especificação em nome dele.**
- **Direção**: reescrever «de muitos para muitos» entre linguagens conhecidas. Não construir tudo de uma vez; começar pelo que foi escolhido. O site só tem guias e downloads. A reescrita acontece no aplicativo de PC.
- **Regras**: o que não puder ser reescrito fica como `TODO` e é informado (nunca esconder). Ser cuidadoso (se houver dependência ou efeito colateral possível, não mudar nada). Executar de verdade antes de dizer «pronto». Sem novos REST. Responder somente em japonês.
- **Forma comum (IR)**: `src/ir.rs` (tipos, conteúdo das funções, modelos, middleware, templates) e, do lado da escrita, `src/ir_emit.rs`. O lado de entrada (PHP, Python, Java) e o de saída (JSON, OpenAPI, FastAPI) ficam separados, para facilitar a inclusão de novos pares. O `pl2pl php` também passa pela mesma escrita; para uma mudança que não deve alterar a saída, prova-se com um diff vazio da saída antes e depois. Arquivos sem rotas encontradas são informados. Conferir a saída de verdade, por exemplo com `py_compile`.
- **PHP**: `src/php.rs`, `src/blade.rs`, `src/middleware.rs`. Teste de ponta a ponta: `tests/run-php.sh` (FastAPI real, SQLite, Jinja2). Testes unitários: `cargo test --release`. No WSL: `wsl -d Ubuntu -- bash <file>`.
- **Atualização automática**: `pl2pl watch` (`src/watch.rs`, `registry/ecosystem.toml`). Itens sem comando de verificação só aparecem como «não verificado» e nunca são atualizados sozinhos. Os alertas passam pelo `--notify-file` do version-control.
- **Publicação**: a página de apresentação é `webpage/index.html`. No VPS: `/root/easy-web.tokyo/pl2pl` (atualiza com `git pull`; é estática, então não precisa reiniciar), `pl2pl-web.service` na porta 8142, já adicionado ao `domains.toml`.
- **Armadilhas**: escrever arquivos com japonês usando Python `-X utf8`. Manter os scripts de shell em LF. O Git Bash reescreve caminhos `/mnt/...`. Para textos com muitas aspas ou `\`, usar as ferramentas Write / Edit, não um heredoc.
- **COBOL_to / Java_to**: já incorporados em `converters/`. Apagar os repositórios originais não tem volta: pedir antes a aprovação final.
- **Sistema de tradução** (língua humana): separado dos conversores. Os conversores não dependem de um LLM.
- **Idiomas da documentação**: os arquivos em japonês são os originais. Os arquivos em inglês foram reescritos em palavras simples. Os demais idiomas em `docs/i18n/` são traduções por IA (ainda sem revisão de nativos). Histórico anterior: `docs/HISTORY-ja.md`.

## Novidades da v0.2.1 (2026-11-20)
- Ao escolher `rpoem` / `rporea` em `pl2pl web --backend`, aparecem avisos (japonês e inglês): o RPoem já inclui recursos compatíveis com Tauri e WunderGraph Cosmo, tokio e WASM, então não os escolha à parte; HTML5 e CSS3 são usados, mas em pouca quantidade; JavaScript, TypeScript, Node.js e REST não são usados por projeto. O que for adicionado com `--also` e já estiver incluído é recusado (código de saída 2); o que está incluído mas ainda não é maduro pode ser escolhido, com um aviso.
- `pl2pl maturity [--repo DIR] [--llm URL] [--apply]` julga essa maturidade rodando testes de sondagem (registro: `registry/maturity.toml`). A opinião da IA do aruaru-llm nunca muda sozinha o veredito.
- Com pilhas diferentes de RPoem / RPoRea, `--also nodejs` (ou `next.js`) é aceito com um aviso: não impomos nossa regra de «sem Node.js», mas não o recomendamos. São listadas alternativas para a linguagem escolhida (RPoem / RPoRea + Reaxt, FastAPI + Jinja2, RNode.js e outras que não verificamos).
- Repositórios irmãos desenvolvidos juntos: Reaxt, RPoRea, RPoem, RMojo, open-cosmo, RTypeScript, RJavaScript, RNode.js e pl2pl. Quando um muda, os outros são conferidos no mesmo dia.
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

## Política de API Versionless (2026-11-25)
As APIs deste repositório são **Versionless**: sem `v1` e similares nas URLs nem nos nomes de pacotes; evoluem apenas acrescentando, sem quebrar a compatibilidade. Só se acrescentam campos; os campos novos são opcionais; campos desconhecidos são ignorados; para renomear, acrescenta-se o nome novo e o antigo passa a ser obsoleto (prazo padrão de 6 meses ou mais, e só se remove depois de confirmar que o uso é zero); enums toleram valores desconhecidos; correções urgentes de segurança são a exceção. Os `.v1` existentes ficam por enquanto, para não quebrar quem os chama; acrescenta-se um apelido sem versão e os `.v1` são aposentados por etapas. Detalhes e fontes: o final de [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md). A aplicação será feita aos poucos, em ordem.

## Política de API: fim do REST, rumo a gRPC / Connect
Este repositório **não cria novas APIs REST**. As APIs chamadas pelo navegador ou pelo `curl` usam **chamadas unárias simples do Connect** (`POST /<pacote>.<Service>/<Method>`, `content-type: application/json`); a comunicação entre serviços usa **gRPC / gRPC-web**. GraphQL é somente leitura. O REST existente é migrado quando alguém mexe nele, e a rota antiga é removida depois da migração. O JSON é lido com RS-JSON (`from_str_secure` / `parse_secure`). As únicas exceções são os casos em que o padrão de outra parte define o formato (ACME, callbacks de OAuth/OIDC, webhooks de terceiros, health checks, arquivos estáticos, OTLP). Na dúvida, use Connect. Fonte de verdade: [`runo/API-POLICY.md`](https://github.com/aon-co-jp/runo/blob/main/API-POLICY.md).

## 2026-12-02 Atualização: BASIC, arquivos de processadores de texto, s390x, Fortran

- `pl2pl basic2rust` converte BASIC com números de linha (o núcleo comum do N88-BASIC, do MSX-BASIC e do Fujitsu F-BASIC) para Rust. Aceita matrizes de uma e duas dimensões (`DIM`), `DATA` / `READ` / `RESTORE`, `DEF FN`, `INPUT`, `SWAP` e programas escritos sem espaços (`FORI=1TO3`). Com `--dialect n88|fbasic|msx|hitachi`, os comandos específicos de um modelo são apenas informados, não convertidos. Ainda não foi comparado com um BASIC real.
- Arquivos de processadores de texto: `pl2pl wp-backup` copia os arquivos byte a byte e os confere (lista SHA-256 em `WP-MANIFEST.tsv`). `pl2pl wp-extract` tira arquivos de imagens de disquete (FAT12, D88 e, com `--fbasic`, discos Fujitsu F-BASIC). `pl2pl wp-text` converte texto Shift_JIS para UTF-8, grava RTF (`--rtf`) e docx (`--docx`) e lê RTF e docx de volta. Os formatos próprios das máquinas dedicadas (Shoin, OASYS, Rupo) ainda não são lidos.
- `pl2pl basic-detok --format msx` e o leitor de F-BASIC devolvem a texto os arquivos BASIC em código intermediário. Ainda não foi testado com imagens de disco reais.
- O s390x (IBM Z, big-endian) foi verificado no QEMU: 45 exemplos do `c2rust`, as saídas do `basic2rust`, o `f2rust` (17 de 17) e a compilação cruzada de COBOL (`CROSS=s390x-linux-gnu bash build.sh`, 9 exemplos) coincidem com os resultados do x86_64. O hardware IBM Z real e o z/OS não foram verificados.
- O `f2rust` agora aceita DO com passo, laços aninhados e de zero voltas, a saída de `real` / `double precision`, `**`, matrizes de uma e duas dimensões, `parameter`, expressões que misturam reais e inteiros, funções intrínsecas, `do while`, `exit` / `cycle` e `logical`. Os exemplos f1 a f17 coincidem com o gfortran. Ainda não: `character`, sub-rotinas e funções, saída formatada.
- 88 testes unitários passam. Ainda em aberto: a leitura de arquivos N88-BASIC em código intermediário (é preciso uma tabela de tokens e arquivos salvos reais).

## 2026-12-02 py2rust (Python para Rust)

- `src/py2rust.rs` trabalha linha por linha, e a indentação decide onde ficam os `{}`. Os exemplos estão em `tests/samples/py2rust/` e são conferidos comparando a saída do python3 e do rustc (WSL Ubuntu-24.04).
- Armadilha: escrever uma expressão regular com sed ou perl faz as barras invertidas sumirem. Corrija essas linhas com a ferramenta Edit.
- Também feito hoje: `where` de 2 dimensões no `f2rust` (f63) e `va_copy` no `c2rust` (c_variadic5). Em aberto: `where` de 3 dimensões, passar uma `va_list` para `vprintf`, herança no py2rust.
