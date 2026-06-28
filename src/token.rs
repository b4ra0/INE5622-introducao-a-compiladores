//! Definicao dos tokens — contrato compartilhado entre o analisador lexico (AL)
//! e o analisador sintatico (AS).

/// Um token lexico.
/// - `code`  : uma das constantes `TK_*` abaixo (categoria do token).
/// - `line`/`col` : posicao (1-based) do primeiro caractere do lexema.
/// - `sym`   : id na tabela de simbolos (apenas para identificadores).
/// - `start`/`len` : intervalo de bytes do lexema no buffer fonte
///                   (usado para imprimir constantes e identificadores).
#[derive(Clone, Copy)]
pub struct Token {
    pub code: u16,
    pub line: u32,
    pub col: u32,
    pub sym: u32,
    pub start: u32,
    pub len: u32,
}

// --- Codigos de token (categorias inteiras; faixas agrupadas) ---
pub const TK_EOF: u16 = 0; // tambem o marcador de fim de entrada `$`

// Terminais nao-triviais
pub const TK_IDENT: u16 = 10;
pub const TK_INT_CONST: u16 = 11;
pub const TK_FLOAT_CONST: u16 = 12;
pub const TK_STRING_CONST: u16 = 13;

// Palavras reservadas
pub const TK_DEF: u16 = 20;
pub const TK_INT: u16 = 21;
pub const TK_FLOAT: u16 = 22;
pub const TK_STRING: u16 = 23;
pub const TK_BREAK: u16 = 24;
pub const TK_PRINT: u16 = 25;
pub const TK_READ: u16 = 26;
pub const TK_RETURN: u16 = 27;
pub const TK_IF: u16 = 28;
pub const TK_ELSE: u16 = 29;
pub const TK_FOR: u16 = 30;
pub const TK_NEW: u16 = 31;
pub const TK_NULL: u16 = 32;

// Pontuacao
pub const TK_LPAREN: u16 = 40;
pub const TK_RPAREN: u16 = 41;
pub const TK_LBRACE: u16 = 42;
pub const TK_RBRACE: u16 = 43;
pub const TK_LBRACK: u16 = 44;
pub const TK_RBRACK: u16 = 45;
pub const TK_SEMI: u16 = 46;
pub const TK_COMMA: u16 = 47;

// Comparacao / atribuicao
pub const TK_ASSIGN: u16 = 50;
pub const TK_LT: u16 = 51;
pub const TK_GT: u16 = 52;
pub const TK_LE: u16 = 53;
pub const TK_GE: u16 = 54;
pub const TK_EQ: u16 = 55;
pub const TK_NE: u16 = 56;

// Aritmeticos
pub const TK_PLUS: u16 = 60;
pub const TK_MINUS: u16 = 61;
pub const TK_STAR: u16 = 62;
pub const TK_SLASH: u16 = 63;
pub const TK_PERCENT: u16 = 64;

/// Numero de colunas (terminais) da tabela LL(1): maior codigo + 1.
pub const NUM_TERM: usize = 65;

/// Nome legivel de um terminal (lista de tokens e mensagens de erro).
pub fn token_name(code: u16) -> &'static str {
    match code {
        TK_EOF => "$",
        TK_IDENT => "ident",
        TK_INT_CONST => "int_constant",
        TK_FLOAT_CONST => "float_constant",
        TK_STRING_CONST => "string_constant",
        TK_DEF => "def",
        TK_INT => "int",
        TK_FLOAT => "float",
        TK_STRING => "string",
        TK_BREAK => "break",
        TK_PRINT => "print",
        TK_READ => "read",
        TK_RETURN => "return",
        TK_IF => "if",
        TK_ELSE => "else",
        TK_FOR => "for",
        TK_NEW => "new",
        TK_NULL => "null",
        TK_LPAREN => "(",
        TK_RPAREN => ")",
        TK_LBRACE => "{",
        TK_RBRACE => "}",
        TK_LBRACK => "[",
        TK_RBRACK => "]",
        TK_SEMI => ";",
        TK_COMMA => ",",
        TK_ASSIGN => "=",
        TK_LT => "<",
        TK_GT => ">",
        TK_LE => "<=",
        TK_GE => ">=",
        TK_EQ => "==",
        TK_NE => "!=",
        TK_PLUS => "+",
        TK_MINUS => "-",
        TK_STAR => "*",
        TK_SLASH => "/",
        TK_PERCENT => "%",
        _ => "?",
    }
}
