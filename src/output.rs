//! Geracao da saida: lista de tokens, tabela de simbolos e mensagens de erro.
//! Tudo e escrito em um unico buffer (String) e impresso de uma so vez em `main`,
//! evitando I/O no laco quente (importante para o quesito de desempenho T3).

use std::fmt::Write as _;

use crate::grammar::{is_nt, sym_name};
use crate::parser::ParseError;
use crate::symtab::SymTab;
use crate::token::*;

/// Texto a exibir para um simbolo na forma sentencial ($ para o fim de entrada).
fn sym_disp(sym: u16) -> &'static str {
    if !is_nt(sym) && sym == TK_EOF {
        "$"
    } else {
        sym_name(sym)
    }
}

/// Escreve a lista de tokens na ordem de ocorrencia.
pub fn render_tokens(out: &mut String, tokens: &[Token], src: &[u8]) {
    out.push_str("=== TOKENS ===\n");
    for t in tokens {
        if t.code == TK_EOF {
            continue;
        }
        match t.code {
            TK_IDENT => {
                let lex = std::str::from_utf8(
                    &src[t.start as usize..t.start as usize + t.len as usize],
                )
                .unwrap_or("?");
                // Inclui o id da tabela de simbolos (interning) para o token ident.
                let _ = writeln!(
                    out,
                    "{:<16} {:<20} (linha {}, coluna {})  [simbolo #{}]",
                    "ident", lex, t.line, t.col, t.sym
                );
            }
            TK_INT_CONST | TK_FLOAT_CONST | TK_STRING_CONST => {
                let lex = std::str::from_utf8(
                    &src[t.start as usize..t.start as usize + t.len as usize],
                )
                .unwrap_or("?");
                let _ = writeln!(
                    out,
                    "{:<16} {:<20} (linha {}, coluna {})",
                    token_name(t.code),
                    lex,
                    t.line,
                    t.col
                );
            }
            _ => {
                let _ = writeln!(
                    out,
                    "{:<16} {:<20} (linha {}, coluna {})",
                    token_name(t.code),
                    "",
                    t.line,
                    t.col
                );
            }
        }
    }
}

/// Escreve a tabela de simbolos: cada identificador e suas ocorrencias (linha,coluna).
pub fn render_symtab(out: &mut String, sym: &SymTab) {
    out.push_str("\n=== TABELA DE SIMBOLOS ===\n");
    for (id, name) in sym.names.iter().enumerate() {
        let nm = std::str::from_utf8(name).unwrap_or("?");
        let _ = write!(out, "{:<20} ocorrencias: ", nm);
        for (k, (l, c)) in sym.occ[id].iter().enumerate() {
            if k > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "({},{})", l, c);
        }
        out.push('\n');
    }
}

/// Formata um erro sintatico no formato exigido pelo enunciado.
pub fn format_parse_error(e: &ParseError) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "Erro sintatico: linha {}, coluna {}", e.line, e.col);
    let _ = writeln!(s, "  token da entrada: {}", token_name(e.token_code));
    if e.expected != u16::MAX {
        let _ = writeln!(s, "  esperado: {}", sym_disp(e.expected));
    }
    // Nao-terminal mais a esquerda de alpha = nao-terminal mais ao topo da pilha.
    if let Some(&leftmost) = e.stack.iter().rev().find(|&&sym| is_nt(sym)) {
        let _ = writeln!(s, "  nao-terminal mais a esquerda: {}", sym_name(leftmost));
    }
    // Forma sentencial alpha = pilha do topo para o fundo.
    s.push_str("  forma sentencial: ");
    let parts: Vec<&str> = e.stack.iter().rev().map(|&sym| sym_disp(sym)).collect();
    s.push_str(&parts.join(" "));
    s.push('\n');
    s
}
