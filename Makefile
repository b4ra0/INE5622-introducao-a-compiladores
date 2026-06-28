# Makefile - Analisador Lexico e Sintatico LCC-2026-1 (INE5622)
# Requer Rust (rustc/cargo 1.88.0).
#
#   make            -> compila o binario otimizado (release)
#   make run FILE=caminho/arquivo.lcc   -> compila (se necessario) e executa
#   make clean      -> remove artefatos de compilacao
#
# O binario tambem pode ser chamado diretamente:  ./target/release/lcc-analyzer arquivo.lcc

BIN = target/release/lcc-analyzer

all: build

build:
	cargo build --release

run: build
	./$(BIN) $(FILE)

clean:
	cargo clean

.PHONY: all build run clean
