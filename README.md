# Analisador Léxico e Sintático — LCC-2026-1

**INE5622 — Introdução a Compiladores**

## Integrantes do grupo
- Lucas Barão
- Mateus Silva Teixeira

## Linguagem e versão
- **Rust** — `rustc 1.88.0` / `cargo 1.88.0` (compatível com Linux/Unix).

## Como compilar e executar

```sh
make                                  # compila o binário otimizado (release)
make run FILE=samples/p1_busca.lcc    # compila (se necessário) e executa
make clean                            # remove os artefatos de compilação
```

O binário também pode ser chamado diretamente (o grader recebe um único
argumento: o caminho de um arquivo `.lcc`):

```sh
./target/release/lcc-analyzer samples/p1_busca.lcc
```

## Saída do programa
- **Sem erro léxico:** a lista de tokens (na ordem de ocorrência) seguida da
  tabela de símbolos (cada identificador com a lista de ocorrências
  `(linha, coluna)`), e em seguida o resultado da análise sintática.
- **Erro léxico:** uma única mensagem `Erro lexico: linha L, coluna C (motivo)`.
- **Análise sintática (sucesso):** `Entrada reconhecida com sucesso ...`.
- **Erro sintático:** a forma sentencial α (pilha restante), o não-terminal mais
  à esquerda de α e o token da entrada que causou o erro, com linha/coluna.

Toda a saída é montada em um buffer e impressa de uma só vez no final
(nenhuma escrita no laço quente), o que ajuda no quesito de desempenho (T3).

## Estrutura do projeto

| Arquivo | Responsabilidade |
|---|---|
| `src/token.rs` | Códigos de token e a struct `Token` (contrato AL ↔ AS). |
| `src/lexer.rs` | Analisador léxico (AL): scanner byte a byte (diagrama de transições), linha/coluna e erros léxicos. |
| `src/symtab.rs` | Tabela de símbolos com *interning* e lista de ocorrências por identificador. |
| `src/grammar.rs` | Gramática (90 produções) + construção da tabela LL(1) (FIRST/FOLLOW → M), feita **uma única vez**. |
| `src/parser.rs` | Analisador sintático (AS): parser preditivo LL(1) dirigido por tabela, com pilha explícita. |
| `src/output.rs` | Geração da saída (tokens, tabela de símbolos, mensagens de erro). |
| `src/main.rs` | Orquestração: leitura única do arquivo → léxico → sintático → escrita única. |
| `samples/*.lcc` | Três programas de exemplo (≥ 100 linhas, sem erros). |
| `tests/exemplo_pdf.lcc` | O exemplo do enunciado (validação). |

## A linguagem LCC-2026-1 (resumo)
- Programa = lista de definições de função (`def nome(params) { ... }`) **ou** um
  único comando, **ou** vazio.
- Tipos: `int`, `float`, `string`; declaração de vetores com `[int_constant]`.
- Comandos: declaração, atribuição, `print`, `read`, `return`, `if/else`, `for`,
  bloco `{ ... }`, `break;` e o comando vazio `;`.
- Atribuição: `LVALUE = (EXPRESSÃO | new ... | chamada_de_função)`.

**Particularidades da gramática (fiéis ao enunciado):**
- `return;` **não** retorna valor (`return x;` é erro sintático).
- Chamadas de função só aparecem como lado direito de uma atribuição, e seus
  **argumentos são apenas identificadores** (ex.: `r = f(a, b);`).
- Operadores relacionais aparecem só no topo de uma `EXPRESSION`
  (ex.: em condições); **não** dentro de parênteses.

## Notas de implementação
- **Análise léxica:** baseada em diagramas de transição (autômato finito),
  leitura caractere a caractere sobre um buffer único (arquivo lido em uma só
  chamada), com classificação por byte (ASCII). Comentários `// ...` e
  `/* ... */` são suportados e ignorados.
- **Tabela de reconhecimento construída uma única vez:** em vez de uma tabela
  fixa escrita à mão (248 células), o programa **calcula** NULLABLE/FIRST/FOLLOW
  e monta a tabela LL(1) na inicialização (uma única vez, em microssegundos,
  usando conjuntos como *bitsets*). Isso satisfaz "construir a tabela uma única
  vez", evita erros de transcrição e demonstra o algoritmo visto em aula. O custo
  é desprezível frente ao tempo de partida do processo.
- **Gramática LL(1):** sem recursão à esquerda; fatorada à esquerda. A única
  fatoração não trivial é o lado direito de `ATRIBSTAT` (ver cabeçalho de
  `src/main.rs`). O conflito *dangling else* é resolvido pela regra do `if` mais
  próximo.

## Entrega
Inclua na entrega: a pasta `src/`, o `Cargo.toml`, o `Makefile`, este `README.md`
e a pasta `samples/`. **Não** é necessário enviar a pasta `target/` (artefatos de
compilação) nem o `Cargo.lock`.
