//! =====================================================================
//! Analisador Lexico e Sintatico da linguagem LCC-2026-1.
//! INE5622 - Introducao a Compiladores.
//!
//! Integrantes do grupo:
//!   - Lucas Barao
//!   - Mateus Silva Teixeira
//!
//! Linguagem de implementacao: Rust (rustc 1.88.0).
//!
//! Modificacoes na gramatica (permitidas pelo enunciado, aqui documentadas):
//!   1. Fatoracao a esquerda do lado direito de ATRIBSTAT: apos "=", tanto
//!      EXPRESSION (que pode comecar com ident) quanto FUNCCALL (ident "(")
//!      comecam com ident. Resolvido fatorando o ident e decidindo pelo proximo
//!      token: "(" => chamada de funcao; caso contrario => LVALUE dentro de
//!      expressao. Foram criados os nao-terminais auxiliares ATRIBSTAT_RHS,
//!      ATRIB_IDENT_T, EXPR_AFTER_LVALUE, EXPRESSION_NOID, UNARYEXPR_NOID e
//!      FACTOR_NOID (ver src/grammar.rs).
//!   2. Conflito "dangling else" (inerente a linguagem) resolvido associando o
//!      "else" ao "if" mais proximo (regra padrao).
//!
//! Uso:  lcc-analyzer <caminho-do-arquivo.lcc>
//!
//! Pipeline:  arquivo -> (leitura unica) -> lexer -> tokens
//!                    -> parser LL(1) dirigido por tabela -> sucesso/erro.
//! Toda a saida e acumulada em um buffer e impressa de uma so vez no final.
//! =====================================================================

mod grammar;
mod lexer;
mod output;
mod parser;
mod symtab;
mod token;

use std::io::Write;
use std::process::exit;

fn main() {
    // --- Argumento: caminho do arquivo .lcc ---
    let path = match std::env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("uso: lcc-analyzer <arquivo.lcc>");
            exit(2);
        }
    };

    // --- Leitura de todo o arquivo em uma unica chamada ---
    let mut src = match std::fs::read(&path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("erro ao abrir '{}': {}", path, e);
            exit(1);
        }
    };
    src.push(0); // byte sentinela para o lexer

    let mut out = String::with_capacity(src.len() * 3 + 256);
    let mut sym = symtab::SymTab::new();

    match lexer::tokenize(&src, &mut sym) {
        // Caso haja erro lexico: imprime apenas a mensagem (linha e coluna).
        Err(e) => {
            out.push_str(&format!(
                "Erro lexico: linha {}, coluna {} ({})\n",
                e.line, e.col, e.msg
            ));
        }
        // Sem erro lexico: lista de tokens + tabela de simbolos, depois o parser.
        Ok(tokens) => {
            output::render_tokens(&mut out, &tokens, &src);
            output::render_symtab(&mut out, &sym);

            let table = grammar::build_table(); // tabela LL(1) construida uma unica vez
            out.push_str("\n=== ANALISE SINTATICA ===\n");
            match parser::parse(&tokens, &table) {
                Ok(()) => {
                    out.push_str("Entrada reconhecida com sucesso (pertence a LCC-2026-1).\n");
                }
                Err(e) => {
                    out.push_str(&output::format_parse_error(&e));
                }
            }
        }
    }

    // --- Escrita unica da saida ---
    let stdout = std::io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(out.as_bytes());
}
