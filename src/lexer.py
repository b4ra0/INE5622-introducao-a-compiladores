"""Analisador lexico (AL): scanner que le o fonte byte a byte, implementado como
um diagrama de transicoes (automato finito). Rastreia linha/coluna, constroi a
tabela de simbolos e reporta o primeiro erro lexico. (Equivale a src/lexer.rs.)

O buffer fonte recebido DEVE terminar com um byte sentinela 0 (anexado em main)."""

from tokens import (
    Token, TK_EOF, TK_IDENT, TK_INT_CONST, TK_FLOAT_CONST, TK_STRING_CONST,
    TK_DEF, TK_INT, TK_FLOAT, TK_STRING, TK_BREAK, TK_PRINT, TK_READ, TK_RETURN,
    TK_IF, TK_ELSE, TK_FOR, TK_NEW, TK_NULL,
    TK_LPAREN, TK_RPAREN, TK_LBRACE, TK_RBRACE, TK_LBRACK, TK_RBRACK, TK_SEMI,
    TK_COMMA, TK_ASSIGN, TK_LT, TK_GT, TK_LE, TK_GE, TK_EQ, TK_NE,
    TK_PLUS, TK_MINUS, TK_STAR, TK_SLASH, TK_PERCENT,
)


class LexError(Exception):
    """Erro lexico: posicao (1-based) e uma mensagem curta."""

    def __init__(self, line, col, msg):
        super().__init__(msg)
        self.line = line
        self.col = col
        self.msg = msg


_KEYWORDS = {
    b"def": TK_DEF, b"int": TK_INT, b"float": TK_FLOAT, b"string": TK_STRING,
    b"break": TK_BREAK, b"print": TK_PRINT, b"read": TK_READ, b"return": TK_RETURN,
    b"if": TK_IF, b"else": TK_ELSE, b"for": TK_FOR, b"new": TK_NEW, b"null": TK_NULL,
}

# Constantes de byte (inteiros) usadas no automato.
_NL = 0x0A; _CR = 0x0D; _TAB = 0x09; _SP = 0x20
_SLASH = ord('/'); _STAR = ord('*'); _QUOTE = ord('"'); _DOT = ord('.')
_LPAREN = ord('('); _RPAREN = ord(')'); _LBRACE = ord('{'); _RBRACE = ord('}')
_LBRACK = ord('['); _RBRACK = ord(']'); _SEMI = ord(';'); _COMMA = ord(',')
_PLUS = ord('+'); _MINUS = ord('-'); _PERCENT = ord('%')
_LT = ord('<'); _GT = ord('>'); _EQ = ord('='); _BANG = ord('!')
_US = ord('_')
_a = ord('a'); _z = ord('z'); _A = ord('A'); _Z = ord('Z'); _0 = ord('0'); _9 = ord('9')


def _is_alpha(b):
    return (_A <= b <= _Z) or (_a <= b <= _z)


def _is_digit(b):
    return _0 <= b <= _9


def _is_ident_start(b):
    return b == _US or _is_alpha(b)


def _is_ident_part(b):
    return b == _US or _is_alpha(b) or _is_digit(b)


class _Lexer:
    __slots__ = ("src", "pos", "line", "col", "end")

    def __init__(self, src):
        self.src = src
        self.pos = 0
        self.line = 1
        self.col = 1
        self.end = len(src) - 1  # indice do sentinela

    def peek(self):
        return self.src[self.pos]

    def peek2(self):
        return self.src[self.pos + 1]

    def advance(self):
        b = self.src[self.pos]
        self.pos += 1
        if b == _NL:
            self.line += 1
            self.col = 1
        else:
            self.col += 1
        return b


def tokenize(src, sym):
    """Analisa todo o buffer fonte (terminado em sentinela 0) e devolve a lista
    de tokens. Lanca LexError no primeiro erro lexico."""
    lx = _Lexer(src)
    out = []
    end = lx.end

    while True:
        # --- Estado S0: pular espacos em branco e comentarios ---
        while True:
            c = lx.peek()
            if c == _SP or c == _TAB or c == _CR or c == _NL:
                lx.advance()
            elif c == _SLASH and lx.pos < end and lx.peek2() == _SLASH:
                # comentario de linha
                lx.advance()
                lx.advance()
                while lx.pos < end and lx.peek() != _NL:
                    lx.advance()
            elif c == _SLASH and lx.pos < end and lx.peek2() == _STAR:
                # comentario de bloco
                sl, sc = lx.line, lx.col
                lx.advance()
                lx.advance()
                while True:
                    if lx.pos >= end:
                        raise LexError(sl, sc, "comentario de bloco nao terminado")
                    if lx.peek() == _STAR and lx.pos < end and lx.peek2() == _SLASH:
                        lx.advance()
                        lx.advance()
                        break
                    lx.advance()
            else:
                break

        sline = lx.line
        scol = lx.col
        sstart = lx.pos
        c = lx.peek()

        # --- Fim de arquivo ---
        if lx.pos >= end:
            out.append(Token(TK_EOF, sline, scol, 0, sstart, 0))
            break

        # --- Identificadores / palavras reservadas ---
        if _is_ident_start(c):
            while _is_ident_part(lx.peek()):
                lx.advance()
            lex = src[sstart:lx.pos]
            length = lx.pos - sstart
            kw = _KEYWORDS.get(lex)
            if kw is not None:
                out.append(Token(kw, sline, scol, 0, sstart, length))
            else:
                sid = sym.intern(lex, sline, scol)
                out.append(Token(TK_IDENT, sline, scol, sid, sstart, length))
            continue

        # --- Numeros: int = [0-9]+ ; float = [0-9]+ '.' [0-9]+ ---
        if _is_digit(c):
            while _is_digit(lx.peek()):
                lx.advance()
            is_float = False
            if lx.peek() == _DOT:
                is_float = True
                lx.advance()  # consome '.'
                if not _is_digit(lx.peek()):
                    raise LexError(lx.line, lx.col, "numero mal formado (digito esperado apos '.')")
                while _is_digit(lx.peek()):
                    lx.advance()
            nxt = lx.peek()
            if _is_ident_start(nxt) or nxt == _DOT:
                raise LexError(lx.line, lx.col, "numero mal formado")
            code = TK_FLOAT_CONST if is_float else TK_INT_CONST
            out.append(Token(code, sline, scol, 0, sstart, lx.pos - sstart))
            continue

        # --- Constante string: "..." (sem escapes; nova linha/EOF dentro = erro) ---
        if c == _QUOTE:
            lx.advance()  # aspas de abertura
            while True:
                d = lx.peek()
                if d == _QUOTE:
                    lx.advance()
                    break
                if lx.pos >= end or d == _NL:
                    raise LexError(sline, scol, "string nao terminada")
                lx.advance()
            out.append(Token(TK_STRING_CONST, sline, scol, 0, sstart, lx.pos - sstart))
            continue

        # --- Operadores e pontuacao (munch maximo nos de 2 caracteres) ---
        if c == _LPAREN:
            lx.advance(); code = TK_LPAREN
        elif c == _RPAREN:
            lx.advance(); code = TK_RPAREN
        elif c == _LBRACE:
            lx.advance(); code = TK_LBRACE
        elif c == _RBRACE:
            lx.advance(); code = TK_RBRACE
        elif c == _LBRACK:
            lx.advance(); code = TK_LBRACK
        elif c == _RBRACK:
            lx.advance(); code = TK_RBRACK
        elif c == _SEMI:
            lx.advance(); code = TK_SEMI
        elif c == _COMMA:
            lx.advance(); code = TK_COMMA
        elif c == _PLUS:
            lx.advance(); code = TK_PLUS
        elif c == _MINUS:
            lx.advance(); code = TK_MINUS
        elif c == _STAR:
            lx.advance(); code = TK_STAR
        elif c == _PERCENT:
            lx.advance(); code = TK_PERCENT
        elif c == _SLASH:
            lx.advance(); code = TK_SLASH  # '//' e '/*' ja tratados acima
        elif c == _LT:
            lx.advance()
            if lx.peek() == _EQ:
                lx.advance(); code = TK_LE
            else:
                code = TK_LT
        elif c == _GT:
            lx.advance()
            if lx.peek() == _EQ:
                lx.advance(); code = TK_GE
            else:
                code = TK_GT
        elif c == _EQ:
            lx.advance()
            if lx.peek() == _EQ:
                lx.advance(); code = TK_EQ
            else:
                code = TK_ASSIGN
        elif c == _BANG:
            lx.advance()
            if lx.peek() == _EQ:
                lx.advance(); code = TK_NE
            else:
                raise LexError(sline, scol, "caractere invalido '!' (apenas '!=' e valido)")
        else:
            raise LexError(sline, scol, "caractere invalido")

        out.append(Token(code, sline, scol, 0, sstart, lx.pos - sstart))

    return out
