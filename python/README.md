# Analisador Léxico e Sintático — LCC-2026-1 (versão Python)

**INE5622 — Introdução a Compiladores**

Esta é a implementação em **Python** do analisador léxico e sintático da linguagem
LCC-2026-1. É um porte 1:1 da versão em Rust (na raiz do repositório): mesma
gramática, mesma tabela LL(1) e mesma saída.

## Integrantes do grupo
- Lucas Barão
- Mateus Silva Teixeira

## Linguagem e versão
- **Python 3** — compatível com a versão **3.11.2** (usa apenas sintaxe padrão).

## Como executar

```sh
make build                            # checa a sintaxe dos módulos (py_compile)
make run FILE=samples/p1_busca.lcc    # executa o analisador
make clean                            # remove caches __pycache__
```

Também pode ser chamado diretamente (o grader passa um único argumento, o caminho
de um arquivo `.lcc`):

```sh
python3 src/main.py samples/p1_busca.lcc
```

## Saída do programa
- **Sem erro léxico:** a lista de tokens (na ordem de ocorrência) + a tabela de
  símbolos (cada identificador com suas ocorrências `(linha, coluna)`) e, em
  seguida, o resultado da análise sintática.
- **Erro léxico:** uma única mensagem `Erro lexico: linha L, coluna C (motivo)`.
- **Sintático (sucesso):** `Entrada reconhecida com sucesso ...`.
- **Erro sintático:** a forma sentencial α (pilha restante), o não-terminal mais
  à esquerda de α e o token da entrada, com linha/coluna.

A saída tem **formato idêntico ao da versão em Rust** — assim é possível validar
o porte comparando as saídas (`diff`) sobre as mesmas entradas.

## Estrutura

| Arquivo | Responsabilidade | Equivalente em Rust |
|---|---|---|
| `src/tokens.py` | códigos de token + classe `Token` | `token.rs` |
| `src/lexer.py` | analisador léxico (DFA byte a byte) | `lexer.rs` |
| `src/symtab.py` | tabela de símbolos (interning + ocorrências) | `symtab.rs` |
| `src/grammar.py` | 90 produções + construção da tabela LL(1) | `grammar.rs` |
| `src/parser_ll1.py` | parser preditivo LL(1) dirigido por tabela | `parser.rs` |
| `src/output.py` | geração da saída | `output.rs` |
| `src/main.py` | orquestração (leitura → léxico → sintático → escrita) | `main.rs` |
| `samples/*.lcc` | três programas de exemplo (≥ 100 linhas, sem erros) | (idênticos) |
| `tests/exemplo_pdf.lcc` | o exemplo do enunciado | (idêntico) |

Dois módulos foram renomeados em relação à versão Rust por causa de nomes da
biblioteca padrão do Python: `token.rs → tokens.py` e `parser.rs → parser_ll1.py`.

## Notas
- **Análise léxica:** baseada em diagrama de transições (autômato finito), leitura
  byte a byte sobre o arquivo lido em uma única chamada; comentários `// ...` e
  `/* ... */` são suportados e ignorados.
- **Tabela de reconhecimento construída uma única vez:** `build_table()` calcula
  NULLABLE/FIRST/FOLLOW (conjuntos como inteiros/bitmasks) e monta a tabela LL(1).
- **Gramática LL(1):** sem recursão à esquerda; fatorada à esquerda (a única
  fatoração não trivial é o lado direito de `ATRIBSTAT`); o conflito *dangling
  else* é resolvido pela regra do `if` mais próximo.

## Observação sobre desempenho (quesito T3)
Por ser interpretado, o tempo de partida do Python (~15–40 ms) é muito maior que o
do binário nativo em Rust (~1 ms). Como as entradas são pequenas, o tempo de
partida domina a medição. Portanto, **a versão recomendada para a entrega avaliada
em velocidade (T3) é a em Rust**; esta versão em Python serve como referência,
comparação e backup.
