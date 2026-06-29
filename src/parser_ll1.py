"""Analisador sintatico (AS): parser preditivo LL(1) dirigido por tabela, com
pilha explicita. NAO e recursivo-descendente: o reconhecimento da pertinencia e
feito exclusivamente pela tabela + pilha. (Equivale a src/parser.rs.)"""

from grammar import PRODS, NT_BASE, PROGRAM, nt, is_nt
from tokens import TK_EOF


class ParseError(Exception):
    """Erro sintatico com os dados exigidos pelo enunciado: a forma sentencial
    (pilha), o nao-terminal mais a esquerda e o token da entrada."""

    def __init__(self, line, col, token_code, expected, stack):
        super().__init__("erro sintatico")
        self.line = line
        self.col = col
        self.token_code = token_code
        self.expected = expected  # terminal esperado, ou None se a celula da tabela estava vazia
        self.stack = stack        # forma sentencial restante = pilha (fundo -> topo)


def parse(tokens, M):
    """Reconhece a entrada `tokens` (terminada por TK_EOF) usando a tabela `M`.
    Retorna None em caso de sucesso; lanca ParseError caso contrario."""
    # Pilha inicial: [ $, PROGRAM ]  (o topo e o ultimo elemento da lista)
    stack = [TK_EOF, nt(PROGRAM)]
    ip = 0
    while True:
        x = stack[-1]
        tok = tokens[ip]
        a = tok.code

        if is_nt(x):
            # Topo e nao-terminal: consulta a tabela.
            p = M[x - NT_BASE][a]
            if p == 0:
                raise ParseError(tok.line, tok.col, a, None, list(stack))
            stack.pop()
            # Empilha o lado direito da producao da direita para a esquerda
            # (nada para producoes-epsilon).
            for sym in reversed(PRODS[p][1]):
                stack.append(sym)
        else:
            # Topo e terminal: precisa casar com o token atual.
            if x == a:
                if x == TK_EOF:
                    return  # '$' casou com o fim da entrada -> ACEITA
                stack.pop()
                ip += 1
            else:
                raise ParseError(tok.line, tok.col, a, x, list(stack))
