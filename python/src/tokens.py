"""Definicao dos tokens — contrato compartilhado entre o analisador lexico (AL)
e o analisador sintatico (AS). (Equivale a src/token.rs da versao em Rust.)"""

# --- Codigos de token (categorias inteiras; faixas agrupadas) ---
TK_EOF = 0  # tambem o marcador de fim de entrada '$'

# Terminais nao-triviais
TK_IDENT = 10
TK_INT_CONST = 11
TK_FLOAT_CONST = 12
TK_STRING_CONST = 13

# Palavras reservadas
TK_DEF = 20
TK_INT = 21
TK_FLOAT = 22
TK_STRING = 23
TK_BREAK = 24
TK_PRINT = 25
TK_READ = 26
TK_RETURN = 27
TK_IF = 28
TK_ELSE = 29
TK_FOR = 30
TK_NEW = 31
TK_NULL = 32

# Pontuacao
TK_LPAREN = 40
TK_RPAREN = 41
TK_LBRACE = 42
TK_RBRACE = 43
TK_LBRACK = 44
TK_RBRACK = 45
TK_SEMI = 46
TK_COMMA = 47

# Comparacao / atribuicao
TK_ASSIGN = 50
TK_LT = 51
TK_GT = 52
TK_LE = 53
TK_GE = 54
TK_EQ = 55
TK_NE = 56

# Aritmeticos
TK_PLUS = 60
TK_MINUS = 61
TK_STAR = 62
TK_SLASH = 63
TK_PERCENT = 64

# Numero de colunas (terminais) da tabela LL(1): maior codigo + 1.
NUM_TERM = 65


class Token:
    """Um token lexico.
    - code      : uma das constantes TK_* (categoria do token).
    - line/col  : posicao (1-based) do primeiro caractere do lexema.
    - sym       : id na tabela de simbolos (apenas para identificadores).
    - start/len_: intervalo de bytes do lexema no buffer fonte.
    """
    __slots__ = ("code", "line", "col", "sym", "start", "len_")

    def __init__(self, code, line, col, sym=0, start=0, len_=0):
        self.code = code
        self.line = line
        self.col = col
        self.sym = sym
        self.start = start
        self.len_ = len_


_NAMES = {
    TK_EOF: "$",
    TK_IDENT: "ident",
    TK_INT_CONST: "int_constant",
    TK_FLOAT_CONST: "float_constant",
    TK_STRING_CONST: "string_constant",
    TK_DEF: "def", TK_INT: "int", TK_FLOAT: "float", TK_STRING: "string",
    TK_BREAK: "break", TK_PRINT: "print", TK_READ: "read", TK_RETURN: "return",
    TK_IF: "if", TK_ELSE: "else", TK_FOR: "for", TK_NEW: "new", TK_NULL: "null",
    TK_LPAREN: "(", TK_RPAREN: ")", TK_LBRACE: "{", TK_RBRACE: "}",
    TK_LBRACK: "[", TK_RBRACK: "]", TK_SEMI: ";", TK_COMMA: ",",
    TK_ASSIGN: "=", TK_LT: "<", TK_GT: ">", TK_LE: "<=", TK_GE: ">=",
    TK_EQ: "==", TK_NE: "!=",
    TK_PLUS: "+", TK_MINUS: "-", TK_STAR: "*", TK_SLASH: "/", TK_PERCENT: "%",
}


def token_name(code):
    """Nome legivel de um terminal (lista de tokens e mensagens de erro)."""
    return _NAMES.get(code, "?")
