//! Analisador sintatico (AS): parser preditivo LL(1) dirigido por tabela.
//! Usa uma pilha explicita e a tabela de reconhecimento construida uma unica vez
//! em `grammar::build_table`. NAO e recursivo-descendente: o reconhecimento da
//! pertinencia e feito exclusivamente pela tabela + pilha.

use crate::grammar::*;
use crate::token::*;

/// Erro sintatico, com os dados exigidos pelo enunciado:
/// a forma sentencial (pilha), o nao-terminal mais a esquerda e o token da entrada.
pub struct ParseError {
    pub line: u32,
    pub col: u32,
    pub token_code: u16,
    /// Terminal esperado (caso de incompatibilidade de terminal); u16::MAX se o
    /// erro foi uma celula vazia da tabela.
    pub expected: u16,
    /// Forma sentencial restante = conteudo da pilha (do fundo ao topo).
    pub stack: Vec<u16>,
}

/// Reconhece a entrada `tokens` (terminada por TK_EOF) usando a tabela `table`.
/// Devolve Ok(()) se a entrada pertence a LCC-2026-1, ou um ParseError.
pub fn parse(tokens: &[Token], table: &Table) -> Result<(), ParseError> {
    // Pilha inicial: [ $, PROGRAM ]  (topo = PROGRAM)
    let mut stack: Vec<u16> = Vec::with_capacity(128);
    stack.push(TK_EOF); // $
    stack.push(nt(PROGRAM)); // simbolo inicial

    let mut ip = 0usize;
    loop {
        let x = *stack.last().unwrap();
        let tok = tokens[ip];
        let a = tok.code;

        if is_nt(x) {
            // Topo e nao-terminal: consulta a tabela.
            let p = table.m[(x - NT_BASE) as usize][a as usize];
            if p == 0 {
                return Err(ParseError {
                    line: tok.line,
                    col: tok.col,
                    token_code: a,
                    expected: u16::MAX,
                    stack: stack.clone(),
                });
            }
            stack.pop();
            // Empilha o lado direito da producao da direita para a esquerda
            // (nada para producoes-epsilon).
            for &s in PRODS[p as usize].rhs.iter().rev() {
                stack.push(s);
            }
        } else {
            // Topo e terminal: precisa casar com o token atual.
            if x == a {
                if x == TK_EOF {
                    return Ok(()); // $ casou com o fim da entrada -> ACEITA
                }
                stack.pop();
                ip += 1;
            } else {
                return Err(ParseError {
                    line: tok.line,
                    col: tok.col,
                    token_code: a,
                    expected: x,
                    stack: stack.clone(),
                });
            }
        }
    }
}
