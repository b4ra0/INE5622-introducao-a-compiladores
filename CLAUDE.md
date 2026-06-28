# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A lexical + syntactic analyzer for the language **LCC-2026-1** (an X++-derived C/Python-like language), written in **Rust** for the INE5622 compilers course (UFSC). It reads one `.lcc` source file and prints the token list + symbol table (or a lexical error), then whether the input is syntactically valid (or a syntactic error). Grading rewards correctness **and raw speed** (T3), so the design is performance-conscious. Full spec: `T1.pdf`. Target toolchain: **rustc 1.88.0**.

## Build / run / test

`cargo` is installed via rustup and is **not on the default PATH** — every shell must first run `. "$HOME/.cargo/env"`. The project has a rustup override to 1.88.0 (stored in rustup settings, *not* a project file, so the grader uses their own toolchain — do not add a `rust-toolchain.toml`).

```sh
. "$HOME/.cargo/env"          # required once per shell before any cargo/make
make                          # cargo build --release  (must stay warning-free; warnings cost grade)
make run FILE=samples/p1_busca.lcc
./target/release/lcc-analyzer <arquivo.lcc>   # how the grader invokes it: one path arg
```

There is no test framework. Validation is done by running the binary on inputs:
- `tests/exemplo_pdf.lcc` — the spec's example; must parse and report `SM` at lines 3,4,5.
- `samples/p{1,2,3}_*.lcc` — the three required ≥100-line programs; each must print "Entrada reconhecida com sucesso".
- For negative checks, craft a file with an illegal char / unterminated string / missing `;` and confirm the error line/column.

## Architecture

Pipeline (one module per stage, wired in `src/main.rs`):
`file → read whole into Vec<u8> (+ sentinel 0) → lexer → Vec<Token> + SymTab → LL(1) parser → success/error → single buffered write`.

- **`token.rs`** — the AL↔AS contract: integer token codes (`TK_*`) in grouped ranges (keywords 20–32, punctuation 40–47, etc.) and the `Token` struct. `NUM_TERM = 65` (max code + 1) is the terminal dimension of the parse table; codes have gaps, which is fine.
- **`lexer.rs`** — `tokenize()` is a hand-written DFA over bytes. State S0 skips whitespace/comments then dispatches on the first byte. Multi-char operators use maximal munch. The source buffer ends in a `0` sentinel so the inner loop needs no bounds checks. Stops at the first lexical error.
- **`symtab.rs`** — one entry per distinct identifier with its `(line,col)` occurrence list; also string-interns so tokens carry an integer id.
- **`grammar.rs`** — the heart. `PRODS` holds the **90 productions** of the transformed grammar (40 nonterminals) as data. `build_table()` computes NULLABLE/FIRST/FOLLOW (as `u128` bitsets) and fills `M[nonterminal][terminal] = production#` **once at startup** (we deliberately compute it rather than hardcode 248 cells; cost is microseconds).
- **`parser.rs`** — `parse()` is a table-driven predictive parser with an explicit stack initialized `[$, PROGRAM]`. Not recursive-descent.
- **`output.rs`** — renders tokens / symbol table / error message into a `String` buffer (in Portuguese, 1-based line/col).

### Key cross-cutting conventions (read before editing grammar/parser)

- **Unified symbol encoding:** a symbol on the parser stack / in `PRODS` RHS is a `u16`. If `< NT_BASE (128)` it's a **terminal** (its `TK_*` code); if `>= 128` it's a **nonterminal** (index = code − 128, built via the const fn `nt(i)`). `is_nt()` / `sym_name()` decode it. The parse table is indexed `M[nt_index][token_code]`.
- **Grammar transformations** (the graded theory; documented in the `src/main.rs` header and README): no left recursion; the only non-trivial left-factoring is `ATRIBSTAT`'s RHS (after `=`, both an expression and a function call start with `ident` → factor the `ident`, branch on whether the next token is `(`), introducing the `ATRIBSTAT_RHS / ATRIB_IDENT_T / EXPR_AFTER_LVALUE / EXPRESSION_NOID / UNARYEXPR_NOID / FACTOR_NOID` auxiliaries. The dangling-else conflict is resolved to "nearest if" by `build_table`'s pass 2 (FOLLOW entries only fill empty cells).
- **Language quirks the grammar enforces** (don't "fix" them in samples): `return;` takes no value; function-call arguments are **identifiers only** (`r = f(a, b);`); relational operators appear only at the top of an EXPRESSION, never inside parentheses; array declaration sizes are `int_constant`, but `new` allocation sizes are full NUMEXPRESSIONs.

### Performance constraints (T3) — keep these invariants

Inputs are small, so process startup + I/O dominate. Preserve: single `std::fs::read` of the whole file; **one** buffered `write_all` of all output at the very end; no `println!`/allocation/logging inside the lexer or parser loops; byte-level (ASCII) scanning; integer token codes. The release profile in `Cargo.toml` (`panic="abort"`, `strip`, `codegen-units=1`) is tuned for small/fast binaries — do not add `target-cpu=native` (illegal-instruction risk on the grader's CPU).

## Deliverables (hard requirements — a missing one can zero the grade)

`Makefile`, `README.md`, and three error-free `.lcc` programs of ≥100 lines each (in `samples/`) must all be present and the Makefile must build cleanly. The README and `src/main.rs` header must list all group members and document any grammar modifications.
