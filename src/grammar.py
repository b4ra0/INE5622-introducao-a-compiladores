"""Gramatica LCC-2026-1 na forma convencional, fatorada a esquerda e LL(1), e a
construcao (UMA UNICA VEZ) da tabela de reconhecimento LL(1).

A tabela e construida a partir das producoes: calcula-se NULLABLE, FIRST e FOLLOW
e, entao, M[nao-terminal][terminal] = numero da producao. Conjuntos de terminais
sao representados como inteiros usados como bitmasks (1 << codigo).
(Equivale a src/grammar.rs da versao em Rust.)"""

from tokens import (
    NUM_TERM, TK_EOF, token_name,
    TK_IDENT, TK_INT_CONST, TK_FLOAT_CONST, TK_STRING_CONST,
    TK_DEF, TK_INT, TK_FLOAT, TK_STRING, TK_BREAK, TK_PRINT, TK_READ, TK_RETURN,
    TK_IF, TK_ELSE, TK_FOR, TK_NEW, TK_NULL,
    TK_LPAREN, TK_RPAREN, TK_LBRACE, TK_RBRACE, TK_LBRACK, TK_RBRACK, TK_SEMI,
    TK_COMMA, TK_ASSIGN, TK_LT, TK_GT, TK_LE, TK_GE, TK_EQ, TK_NE,
    TK_PLUS, TK_MINUS, TK_STAR, TK_SLASH, TK_PERCENT,
)

# --- Indices dos nao-terminais (0..NUM_NT) ---
NUM_NT = 40
PROGRAM = 0
FUNCLIST = 1
FUNCLIST_T = 2
FUNCDEF = 3
PARAMLIST = 4
PARAMLIST_T = 5
TYPE = 6
STATEMENT = 7
VARDECL = 8
VARDECL_T = 9
ATRIBSTAT = 10
ATRIBSTAT_RHS = 11
ATRIB_IDENT_T = 12
EXPR_AFTER_LVALUE = 13
EXPRESSION_NOID = 14
UNARYEXPR_NOID = 15
FACTOR_NOID = 16
PARAMLISTCALL = 17
PARAMLISTCALL_T = 18
PRINTSTAT = 19
READSTAT = 20
RETURNSTAT = 21
IFSTAT = 22
IFSTAT_T = 23
FORSTAT = 24
STATELIST = 25
STATELIST_T = 26
ALLOCEXPRESSION = 27
ALLOC_T = 28
EXPRESSION = 29
EXPRESSION_T = 30
RELOP = 31
NUMEXPRESSION = 32
NUMEXPRESSION_T = 33
TERM = 34
TERM_T = 35
UNARYEXPR = 36
FACTOR = 37
LVALUE = 38
LVALUE_T = 39

# Codigos de simbolo >= NT_BASE sao nao-terminais (indice = codigo - NT_BASE);
# codigos < NT_BASE sao terminais (o proprio codigo de token).
NT_BASE = 128


def nt(i):
    return NT_BASE + i


def is_nt(sym):
    return sym >= NT_BASE


NT_NAMES = [
    "PROGRAM", "FUNCLIST", "FUNCLIST_T", "FUNCDEF", "PARAMLIST", "PARAMLIST_T",
    "TYPE", "STATEMENT", "VARDECL", "VARDECL_T", "ATRIBSTAT", "ATRIBSTAT_RHS",
    "ATRIB_IDENT_T", "EXPR_AFTER_LVALUE", "EXPRESSION_NOID", "UNARYEXPR_NOID",
    "FACTOR_NOID", "PARAMLISTCALL", "PARAMLISTCALL_T", "PRINTSTAT", "READSTAT",
    "RETURNSTAT", "IFSTAT", "IFSTAT_T", "FORSTAT", "STATELIST", "STATELIST_T",
    "ALLOCEXPRESSION", "ALLOC_T", "EXPRESSION", "EXPRESSION_T", "RELOP",
    "NUMEXPRESSION", "NUMEXPRESSION_T", "TERM", "TERM_T", "UNARYEXPR", "FACTOR",
    "LVALUE", "LVALUE_T",
]


def sym_name(sym):
    """Nome de qualquer simbolo (terminal ou nao-terminal) para mensagens."""
    if is_nt(sym):
        return NT_NAMES[sym - NT_BASE]
    return token_name(sym)


# As 90 producoes da gramatica LCC-2026-1: PRODS[i] = (lhs, rhs_tupla),
# indices 1..90 (indice 0 nao usado). Ver Apendice A do plano.
PRODS = [
    (0, ()),  # 0: nao usado
    (PROGRAM, (nt(STATEMENT),)),                                            # 1
    (PROGRAM, (nt(FUNCLIST),)),                                             # 2
    (PROGRAM, ()),                                                          # 3
    (FUNCLIST, (nt(FUNCDEF), nt(FUNCLIST_T))),                             # 4
    (FUNCLIST_T, (nt(FUNCLIST),)),                                          # 5
    (FUNCLIST_T, ()),                                                       # 6
    (FUNCDEF, (TK_DEF, TK_IDENT, TK_LPAREN, nt(PARAMLIST), TK_RPAREN,
               TK_LBRACE, nt(STATELIST), TK_RBRACE)),                       # 7
    (PARAMLIST, (nt(TYPE), TK_IDENT, nt(PARAMLIST_T))),                    # 8
    (PARAMLIST, ()),                                                        # 9
    (PARAMLIST_T, (TK_COMMA, nt(PARAMLIST))),                              # 10
    (PARAMLIST_T, ()),                                                      # 11
    (TYPE, (TK_INT,)),                                                      # 12
    (TYPE, (TK_FLOAT,)),                                                    # 13
    (TYPE, (TK_STRING,)),                                                   # 14
    (STATEMENT, (nt(VARDECL), TK_SEMI)),                                    # 15
    (STATEMENT, (nt(ATRIBSTAT), TK_SEMI)),                                  # 16
    (STATEMENT, (nt(PRINTSTAT), TK_SEMI)),                                  # 17
    (STATEMENT, (nt(READSTAT), TK_SEMI)),                                   # 18
    (STATEMENT, (nt(RETURNSTAT), TK_SEMI)),                                 # 19
    (STATEMENT, (nt(IFSTAT),)),                                             # 20
    (STATEMENT, (nt(FORSTAT),)),                                            # 21
    (STATEMENT, (TK_LBRACE, nt(STATELIST), TK_RBRACE)),                    # 22
    (STATEMENT, (TK_BREAK, TK_SEMI)),                                       # 23
    (STATEMENT, (TK_SEMI,)),                                                # 24
    (VARDECL, (nt(TYPE), TK_IDENT, nt(VARDECL_T))),                        # 25
    (VARDECL_T, (TK_LBRACK, TK_INT_CONST, TK_RBRACK, nt(VARDECL_T))),      # 26
    (VARDECL_T, ()),                                                        # 27
    (ATRIBSTAT, (nt(LVALUE), TK_ASSIGN, nt(ATRIBSTAT_RHS))),               # 28
    (ATRIBSTAT_RHS, (nt(ALLOCEXPRESSION),)),                               # 29
    (ATRIBSTAT_RHS, (TK_IDENT, nt(ATRIB_IDENT_T))),                        # 30
    (ATRIBSTAT_RHS, (nt(EXPRESSION_NOID),)),                               # 31
    (ATRIB_IDENT_T, (TK_LPAREN, nt(PARAMLISTCALL), TK_RPAREN)),            # 32
    (ATRIB_IDENT_T, (nt(LVALUE_T), nt(EXPR_AFTER_LVALUE))),                # 33
    (EXPR_AFTER_LVALUE, (nt(TERM_T), nt(NUMEXPRESSION_T), nt(EXPRESSION_T))),  # 34
    (EXPRESSION_NOID, (nt(UNARYEXPR_NOID), nt(TERM_T), nt(NUMEXPRESSION_T),
                       nt(EXPRESSION_T))),                                  # 35
    (UNARYEXPR_NOID, (TK_PLUS, nt(FACTOR_NOID))),                          # 36
    (UNARYEXPR_NOID, (TK_MINUS, nt(FACTOR_NOID))),                         # 37
    (UNARYEXPR_NOID, (nt(FACTOR_NOID),)),                                  # 38
    (FACTOR_NOID, (TK_INT_CONST,)),                                        # 39
    (FACTOR_NOID, (TK_FLOAT_CONST,)),                                      # 40
    (FACTOR_NOID, (TK_STRING_CONST,)),                                     # 41
    (FACTOR_NOID, (TK_NULL,)),                                             # 42
    (FACTOR_NOID, (TK_LPAREN, nt(NUMEXPRESSION), TK_RPAREN)),              # 43
    (PARAMLISTCALL, (TK_IDENT, nt(PARAMLISTCALL_T))),                      # 44
    (PARAMLISTCALL, ()),                                                    # 45
    (PARAMLISTCALL_T, (TK_COMMA, nt(PARAMLISTCALL))),                      # 46
    (PARAMLISTCALL_T, ()),                                                  # 47
    (PRINTSTAT, (TK_PRINT, nt(EXPRESSION))),                               # 48
    (READSTAT, (TK_READ, nt(LVALUE))),                                     # 49
    (RETURNSTAT, (TK_RETURN,)),                                            # 50
    (IFSTAT, (TK_IF, TK_LPAREN, nt(EXPRESSION), TK_RPAREN, nt(STATEMENT),
              nt(IFSTAT_T))),                                              # 51
    (IFSTAT_T, (TK_ELSE, nt(STATEMENT))),                                  # 52
    (IFSTAT_T, ()),                                                         # 53
    (FORSTAT, (TK_FOR, TK_LPAREN, nt(ATRIBSTAT), TK_SEMI, nt(EXPRESSION),
               TK_SEMI, nt(ATRIBSTAT), TK_RPAREN, nt(STATEMENT))),         # 54
    (STATELIST, (nt(STATEMENT), nt(STATELIST_T))),                         # 55
    (STATELIST_T, (nt(STATELIST),)),                                       # 56
    (STATELIST_T, ()),                                                      # 57
    (ALLOCEXPRESSION, (TK_NEW, nt(TYPE), TK_LBRACK, nt(NUMEXPRESSION),
                       TK_RBRACK, nt(ALLOC_T))),                           # 58
    (ALLOC_T, (TK_LBRACK, nt(NUMEXPRESSION), TK_RBRACK, nt(ALLOC_T))),     # 59
    (ALLOC_T, ()),                                                          # 60
    (EXPRESSION, (nt(NUMEXPRESSION), nt(EXPRESSION_T))),                   # 61
    (EXPRESSION_T, (nt(RELOP), nt(NUMEXPRESSION))),                        # 62
    (EXPRESSION_T, ()),                                                     # 63
    (RELOP, (TK_LT,)),                                                      # 64
    (RELOP, (TK_GT,)),                                                      # 65
    (RELOP, (TK_LE,)),                                                      # 66
    (RELOP, (TK_GE,)),                                                      # 67
    (RELOP, (TK_EQ,)),                                                      # 68
    (RELOP, (TK_NE,)),                                                      # 69
    (NUMEXPRESSION, (nt(TERM), nt(NUMEXPRESSION_T))),                      # 70
    (NUMEXPRESSION_T, (TK_PLUS, nt(TERM), nt(NUMEXPRESSION_T))),           # 71
    (NUMEXPRESSION_T, (TK_MINUS, nt(TERM), nt(NUMEXPRESSION_T))),          # 72
    (NUMEXPRESSION_T, ()),                                                  # 73
    (TERM, (nt(UNARYEXPR), nt(TERM_T))),                                   # 74
    (TERM_T, (TK_STAR, nt(UNARYEXPR), nt(TERM_T))),                        # 75
    (TERM_T, (TK_SLASH, nt(UNARYEXPR), nt(TERM_T))),                       # 76
    (TERM_T, (TK_PERCENT, nt(UNARYEXPR), nt(TERM_T))),                     # 77
    (TERM_T, ()),                                                           # 78
    (UNARYEXPR, (TK_PLUS, nt(FACTOR))),                                    # 79
    (UNARYEXPR, (TK_MINUS, nt(FACTOR))),                                   # 80
    (UNARYEXPR, (nt(FACTOR),)),                                            # 81
    (FACTOR, (TK_INT_CONST,)),                                             # 82
    (FACTOR, (TK_FLOAT_CONST,)),                                           # 83
    (FACTOR, (TK_STRING_CONST,)),                                          # 84
    (FACTOR, (TK_NULL,)),                                                  # 85
    (FACTOR, (nt(LVALUE),)),                                               # 86
    (FACTOR, (TK_LPAREN, nt(NUMEXPRESSION), TK_RPAREN)),                   # 87
    (LVALUE, (TK_IDENT, nt(LVALUE_T))),                                    # 88
    (LVALUE_T, (TK_LBRACK, nt(NUMEXPRESSION), TK_RBRACK, nt(LVALUE_T))),   # 89
    (LVALUE_T, ()),                                                         # 90
]


def _first_of_seq(rhs, first, nullable):
    """FIRST de uma sequencia: devolve (conjunto de terminais, anulavel?)."""
    s = 0
    for sym in rhs:
        if is_nt(sym):
            i = sym - NT_BASE
            s |= first[i]
            if not nullable[i]:
                return (s, False)
        else:
            s |= (1 << sym)
            return (s, False)
    return (s, True)  # todos os simbolos anulaveis (ou rhs vazio)


def build_table():
    """Constroi a tabela LL(1) UMA UNICA VEZ (NULLABLE, FIRST, FOLLOW e, entao,
    M[nao-terminal][terminal] = numero da producao; 0 = celula vazia = erro)."""
    nullable = [False] * NUM_NT
    first = [0] * NUM_NT
    follow = [0] * NUM_NT

    # --- NULLABLE (ponto fixo) ---
    changed = True
    while changed:
        changed = False
        for p in range(1, 91):
            lhs, rhs = PRODS[p]
            if nullable[lhs]:
                continue
            all_null = True
            for sym in rhs:
                if is_nt(sym) and nullable[sym - NT_BASE]:
                    continue
                all_null = False
                break
            if all_null:
                nullable[lhs] = True
                changed = True

    # --- FIRST (ponto fixo) ---
    changed = True
    while changed:
        changed = False
        for p in range(1, 91):
            lhs, rhs = PRODS[p]
            s, _ = _first_of_seq(rhs, first, nullable)
            before = first[lhs]
            first[lhs] = before | s
            if first[lhs] != before:
                changed = True

    # --- FOLLOW (ponto fixo); FOLLOW(PROGRAM) contem '$' ---
    follow[PROGRAM] |= (1 << TK_EOF)
    changed = True
    while changed:
        changed = False
        for p in range(1, 91):
            lhs, rhs = PRODS[p]
            n = len(rhs)
            for i in range(n):
                sym = rhs[i]
                if not is_nt(sym):
                    continue
                bi = sym - NT_BASE
                before = follow[bi]
                tail_first, tail_nullable = _first_of_seq(rhs[i + 1:], first, nullable)
                follow[bi] |= tail_first
                if tail_nullable:
                    follow[bi] |= follow[lhs]
                if follow[bi] != before:
                    changed = True

    # --- Construcao de M ---
    M = [[0] * NUM_TERM for _ in range(NUM_NT)]
    # Passo 1: entradas derivadas de FIRST (nao-vazio).
    for p in range(1, 91):
        lhs, rhs = PRODS[p]
        fset, _ = _first_of_seq(rhs, first, nullable)
        for t in range(NUM_TERM):
            if (fset >> t) & 1 and M[lhs][t] == 0:
                M[lhs][t] = p
    # Passo 2: entradas derivadas de FOLLOW (producoes anulaveis), apenas em
    # celulas vazias. Isso resolve o "dangling else" preferindo `else STATEMENT`.
    for p in range(1, 91):
        lhs, rhs = PRODS[p]
        _, rhs_nullable = _first_of_seq(rhs, first, nullable)
        if rhs_nullable:
            fl = follow[lhs]
            for t in range(NUM_TERM):
                if (fl >> t) & 1 and M[lhs][t] == 0:
                    M[lhs][t] = p
    return M
