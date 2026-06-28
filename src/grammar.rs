//! Gramatica LCC-2026-1 na forma convencional, fatorada a esquerda e LL(1),
//! e a construcao (UMA UNICA VEZ) da tabela de reconhecimento LL(1).
//!
//! A tabela e construida a partir das producoes: calcula-se NULLABLE, FIRST e
//! FOLLOW e, entao, a tabela M[nao-terminal][terminal] = numero da producao.
//! Isso satisfaz "construir a tabela uma unica vez" e custa apenas microssegundos
//! (uso de conjuntos como bitsets u128, pois ha no maximo 65 terminais).

use crate::token::*;

// --- Indices dos nao-terminais (0..NUM_NT) ---
pub const NUM_NT: usize = 40;
pub const PROGRAM: u16 = 0;
pub const FUNCLIST: u16 = 1;
pub const FUNCLIST_T: u16 = 2;
pub const FUNCDEF: u16 = 3;
pub const PARAMLIST: u16 = 4;
pub const PARAMLIST_T: u16 = 5;
pub const TYPE: u16 = 6;
pub const STATEMENT: u16 = 7;
pub const VARDECL: u16 = 8;
pub const VARDECL_T: u16 = 9;
pub const ATRIBSTAT: u16 = 10;
pub const ATRIBSTAT_RHS: u16 = 11;
pub const ATRIB_IDENT_T: u16 = 12;
pub const EXPR_AFTER_LVALUE: u16 = 13;
pub const EXPRESSION_NOID: u16 = 14;
pub const UNARYEXPR_NOID: u16 = 15;
pub const FACTOR_NOID: u16 = 16;
pub const PARAMLISTCALL: u16 = 17;
pub const PARAMLISTCALL_T: u16 = 18;
pub const PRINTSTAT: u16 = 19;
pub const READSTAT: u16 = 20;
pub const RETURNSTAT: u16 = 21;
pub const IFSTAT: u16 = 22;
pub const IFSTAT_T: u16 = 23;
pub const FORSTAT: u16 = 24;
pub const STATELIST: u16 = 25;
pub const STATELIST_T: u16 = 26;
pub const ALLOCEXPRESSION: u16 = 27;
pub const ALLOC_T: u16 = 28;
pub const EXPRESSION: u16 = 29;
pub const EXPRESSION_T: u16 = 30;
pub const RELOP: u16 = 31;
pub const NUMEXPRESSION: u16 = 32;
pub const NUMEXPRESSION_T: u16 = 33;
pub const TERM: u16 = 34;
pub const TERM_T: u16 = 35;
pub const UNARYEXPR: u16 = 36;
pub const FACTOR: u16 = 37;
pub const LVALUE: u16 = 38;
pub const LVALUE_T: u16 = 39;

/// Codigos de simbolo >= NT_BASE sao nao-terminais (indice = codigo - NT_BASE);
/// codigos < NT_BASE sao terminais (o proprio codigo de token).
pub const NT_BASE: u16 = 128;

#[inline]
pub const fn nt(i: u16) -> u16 {
    NT_BASE + i
}
#[inline]
pub fn is_nt(sym: u16) -> bool {
    sym >= NT_BASE
}

pub const NT_NAMES: [&str; NUM_NT] = [
    "PROGRAM", "FUNCLIST", "FUNCLIST_T", "FUNCDEF", "PARAMLIST", "PARAMLIST_T",
    "TYPE", "STATEMENT", "VARDECL", "VARDECL_T", "ATRIBSTAT", "ATRIBSTAT_RHS",
    "ATRIB_IDENT_T", "EXPR_AFTER_LVALUE", "EXPRESSION_NOID", "UNARYEXPR_NOID",
    "FACTOR_NOID", "PARAMLISTCALL", "PARAMLISTCALL_T", "PRINTSTAT", "READSTAT",
    "RETURNSTAT", "IFSTAT", "IFSTAT_T", "FORSTAT", "STATELIST", "STATELIST_T",
    "ALLOCEXPRESSION", "ALLOC_T", "EXPRESSION", "EXPRESSION_T", "RELOP",
    "NUMEXPRESSION", "NUMEXPRESSION_T", "TERM", "TERM_T", "UNARYEXPR", "FACTOR",
    "LVALUE", "LVALUE_T",
];

/// Nome de qualquer simbolo (terminal ou nao-terminal) para mensagens.
pub fn sym_name(sym: u16) -> &'static str {
    if is_nt(sym) {
        NT_NAMES[(sym - NT_BASE) as usize]
    } else {
        token_name(sym)
    }
}

/// Uma producao A -> rhs.
pub struct Prod {
    pub lhs: u16,
    pub rhs: &'static [u16],
}

/// As 90 producoes da gramatica LCC-2026-1 (indice 1..=90; o indice 0 nao e usado).
/// Veja o relatorio/README para a derivacao (Apendice A do plano).
pub const PRODS: [Prod; 91] = [
    Prod { lhs: 0, rhs: &[] }, // 0: nao usado
    Prod { lhs: PROGRAM, rhs: &[nt(STATEMENT)] }, // 1
    Prod { lhs: PROGRAM, rhs: &[nt(FUNCLIST)] }, // 2
    Prod { lhs: PROGRAM, rhs: &[] }, // 3
    Prod { lhs: FUNCLIST, rhs: &[nt(FUNCDEF), nt(FUNCLIST_T)] }, // 4
    Prod { lhs: FUNCLIST_T, rhs: &[nt(FUNCLIST)] }, // 5
    Prod { lhs: FUNCLIST_T, rhs: &[] }, // 6
    Prod { lhs: FUNCDEF, rhs: &[TK_DEF, TK_IDENT, TK_LPAREN, nt(PARAMLIST), TK_RPAREN, TK_LBRACE, nt(STATELIST), TK_RBRACE] }, // 7
    Prod { lhs: PARAMLIST, rhs: &[nt(TYPE), TK_IDENT, nt(PARAMLIST_T)] }, // 8
    Prod { lhs: PARAMLIST, rhs: &[] }, // 9
    Prod { lhs: PARAMLIST_T, rhs: &[TK_COMMA, nt(PARAMLIST)] }, // 10
    Prod { lhs: PARAMLIST_T, rhs: &[] }, // 11
    Prod { lhs: TYPE, rhs: &[TK_INT] }, // 12
    Prod { lhs: TYPE, rhs: &[TK_FLOAT] }, // 13
    Prod { lhs: TYPE, rhs: &[TK_STRING] }, // 14
    Prod { lhs: STATEMENT, rhs: &[nt(VARDECL), TK_SEMI] }, // 15
    Prod { lhs: STATEMENT, rhs: &[nt(ATRIBSTAT), TK_SEMI] }, // 16
    Prod { lhs: STATEMENT, rhs: &[nt(PRINTSTAT), TK_SEMI] }, // 17
    Prod { lhs: STATEMENT, rhs: &[nt(READSTAT), TK_SEMI] }, // 18
    Prod { lhs: STATEMENT, rhs: &[nt(RETURNSTAT), TK_SEMI] }, // 19
    Prod { lhs: STATEMENT, rhs: &[nt(IFSTAT)] }, // 20
    Prod { lhs: STATEMENT, rhs: &[nt(FORSTAT)] }, // 21
    Prod { lhs: STATEMENT, rhs: &[TK_LBRACE, nt(STATELIST), TK_RBRACE] }, // 22
    Prod { lhs: STATEMENT, rhs: &[TK_BREAK, TK_SEMI] }, // 23
    Prod { lhs: STATEMENT, rhs: &[TK_SEMI] }, // 24
    Prod { lhs: VARDECL, rhs: &[nt(TYPE), TK_IDENT, nt(VARDECL_T)] }, // 25
    Prod { lhs: VARDECL_T, rhs: &[TK_LBRACK, TK_INT_CONST, TK_RBRACK, nt(VARDECL_T)] }, // 26
    Prod { lhs: VARDECL_T, rhs: &[] }, // 27
    Prod { lhs: ATRIBSTAT, rhs: &[nt(LVALUE), TK_ASSIGN, nt(ATRIBSTAT_RHS)] }, // 28
    Prod { lhs: ATRIBSTAT_RHS, rhs: &[nt(ALLOCEXPRESSION)] }, // 29
    Prod { lhs: ATRIBSTAT_RHS, rhs: &[TK_IDENT, nt(ATRIB_IDENT_T)] }, // 30
    Prod { lhs: ATRIBSTAT_RHS, rhs: &[nt(EXPRESSION_NOID)] }, // 31
    Prod { lhs: ATRIB_IDENT_T, rhs: &[TK_LPAREN, nt(PARAMLISTCALL), TK_RPAREN] }, // 32
    Prod { lhs: ATRIB_IDENT_T, rhs: &[nt(LVALUE_T), nt(EXPR_AFTER_LVALUE)] }, // 33
    Prod { lhs: EXPR_AFTER_LVALUE, rhs: &[nt(TERM_T), nt(NUMEXPRESSION_T), nt(EXPRESSION_T)] }, // 34
    Prod { lhs: EXPRESSION_NOID, rhs: &[nt(UNARYEXPR_NOID), nt(TERM_T), nt(NUMEXPRESSION_T), nt(EXPRESSION_T)] }, // 35
    Prod { lhs: UNARYEXPR_NOID, rhs: &[TK_PLUS, nt(FACTOR_NOID)] }, // 36
    Prod { lhs: UNARYEXPR_NOID, rhs: &[TK_MINUS, nt(FACTOR_NOID)] }, // 37
    Prod { lhs: UNARYEXPR_NOID, rhs: &[nt(FACTOR_NOID)] }, // 38
    Prod { lhs: FACTOR_NOID, rhs: &[TK_INT_CONST] }, // 39
    Prod { lhs: FACTOR_NOID, rhs: &[TK_FLOAT_CONST] }, // 40
    Prod { lhs: FACTOR_NOID, rhs: &[TK_STRING_CONST] }, // 41
    Prod { lhs: FACTOR_NOID, rhs: &[TK_NULL] }, // 42
    Prod { lhs: FACTOR_NOID, rhs: &[TK_LPAREN, nt(NUMEXPRESSION), TK_RPAREN] }, // 43
    Prod { lhs: PARAMLISTCALL, rhs: &[TK_IDENT, nt(PARAMLISTCALL_T)] }, // 44
    Prod { lhs: PARAMLISTCALL, rhs: &[] }, // 45
    Prod { lhs: PARAMLISTCALL_T, rhs: &[TK_COMMA, nt(PARAMLISTCALL)] }, // 46
    Prod { lhs: PARAMLISTCALL_T, rhs: &[] }, // 47
    Prod { lhs: PRINTSTAT, rhs: &[TK_PRINT, nt(EXPRESSION)] }, // 48
    Prod { lhs: READSTAT, rhs: &[TK_READ, nt(LVALUE)] }, // 49
    Prod { lhs: RETURNSTAT, rhs: &[TK_RETURN] }, // 50
    Prod { lhs: IFSTAT, rhs: &[TK_IF, TK_LPAREN, nt(EXPRESSION), TK_RPAREN, nt(STATEMENT), nt(IFSTAT_T)] }, // 51
    Prod { lhs: IFSTAT_T, rhs: &[TK_ELSE, nt(STATEMENT)] }, // 52
    Prod { lhs: IFSTAT_T, rhs: &[] }, // 53
    Prod { lhs: FORSTAT, rhs: &[TK_FOR, TK_LPAREN, nt(ATRIBSTAT), TK_SEMI, nt(EXPRESSION), TK_SEMI, nt(ATRIBSTAT), TK_RPAREN, nt(STATEMENT)] }, // 54
    Prod { lhs: STATELIST, rhs: &[nt(STATEMENT), nt(STATELIST_T)] }, // 55
    Prod { lhs: STATELIST_T, rhs: &[nt(STATELIST)] }, // 56
    Prod { lhs: STATELIST_T, rhs: &[] }, // 57
    Prod { lhs: ALLOCEXPRESSION, rhs: &[TK_NEW, nt(TYPE), TK_LBRACK, nt(NUMEXPRESSION), TK_RBRACK, nt(ALLOC_T)] }, // 58
    Prod { lhs: ALLOC_T, rhs: &[TK_LBRACK, nt(NUMEXPRESSION), TK_RBRACK, nt(ALLOC_T)] }, // 59
    Prod { lhs: ALLOC_T, rhs: &[] }, // 60
    Prod { lhs: EXPRESSION, rhs: &[nt(NUMEXPRESSION), nt(EXPRESSION_T)] }, // 61
    Prod { lhs: EXPRESSION_T, rhs: &[nt(RELOP), nt(NUMEXPRESSION)] }, // 62
    Prod { lhs: EXPRESSION_T, rhs: &[] }, // 63
    Prod { lhs: RELOP, rhs: &[TK_LT] }, // 64
    Prod { lhs: RELOP, rhs: &[TK_GT] }, // 65
    Prod { lhs: RELOP, rhs: &[TK_LE] }, // 66
    Prod { lhs: RELOP, rhs: &[TK_GE] }, // 67
    Prod { lhs: RELOP, rhs: &[TK_EQ] }, // 68
    Prod { lhs: RELOP, rhs: &[TK_NE] }, // 69
    Prod { lhs: NUMEXPRESSION, rhs: &[nt(TERM), nt(NUMEXPRESSION_T)] }, // 70
    Prod { lhs: NUMEXPRESSION_T, rhs: &[TK_PLUS, nt(TERM), nt(NUMEXPRESSION_T)] }, // 71
    Prod { lhs: NUMEXPRESSION_T, rhs: &[TK_MINUS, nt(TERM), nt(NUMEXPRESSION_T)] }, // 72
    Prod { lhs: NUMEXPRESSION_T, rhs: &[] }, // 73
    Prod { lhs: TERM, rhs: &[nt(UNARYEXPR), nt(TERM_T)] }, // 74
    Prod { lhs: TERM_T, rhs: &[TK_STAR, nt(UNARYEXPR), nt(TERM_T)] }, // 75
    Prod { lhs: TERM_T, rhs: &[TK_SLASH, nt(UNARYEXPR), nt(TERM_T)] }, // 76
    Prod { lhs: TERM_T, rhs: &[TK_PERCENT, nt(UNARYEXPR), nt(TERM_T)] }, // 77
    Prod { lhs: TERM_T, rhs: &[] }, // 78
    Prod { lhs: UNARYEXPR, rhs: &[TK_PLUS, nt(FACTOR)] }, // 79
    Prod { lhs: UNARYEXPR, rhs: &[TK_MINUS, nt(FACTOR)] }, // 80
    Prod { lhs: UNARYEXPR, rhs: &[nt(FACTOR)] }, // 81
    Prod { lhs: FACTOR, rhs: &[TK_INT_CONST] }, // 82
    Prod { lhs: FACTOR, rhs: &[TK_FLOAT_CONST] }, // 83
    Prod { lhs: FACTOR, rhs: &[TK_STRING_CONST] }, // 84
    Prod { lhs: FACTOR, rhs: &[TK_NULL] }, // 85
    Prod { lhs: FACTOR, rhs: &[nt(LVALUE)] }, // 86
    Prod { lhs: FACTOR, rhs: &[TK_LPAREN, nt(NUMEXPRESSION), TK_RPAREN] }, // 87
    Prod { lhs: LVALUE, rhs: &[TK_IDENT, nt(LVALUE_T)] }, // 88
    Prod { lhs: LVALUE_T, rhs: &[TK_LBRACK, nt(NUMEXPRESSION), TK_RBRACK, nt(LVALUE_T)] }, // 89
    Prod { lhs: LVALUE_T, rhs: &[] }, // 90
];

/// A tabela de reconhecimento LL(1): M[nao-terminal][terminal] = numero da
/// producao (0 = celula vazia = erro sintatico).
pub struct Table {
    pub m: [[u8; NUM_TERM]; NUM_NT],
}

#[inline]
fn nt_idx(sym: u16) -> usize {
    (sym - NT_BASE) as usize
}

/// FIRST de uma sequencia rhs: devolve (conjunto de terminais, sequencia anulavel?).
fn first_of_seq(rhs: &[u16], first: &[u128; NUM_NT], nullable: &[bool; NUM_NT]) -> (u128, bool) {
    let mut set = 0u128;
    for &s in rhs {
        if is_nt(s) {
            let i = nt_idx(s);
            set |= first[i];
            if !nullable[i] {
                return (set, false);
            }
        } else {
            set |= 1u128 << s;
            return (set, false);
        }
    }
    (set, true) // todos os simbolos sao anulaveis (ou rhs vazio)
}

/// Constroi a tabela LL(1) UMA UNICA VEZ (NULLABLE, FIRST, FOLLOW e, entao, M).
pub fn build_table() -> Table {
    let mut nullable = [false; NUM_NT];
    let mut first = [0u128; NUM_NT];
    let mut follow = [0u128; NUM_NT];

    // --- NULLABLE (ponto fixo) ---
    loop {
        let mut changed = false;
        for p in 1..=90 {
            let prod = &PRODS[p];
            let a = prod.lhs as usize;
            if nullable[a] {
                continue;
            }
            let mut all_null = true;
            for &s in prod.rhs {
                if is_nt(s) && nullable[nt_idx(s)] {
                    continue;
                }
                all_null = false;
                break;
            }
            if all_null {
                nullable[a] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    // --- FIRST (ponto fixo) ---
    loop {
        let mut changed = false;
        for p in 1..=90 {
            let prod = &PRODS[p];
            let a = prod.lhs as usize;
            let (set, _) = first_of_seq(prod.rhs, &first, &nullable);
            let before = first[a];
            first[a] |= set;
            if first[a] != before {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    // --- FOLLOW (ponto fixo); FOLLOW(PROGRAM) contem $ ---
    follow[PROGRAM as usize] |= 1u128 << TK_EOF;
    loop {
        let mut changed = false;
        for p in 1..=90 {
            let prod = &PRODS[p];
            let a = prod.lhs as usize;
            let rhs = prod.rhs;
            for i in 0..rhs.len() {
                if !is_nt(rhs[i]) {
                    continue;
                }
                let bi = nt_idx(rhs[i]);
                let before = follow[bi];
                let (tail_first, tail_nullable) = first_of_seq(&rhs[i + 1..], &first, &nullable);
                follow[bi] |= tail_first;
                if tail_nullable {
                    follow[bi] |= follow[a];
                }
                if follow[bi] != before {
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // --- Construcao de M ---
    let mut m = [[0u8; NUM_TERM]; NUM_NT];

    // Passo 1: entradas derivadas de FIRST (nao-vazio).
    for p in 1..=90 {
        let prod = &PRODS[p];
        let a = prod.lhs as usize;
        let (fset, _) = first_of_seq(prod.rhs, &first, &nullable);
        for t in 0..NUM_TERM {
            if (fset >> t) & 1 == 1 && m[a][t] == 0 {
                m[a][t] = p as u8;
            }
        }
    }
    // Passo 2: entradas derivadas de FOLLOW (producoes anulaveis), apenas em
    // celulas vazias. Isso resolve o "dangling else" preferindo `else STATEMENT`.
    for p in 1..=90 {
        let prod = &PRODS[p];
        let a = prod.lhs as usize;
        let (_, rhs_nullable) = first_of_seq(prod.rhs, &first, &nullable);
        if rhs_nullable {
            for t in 0..NUM_TERM {
                if (follow[a] >> t) & 1 == 1 && m[a][t] == 0 {
                    m[a][t] = p as u8;
                }
            }
        }
    }

    Table { m }
}
