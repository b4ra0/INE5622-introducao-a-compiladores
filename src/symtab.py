"""Tabela de simbolos: uma entrada por identificador distinto, contendo a lista
de ocorrencias (linha, coluna). Tambem faz "interning": o fluxo de tokens guarda
um id inteiro em vez de copiar o lexema. (Equivale a src/symtab.rs.)"""


class SymTab:
    __slots__ = ("map", "names", "occ")

    def __init__(self):
        self.map = {}    # lexema (bytes) -> id
        self.names = []  # id -> lexema (bytes)
        self.occ = []    # id -> lista de (linha, coluna), na ordem de ocorrencia

    def intern(self, lexeme, line, col):
        """Insere/recupera o identificador e registra a ocorrencia em (line, col).
        Devolve o id estavel do simbolo."""
        sid = self.map.get(lexeme)
        if sid is not None:
            self.occ[sid].append((line, col))
            return sid
        sid = len(self.names)
        self.names.append(lexeme)
        self.occ.append([(line, col)])
        self.map[lexeme] = sid
        return sid
