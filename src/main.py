"""=====================================================================
Analisador Lexico e Sintatico da linguagem LCC-2026-1.
INE5622 - Introducao a Compiladores.

Integrantes do grupo:
  - Lucas Barao
  - Mateus Silva Teixeira

Linguagem de implementacao: Python 3 (compativel com a versao 3.11.2).

Modificacoes na gramatica (permitidas pelo enunciado, aqui documentadas):
  1. Fatoracao a esquerda do lado direito de ATRIBSTAT: apos "=", tanto
     EXPRESSION (que pode comecar com ident) quanto FUNCCALL (ident "(")
     comecam com ident. Resolvido fatorando o ident e decidindo pelo proximo
     token: "(" => chamada de funcao; caso contrario => LVALUE dentro de
     expressao. Auxiliares: ATRIBSTAT_RHS, ATRIB_IDENT_T, EXPR_AFTER_LVALUE,
     EXPRESSION_NOID, UNARYEXPR_NOID, FACTOR_NOID (ver src/grammar.py).
  2. Conflito "dangling else" (inerente a linguagem) resolvido associando o
     "else" ao "if" mais proximo.

Uso:  python3 src/main.py <arquivo.lcc>

Pipeline:  arquivo -> (leitura unica) -> lexer -> tokens
                   -> parser LL(1) dirigido por tabela -> sucesso/erro.
Toda a saida e acumulada e impressa de uma so vez no final.
====================================================================="""

import sys

from lexer import tokenize, LexError
from symtab import SymTab
from grammar import build_table
from parser_ll1 import parse, ParseError
import output


def main():
    # --- Argumento: caminho do arquivo .lcc ---
    if len(sys.argv) < 2:
        sys.stderr.write("uso: python3 src/main.py <arquivo.lcc>\n")
        sys.exit(2)
    path = sys.argv[1]

    # --- Leitura de todo o arquivo em uma unica chamada ---
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError as e:
        sys.stderr.write("erro ao abrir '{}': {}\n".format(path, e))
        sys.exit(1)

    src = data + b"\x00"  # byte sentinela para o lexer

    out = []
    sym = SymTab()

    try:
        tokens = tokenize(src, sym)
    except LexError as e:
        # Caso haja erro lexico: imprime apenas a mensagem (linha e coluna).
        out.append("Erro lexico: linha {}, coluna {} ({})\n".format(e.line, e.col, e.msg))
        sys.stdout.write("".join(out))
        return

    # Sem erro lexico: lista de tokens + tabela de simbolos, depois o parser.
    output.render_tokens(out, tokens, src)
    output.render_symtab(out, sym)

    M = build_table()  # tabela LL(1) construida uma unica vez
    out.append("\n=== ANALISE SINTATICA ===\n")
    try:
        parse(tokens, M)
        out.append("Entrada reconhecida com sucesso (pertence a LCC-2026-1).\n")
    except ParseError as e:
        out.append(output.format_parse_error(e))

    # --- Escrita unica da saida ---
    sys.stdout.write("".join(out))


if __name__ == "__main__":
    main()
