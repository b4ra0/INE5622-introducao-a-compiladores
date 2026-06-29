# Makefile - Analisador Lexico e Sintatico LCC-2026-1 (INE5622) - versao Python
# Linguagem: Python 3 (compativel com a versao 3.11.2).
#
#   make build      -> checa a sintaxe de todos os modulos (py_compile)
#   make run FILE=samples/p1_busca.lcc   -> executa o analisador
#   make clean      -> remove os caches __pycache__
#
# Tambem pode ser executado diretamente:  python3 src/main.py arquivo.lcc

PYTHON = python3

all: build

build:
	$(PYTHON) -m py_compile src/*.py
	$(PYTHON) --version

run:
	$(PYTHON) src/main.py $(FILE)

clean:
	rm -rf src/__pycache__

.PHONY: all build run clean
