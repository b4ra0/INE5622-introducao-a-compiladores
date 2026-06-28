//! Tabela de simbolos: uma entrada por identificador distinto, contendo a lista
//! de ocorrencias (linha, coluna). Funciona tambem como tabela de "interning":
//! o fluxo de tokens guarda um inteiro (id) em vez de copiar o lexema.

use std::collections::HashMap;

pub struct SymTab {
    /// lexema (bytes) -> id. A consulta usa &[u8] (sem alocar chave).
    map: HashMap<Vec<u8>, u32>,
    /// id -> lexema.
    pub names: Vec<Vec<u8>>,
    /// id -> ocorrencias (linha, coluna), na ordem em que aparecem.
    pub occ: Vec<Vec<(u32, u32)>>,
}

impl SymTab {
    pub fn new() -> Self {
        SymTab {
            map: HashMap::new(),
            names: Vec::new(),
            occ: Vec::new(),
        }
    }

    /// Insere/recupera `lexeme` (um identificador) e registra a ocorrencia em
    /// (line, col). Devolve o id estavel do simbolo.
    pub fn intern(&mut self, lexeme: &[u8], line: u32, col: u32) -> u32 {
        if let Some(&id) = self.map.get(lexeme) {
            self.occ[id as usize].push((line, col));
            return id;
        }
        let id = self.names.len() as u32;
        self.names.push(lexeme.to_vec());
        self.occ.push(vec![(line, col)]);
        self.map.insert(lexeme.to_vec(), id);
        id
    }
}
