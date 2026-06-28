//! Analisador lexico (AL): um scanner que le o fonte byte a byte, implementado
//! como um diagrama de transicoes (automato finito). Rastreia linha/coluna,
//! constroi a tabela de simbolos e reporta o primeiro erro lexico encontrado.
//!
//! O buffer fonte recebido DEVE terminar com um byte sentinela 0 (anexado em
//! `main`), o que elimina verificacoes de limite no laco quente.

use crate::symtab::SymTab;
use crate::token::*;

/// Erro lexico: posicao (1-based) e uma mensagem curta.
pub struct LexError {
    pub line: u32,
    pub col: u32,
    pub msg: &'static str,
}

struct Lexer<'a> {
    src: &'a [u8],
    pos: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    #[inline]
    fn peek(&self) -> u8 {
        self.src[self.pos]
    }
    #[inline]
    fn peek2(&self) -> u8 {
        self.src[self.pos + 1]
    }
    /// Consome o byte atual, atualizando linha/coluna.
    #[inline]
    fn advance(&mut self) -> u8 {
        let b = self.src[self.pos];
        self.pos += 1;
        if b == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        b
    }
}

#[inline]
fn is_ident_start(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphabetic()
}
#[inline]
fn is_ident_part(b: u8) -> bool {
    b == b'_' || b.is_ascii_alphanumeric()
}

/// Mapeia um lexema de identificador para o codigo de palavra reservada, ou
/// `None` se for um identificador comum. (13 palavras: switch direto, sem hash.)
fn keyword_code(lex: &[u8]) -> Option<u16> {
    match lex {
        b"def" => Some(TK_DEF),
        b"int" => Some(TK_INT),
        b"float" => Some(TK_FLOAT),
        b"string" => Some(TK_STRING),
        b"break" => Some(TK_BREAK),
        b"print" => Some(TK_PRINT),
        b"read" => Some(TK_READ),
        b"return" => Some(TK_RETURN),
        b"if" => Some(TK_IF),
        b"else" => Some(TK_ELSE),
        b"for" => Some(TK_FOR),
        b"new" => Some(TK_NEW),
        b"null" => Some(TK_NULL),
        _ => None,
    }
}

/// Analisa todo o buffer fonte (que termina em um sentinela 0) e devolve a lista
/// de tokens (em ordem) ou o primeiro erro lexico.
pub fn tokenize(src: &[u8], sym: &mut SymTab) -> Result<Vec<Token>, LexError> {
    let mut lx = Lexer { src, pos: 0, line: 1, col: 1 };
    // Heuristica: ~1 token a cada 4 bytes de fonte.
    let mut out: Vec<Token> = Vec::with_capacity(src.len() / 4 + 16);
    let end = src.len() - 1; // indice do sentinela

    'scan: loop {
        // --- Estado S0: pular espacos em branco e comentarios ---
        loop {
            let c = lx.peek();
            if c == b' ' || c == b'\t' || c == b'\r' || c == b'\n' {
                lx.advance();
            } else if c == b'/' && lx.pos < end && lx.peek2() == b'/' {
                // comentario de linha: pula ate o fim da linha
                lx.advance();
                lx.advance();
                while lx.pos < end && lx.peek() != b'\n' {
                    lx.advance();
                }
            } else if c == b'/' && lx.pos < end && lx.peek2() == b'*' {
                // comentario de bloco: pula ate "*/"
                let (sl, sc) = (lx.line, lx.col);
                lx.advance();
                lx.advance();
                loop {
                    if lx.pos >= end {
                        return Err(LexError { line: sl, col: sc, msg: "comentario de bloco nao terminado" });
                    }
                    if lx.peek() == b'*' && lx.pos < end && lx.peek2() == b'/' {
                        lx.advance();
                        lx.advance();
                        break;
                    }
                    lx.advance();
                }
            } else {
                break;
            }
        }

        let sline = lx.line;
        let scol = lx.col;
        let sstart = lx.pos as u32;
        let c = lx.peek();

        // --- Fim de arquivo ---
        if lx.pos >= end {
            out.push(Token { code: TK_EOF, line: sline, col: scol, sym: 0, start: sstart, len: 0 });
            break 'scan;
        }

        // --- Identificadores / palavras reservadas:  [A-Za-z_][A-Za-z0-9_]* ---
        if is_ident_start(c) {
            while is_ident_part(lx.peek()) {
                lx.advance();
            }
            let lex = &src[sstart as usize..lx.pos];
            let len = lex.len() as u32;
            if let Some(kw) = keyword_code(lex) {
                out.push(Token { code: kw, line: sline, col: scol, sym: 0, start: sstart, len });
            } else {
                let id = sym.intern(lex, sline, scol);
                out.push(Token { code: TK_IDENT, line: sline, col: scol, sym: id, start: sstart, len });
            }
            continue 'scan;
        }

        // --- Numeros:  int = [0-9]+ ;  float = [0-9]+ '.' [0-9]+ ---
        if c.is_ascii_digit() {
            while lx.peek().is_ascii_digit() {
                lx.advance();
            }
            let mut is_float = false;
            if lx.peek() == b'.' {
                is_float = true;
                lx.advance(); // consome '.'
                if !lx.peek().is_ascii_digit() {
                    return Err(LexError { line: lx.line, col: lx.col, msg: "numero mal formado (digito esperado apos '.')" });
                }
                while lx.peek().is_ascii_digit() {
                    lx.advance();
                }
            }
            // Sufixo invalido colado ao numero (ex.: 12ab, 1.2.3, 1.2x)
            let nxt = lx.peek();
            if is_ident_start(nxt) || nxt == b'.' {
                return Err(LexError { line: lx.line, col: lx.col, msg: "numero mal formado" });
            }
            let code = if is_float { TK_FLOAT_CONST } else { TK_INT_CONST };
            out.push(Token { code, line: sline, col: scol, sym: 0, start: sstart, len: lx.pos as u32 - sstart });
            continue 'scan;
        }

        // --- Constante string:  "..."  (sem escapes; nova linha/EOF dentro = erro) ---
        if c == b'"' {
            lx.advance(); // aspas de abertura
            loop {
                let d = lx.peek();
                if d == b'"' {
                    lx.advance();
                    break;
                }
                if lx.pos >= end || d == b'\n' {
                    return Err(LexError { line: sline, col: scol, msg: "string nao terminada" });
                }
                lx.advance();
            }
            out.push(Token { code: TK_STRING_CONST, line: sline, col: scol, sym: 0, start: sstart, len: lx.pos as u32 - sstart });
            continue 'scan;
        }

        // --- Operadores e pontuacao (munch maximo nos de 2 caracteres) ---
        let code = match c {
            b'(' => { lx.advance(); TK_LPAREN }
            b')' => { lx.advance(); TK_RPAREN }
            b'{' => { lx.advance(); TK_LBRACE }
            b'}' => { lx.advance(); TK_RBRACE }
            b'[' => { lx.advance(); TK_LBRACK }
            b']' => { lx.advance(); TK_RBRACK }
            b';' => { lx.advance(); TK_SEMI }
            b',' => { lx.advance(); TK_COMMA }
            b'+' => { lx.advance(); TK_PLUS }
            b'-' => { lx.advance(); TK_MINUS }
            b'*' => { lx.advance(); TK_STAR }
            b'%' => { lx.advance(); TK_PERCENT }
            b'/' => { lx.advance(); TK_SLASH } // '//' e '/*' ja tratados acima
            b'<' => { lx.advance(); if lx.peek() == b'=' { lx.advance(); TK_LE } else { TK_LT } }
            b'>' => { lx.advance(); if lx.peek() == b'=' { lx.advance(); TK_GE } else { TK_GT } }
            b'=' => { lx.advance(); if lx.peek() == b'=' { lx.advance(); TK_EQ } else { TK_ASSIGN } }
            b'!' => {
                lx.advance();
                if lx.peek() == b'=' {
                    lx.advance();
                    TK_NE
                } else {
                    return Err(LexError { line: sline, col: scol, msg: "caractere invalido '!' (apenas '!=' e valido)" });
                }
            }
            _ => {
                return Err(LexError { line: sline, col: scol, msg: "caractere invalido" });
            }
        };
        out.push(Token { code, line: sline, col: scol, sym: 0, start: sstart, len: lx.pos as u32 - sstart });
    }

    Ok(out)
}
