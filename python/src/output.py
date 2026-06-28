"""Geracao da saida: lista de tokens, tabela de simbolos e mensagens de erro.
Tudo e acumulado em uma lista de strings e impresso de uma so vez em main,
evitando I/O no laco quente. (Equivale a src/output.rs.)"""

from grammar import is_nt, sym_name
from tokens import (
    token_name, TK_EOF, TK_IDENT, TK_INT_CONST, TK_FLOAT_CONST, TK_STRING_CONST,
)


def _sym_disp(sym):
    """Texto de um simbolo na forma sentencial ('$' para o fim de entrada)."""
    if (not is_nt(sym)) and sym == TK_EOF:
        return "$"
    return sym_name(sym)


def _lexeme(src, t):
    return src[t.start:t.start + t.len_].decode("utf-8", "replace")


def render_tokens(out, tokens, src):
    """Escreve a lista de tokens na ordem de ocorrencia."""
    out.append("=== TOKENS ===\n")
    for t in tokens:
        if t.code == TK_EOF:
            continue
        if t.code == TK_IDENT:
            lex = _lexeme(src, t)
            out.append("{:<16} {:<20} (linha {}, coluna {})  [simbolo #{}]\n".format(
                "ident", lex, t.line, t.col, t.sym))
        elif t.code in (TK_INT_CONST, TK_FLOAT_CONST, TK_STRING_CONST):
            lex = _lexeme(src, t)
            out.append("{:<16} {:<20} (linha {}, coluna {})\n".format(
                token_name(t.code), lex, t.line, t.col))
        else:
            out.append("{:<16} {:<20} (linha {}, coluna {})\n".format(
                token_name(t.code), "", t.line, t.col))


def render_symtab(out, sym):
    """Escreve a tabela de simbolos: cada identificador e suas ocorrencias."""
    out.append("\n=== TABELA DE SIMBOLOS ===\n")
    for sid, name in enumerate(sym.names):
        nm = name.decode("utf-8", "replace")
        parts = ", ".join("({},{})".format(l, c) for (l, c) in sym.occ[sid])
        out.append("{:<20} ocorrencias: {}\n".format(nm, parts))


def format_parse_error(e):
    """Formata um erro sintatico no formato exigido pelo enunciado."""
    lines = []
    lines.append("Erro sintatico: linha {}, coluna {}\n".format(e.line, e.col))
    lines.append("  token da entrada: {}\n".format(token_name(e.token_code)))
    if e.expected is not None:
        lines.append("  esperado: {}\n".format(_sym_disp(e.expected)))
    # Nao-terminal mais a esquerda de alpha = nao-terminal mais ao topo da pilha.
    leftmost = None
    for sym in reversed(e.stack):
        if is_nt(sym):
            leftmost = sym
            break
    if leftmost is not None:
        lines.append("  nao-terminal mais a esquerda: {}\n".format(sym_name(leftmost)))
    # Forma sentencial alpha = pilha do topo para o fundo.
    forma = " ".join(_sym_disp(sym) for sym in reversed(e.stack))
    lines.append("  forma sentencial: " + forma + "\n")
    return "".join(lines)
