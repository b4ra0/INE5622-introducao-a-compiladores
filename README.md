# Analisador Léxico e Sintático — LCC-2026-1

**INE5622 — Introdução a Compiladores**

Implementação em **Python** de um analisador léxico e sintático para a linguagem
LCC-2026-1. O programa recebe um arquivo `.lcc` e produz a lista de tokens, a
tabela de símbolos e o resultado da análise sintática (LL(1) dirigida por tabela).

## Integrantes do grupo
- Lucas Barão
- Mateus Silva Teixeira

## Linguagem e versão
- **Python 3** — compatível com a versão **3.11.2** (usa apenas sintaxe padrão;
  não depende de bibliotecas externas).

## Como executar

```sh
make build                            # checa a sintaxe dos módulos (py_compile)
make run FILE=samples/p1_busca.lcc    # executa o analisador
make clean                            # remove caches __pycache__
```

Também pode ser chamado diretamente (um único argumento: o caminho de um arquivo
`.lcc`):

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

## Estrutura

| Arquivo | Responsabilidade |
|---|---|
| `src/tokens.py` | códigos de token + classe `Token` (contrato léxico ↔ sintático) |
| `src/lexer.py` | analisador léxico (autômato finito, leitura byte a byte) |
| `src/symtab.py` | tabela de símbolos (interning + ocorrências por identificador) |
| `src/grammar.py` | 90 produções + construção da tabela LL(1) (FIRST/FOLLOW) |
| `src/parser_ll1.py` | parser preditivo LL(1) dirigido por tabela (pilha explícita) |
| `src/output.py` | geração da saída (tokens, tabela de símbolos, erros) |
| `src/main.py` | orquestração (leitura → léxico → sintático → escrita) |
| `samples/*.lcc` | três programas de exemplo (≥ 100 linhas, sem erros) |
| `tests/exemplo_pdf.lcc` | o exemplo do enunciado |

O relatório completo do trabalho está em `RESUMO.md`.

## Notas de implementação
- **Análise léxica:** baseada em diagrama de transições (autômato finito), leitura
  byte a byte sobre o arquivo lido em uma única chamada; comentários `// ...` e
  `/* ... */` são suportados e ignorados.
- **Tabela de reconhecimento construída uma única vez:** `build_table()` calcula
  NULLABLE/FIRST/FOLLOW (conjuntos representados como inteiros/bitmasks) e monta a
  tabela LL(1) a partir das produções da gramática.
- **Gramática LL(1):** sem recursão à esquerda; fatorada à esquerda (a única
  fatoração não trivial é o lado direito de `ATRIBSTAT`); o conflito *dangling
  else* é resolvido pela regra do `if` mais próximo.
- **Desempenho:** o arquivo é lido de uma só vez, a saída é acumulada e escrita de
  uma única vez no final (nada é impresso dentro dos laços), os tokens usam
  códigos inteiros e a tabela LL(1) é construída uma única vez.
