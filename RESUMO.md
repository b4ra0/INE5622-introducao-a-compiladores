# Relatório-Resumo do analisador léxico e sintático LCC-2026-1

**Disciplina:** INE5622 - Introdução a Compiladores  
**Trabalho:** analisador léxico e sintático para a linguagem LCC-2026-1  
**Integrantes:** Lucas Barão e Mateus Silva Teixeira  
**Linguagem de implementação:** Rust

## 1. Introdução

O objetivo deste trabalho foi implementar um analisador léxico e sintático para a
linguagem LCC-2026-1, conforme a especificação da disciplina de Introdução a
Compiladores. O programa recebe como entrada um arquivo fonte escrito nessa
linguagem e produz, como saída, a lista de tokens reconhecidos, a tabela de
símbolos e o resultado da análise sintática.

A implementação foi feita em Rust. A escolha da linguagem permitiu trabalhar com
uma estrutura de código modular, com bom controle sobre alocações, leitura de
bytes e estruturas de dados. Como o trabalho também considera desempenho, a
implementação evita processamento desnecessário no caminho principal: o arquivo é
lido uma única vez, o analisador léxico percorre o buffer diretamente e a saída é
acumulada antes de ser impressa.

O projeto foi dividido em módulos com responsabilidades bem definidas:

- `token.rs`: define os códigos de tokens e a estrutura usada para representar
  cada token.
- `lexer.rs`: implementa o analisador léxico.
- `symtab.rs`: implementa a tabela de símbolos.
- `grammar.rs`: representa a gramática e constrói a tabela LL(1).
- `parser.rs`: implementa o analisador sintático preditivo.
- `output.rs`: formata a lista de tokens, a tabela de símbolos e as mensagens de
  erro.
- `main.rs`: coordena a execução completa do programa.

De forma geral, o fluxo do programa pode ser resumido assim:

```text
arquivo .lcc
    -> leitura do arquivo em memória
    -> analisador léxico
    -> lista de tokens + tabela de símbolos
    -> analisador sintático LL(1)
    -> saída final
```

Essa organização ajuda a separar os conceitos vistos em aula. O analisador
léxico fica responsável por reconhecer lexemas e classificá-los em tokens. A
tabela de símbolos guarda informações sobre identificadores. O analisador
sintático verifica se a sequência de tokens pertence ou não à linguagem definida
pela gramática.

## 2. Representação dos tokens

O contrato entre o analisador léxico e o analisador sintático é a estrutura
`Token`. Cada token possui um código, a linha e coluna em que apareceu, um
identificador opcional na tabela de símbolos e a posição do lexema no buffer
original.

Trecho de `src/token.rs`:

```rust
#[derive(Clone, Copy)]
pub struct Token {
    pub code: u16,
    pub line: u32,
    pub col: u32,
    pub sym: u32,
    pub start: u32,
    pub len: u32,
}
```

O campo `code` representa a categoria do token. Por exemplo, identificadores,
constantes inteiras, palavras reservadas, operadores e pontuações possuem códigos
inteiros diferentes. O uso de números inteiros simplifica a implementação da
tabela sintática, pois cada código pode ser usado diretamente como índice.

Alguns exemplos de códigos definidos no projeto:

```rust
pub const TK_EOF: u16 = 0;

pub const TK_IDENT: u16 = 10;
pub const TK_INT_CONST: u16 = 11;
pub const TK_FLOAT_CONST: u16 = 12;
pub const TK_STRING_CONST: u16 = 13;

pub const TK_DEF: u16 = 20;
pub const TK_INT: u16 = 21;
pub const TK_FLOAT: u16 = 22;
pub const TK_STRING: u16 = 23;

pub const TK_ASSIGN: u16 = 50;
pub const TK_LT: u16 = 51;
pub const TK_GT: u16 = 52;
pub const TK_LE: u16 = 53;
pub const TK_GE: u16 = 54;
pub const TK_EQ: u16 = 55;
pub const TK_NE: u16 = 56;
```

Essa separação também facilita a impressão da saída e a criação de mensagens de
erro. O arquivo `token.rs` possui uma função que converte cada código para um
nome legível, como `ident`, `int_constant`, `if`, `return`, `+`, `==` ou `$`.

## 3. Analisador léxico

O analisador léxico foi implementado manualmente, como um scanner baseado em um
autômato finito. Ele percorre o arquivo byte a byte, classifica os lexemas e
gera a lista de tokens. Também registra linha e coluna de cada token, o que é
importante para mensagens de erro.

No início da execução, o arquivo é lido inteiro para um vetor de bytes. Em
seguida, é acrescentado um byte sentinela `0` no final. Esse sentinela permite
que o analisador consulte o byte atual sem precisar verificar o fim do vetor a
todo momento.

Trecho de `src/main.rs`:

```rust
let mut src = match std::fs::read(&path) {
    Ok(d) => d,
    Err(e) => {
        eprintln!("erro ao abrir '{}': {}", path, e);
        exit(1);
    }
};
src.push(0);
```

O módulo `lexer.rs` mantém a posição atual no buffer, além da linha e da coluna.
A função `advance` consome o byte atual e atualiza esses contadores:

```rust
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
```

O primeiro trabalho do scanner é ignorar espaços em branco e comentários. A
linguagem aceita comentários de linha, iniciados por `//`, e comentários de
bloco, delimitados por `/*` e `*/`. Caso um comentário de bloco não seja fechado,
o analisador retorna erro léxico.

Um dos casos mais importantes é o reconhecimento de identificadores e palavras
reservadas. Um identificador começa por letra ou `_`, e pode continuar com
letras, dígitos ou `_`. Depois de ler o lexema, o analisador verifica se ele é
uma palavra reservada, como `def`, `int`, `if`, `else`, `for`, `return` ou
`new`. Se não for palavra reservada, ele é registrado na tabela de símbolos.

Trecho de `src/lexer.rs`:

```rust
if is_ident_start(c) {
    while is_ident_part(lx.peek()) {
        lx.advance();
    }
    let lex = &src[sstart as usize..lx.pos];
    let len = lex.len() as u32;
    if let Some(kw) = keyword_code(lex) {
        out.push(Token {
            code: kw,
            line: sline,
            col: scol,
            sym: 0,
            start: sstart,
            len,
        });
    } else {
        let id = sym.intern(lex, sline, scol);
        out.push(Token {
            code: TK_IDENT,
            line: sline,
            col: scol,
            sym: id,
            start: sstart,
            len,
        });
    }
    continue 'scan;
}
```

Esse trecho mostra a separação entre identificadores comuns e palavras
reservadas. Isso é necessário porque, lexicalmente, `if` e `contador` são ambos
sequências de letras, mas sintaticamente possuem papéis diferentes.

O analisador também reconhece constantes inteiras e reais. Uma constante inteira
é formada por dígitos; uma constante real possui uma parte inteira, um ponto e
uma parte decimal. A implementação trata erros como `12abc`, `1.2.3` ou um ponto
sem dígito depois dele.

```rust
if c.is_ascii_digit() {
    while lx.peek().is_ascii_digit() {
        lx.advance();
    }
    let mut is_float = false;
    if lx.peek() == b'.' {
        is_float = true;
        lx.advance();
        if !lx.peek().is_ascii_digit() {
            return Err(LexError {
                line: lx.line,
                col: lx.col,
                msg: "numero mal formado (digito esperado apos '.')",
            });
        }
        while lx.peek().is_ascii_digit() {
            lx.advance();
        }
    }
    let nxt = lx.peek();
    if is_ident_start(nxt) || nxt == b'.' {
        return Err(LexError {
            line: lx.line,
            col: lx.col,
            msg: "numero mal formado",
        });
    }
    let code = if is_float { TK_FLOAT_CONST } else { TK_INT_CONST };
    out.push(Token {
        code,
        line: sline,
        col: scol,
        sym: 0,
        start: sstart,
        len: lx.pos as u32 - sstart,
    });
    continue 'scan;
}
```

Strings são reconhecidas entre aspas duplas, sem tratamento especial de
sequências de escape. A implementação considera erro se a string terminar sem
aspas de fechamento ou se houver quebra de linha antes do fechamento. Operadores
e pontuações são tratados por um `match`, dando atenção a operadores de dois
caracteres, como `<=`, `>=`, `==` e `!=`.

O analisador léxico para no primeiro erro encontrado. Se houver erro léxico, o
programa imprime apenas a mensagem de erro com linha e coluna, conforme o
comportamento esperado.

## 4. Tabela de símbolos

A tabela de símbolos armazena uma entrada para cada identificador distinto
encontrado no programa. Além disso, guarda todas as ocorrências de cada
identificador, com linha e coluna. Essa informação é exibida depois da lista de
tokens.

A implementação também funciona como uma forma de interning: em vez de copiar o
nome do identificador para todos os tokens, cada token guarda um id numérico
associado ao identificador na tabela.

Trecho de `src/symtab.rs`:

```rust
pub struct SymTab {
    map: HashMap<Vec<u8>, u32>,
    pub names: Vec<Vec<u8>>,
    pub occ: Vec<Vec<(u32, u32)>>,
}
```

O campo `map` permite encontrar rapidamente se um identificador já apareceu. O
vetor `names` guarda os nomes dos identificadores, e `occ` guarda a lista de
ocorrências.

O método principal da tabela é `intern`:

```rust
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
```

Se o identificador já existe, a tabela apenas registra uma nova ocorrência. Se
ele ainda não existe, é criada uma nova entrada e um novo id é retornado. Assim,
a lista de tokens e a tabela de símbolos ficam conectadas pelo campo `sym` da
estrutura `Token`.

## 5. Gramática e tabela LL(1)

A parte sintática do trabalho foi baseada em um parser preditivo LL(1). Para
isso, a gramática da linguagem é representada em código por uma lista de
produções. Cada produção possui um lado esquerdo, representado por um
não-terminal, e um lado direito, representado por uma sequência de símbolos.

No projeto, símbolos terminais são os códigos dos tokens. Símbolos
não-terminais recebem códigos a partir de uma base (`NT_BASE`). Essa convenção
permite colocar terminais e não-terminais na mesma pilha do parser.

Na implementação atual, a gramática transformada possui 40 não-terminais e 90
produções, armazenadas no vetor `PRODS`.

Trecho de `src/grammar.rs`:

```rust
pub const NT_BASE: u16 = 128;

#[inline]
pub const fn nt(i: u16) -> u16 {
    NT_BASE + i
}

#[inline]
pub fn is_nt(sym: u16) -> bool {
    sym >= NT_BASE
}
```

A estrutura de uma produção é simples:

```rust
pub struct Prod {
    pub lhs: u16,
    pub rhs: &'static [u16],
}
```

Um exemplo de produções da gramática é:

```rust
Prod {
    lhs: FUNCDEF,
    rhs: &[
        TK_DEF,
        TK_IDENT,
        TK_LPAREN,
        nt(PARAMLIST),
        TK_RPAREN,
        TK_LBRACE,
        nt(STATELIST),
        TK_RBRACE,
    ],
},
Prod {
    lhs: STATEMENT,
    rhs: &[nt(VARDECL), TK_SEMI],
},
Prod {
    lhs: STATEMENT,
    rhs: &[nt(IFSTAT)],
},
```

Essas produções representam, respectivamente, uma definição de função, uma
declaração de variável terminada por ponto e vírgula e um comando `if`.

Para construir a tabela LL(1), o programa calcula os conjuntos NULLABLE, FIRST e
FOLLOW. Em vez de escrever a tabela manualmente, a implementação deriva a tabela
a partir das produções da gramática. Isso diminui a chance de erro de
transcrição e aproxima a implementação do algoritmo estudado na disciplina.

O conjunto FIRST de uma sequência é calculado pela função `first_of_seq`. Ela
percorre a sequência de símbolos e acumula os terminais que podem aparecer no
início da derivação:

```rust
fn first_of_seq(
    rhs: &[u16],
    first: &[u128; NUM_NT],
    nullable: &[bool; NUM_NT],
) -> (u128, bool) {
    let mut set = 0u128;
    for &s in rhs {
        if is_nt(s) {
            let i = nt_idx(s);
            set |= first[i];
            if !nullable[i] {
                return (set, false);
            }
        } else {
            set |= 1u128 << s;
            return (set, false);
        }
    }
    (set, true)
}
```

Os conjuntos são representados como bitsets usando `u128`. Como os códigos dos
terminais cabem nesse intervalo, cada bit indica se um terminal pertence ou não
ao conjunto. Essa escolha deixa as operações de união simples e eficientes.

A construção da tabela possui dois passos principais. Primeiro, entradas são
preenchidas com base nos conjuntos FIRST. Depois, para produções anuláveis, são
usados os conjuntos FOLLOW.

```rust
let mut m = [[0u8; NUM_TERM]; NUM_NT];

for p in 1..=90 {
    let prod = &PRODS[p];
    let a = prod.lhs as usize;
    let (fset, _) = first_of_seq(prod.rhs, &first, &nullable);
    for t in 0..NUM_TERM {
        if (fset >> t) & 1 == 1 && m[a][t] == 0 {
            m[a][t] = p as u8;
        }
    }
}

for p in 1..=90 {
    let prod = &PRODS[p];
    let a = prod.lhs as usize;
    let (_, rhs_nullable) = first_of_seq(prod.rhs, &first, &nullable);
    if rhs_nullable {
        for t in 0..NUM_TERM {
            if (follow[a] >> t) & 1 == 1 && m[a][t] == 0 {
                m[a][t] = p as u8;
            }
        }
    }
}
```

O valor `0` na tabela representa célula vazia, isto é, erro sintático. Valores
diferentes de zero indicam o número da produção a ser usada.

Algumas adaptações foram necessárias para que a gramática pudesse ser tratada
como LL(1). A principal foi a fatoração do lado direito de atribuições, pois após
o símbolo `=`, tanto uma expressão quanto uma chamada de função podem começar
por `ident`. A solução foi fatorar esse início comum e decidir pelo próximo
token: se vier `(`, trata-se de chamada de função; caso contrário, trata-se de
uma expressão iniciada por identificador. O conflito conhecido como `dangling
else` foi resolvido associando o `else` ao `if` mais próximo, que é a regra usual
em linguagens de programação.

A gramática implementada também preserva algumas restrições da linguagem: o
comando `return` não recebe expressão (`return;`), chamadas de função aparecem
apenas como lado direito de atribuição, os argumentos dessas chamadas são apenas
identificadores e operadores relacionais aparecem no nível de `EXPRESSION`, não
dentro de expressões entre parênteses. Declarações de vetor usam
`int_constant` como tamanho, enquanto alocações com `new` usam uma
`NUMEXPRESSION`.

## 6. Analisador sintático

O analisador sintático foi implementado como um parser preditivo LL(1) dirigido
por tabela. Ele não é recursivo-descendente. Em vez disso, usa uma pilha
explícita, inicializada com o marcador de fim de entrada e o símbolo inicial da
gramática.

Trecho de `src/parser.rs`:

```rust
let mut stack: Vec<u16> = Vec::with_capacity(128);
stack.push(TK_EOF);
stack.push(nt(PROGRAM));
```

Durante a análise, o parser compara o topo da pilha com o token atual da
entrada. Se o topo for um não-terminal, ele consulta a tabela LL(1). Se a célula
estiver vazia, há erro sintático. Caso contrário, a produção indicada é aplicada:
o não-terminal é removido da pilha e o lado direito da produção é empilhado em
ordem inversa.

```rust
if is_nt(x) {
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
    for &s in PRODS[p as usize].rhs.iter().rev() {
        stack.push(s);
    }
}
```

Se o topo da pilha for um terminal, ele deve ser igual ao token atual. Quando os
dois coincidem, o terminal é removido da pilha e o parser avança na entrada. Se
forem diferentes, o parser gera erro sintático informando o token encontrado e o
terminal esperado.

```rust
if x == a {
    if x == TK_EOF {
        return Ok(());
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
```

Quando o parser encontra o marcador de fim de entrada na pilha e também na
entrada, a cadeia é aceita. Nesse caso, o programa informa que a entrada foi
reconhecida com sucesso e pertence à linguagem LCC-2026-1.

## 7. Tratamento de erros e saída

A saída do programa é montada no módulo `output.rs`. Quando a análise léxica é
bem-sucedida, o programa imprime primeiro a lista de tokens. Para identificadores,
também é exibido o id correspondente na tabela de símbolos. Depois, a tabela de
símbolos mostra cada identificador e suas ocorrências.

Um exemplo de formatação de tokens é:

```rust
let _ = writeln!(
    out,
    "{:<16} {:<20} (linha {}, coluna {})  [simbolo #{}]",
    "ident", lex, t.line, t.col, t.sym
);
```

Em caso de erro sintático, a implementação informa a linha, a coluna, o token da
entrada e, quando aplicável, o símbolo esperado. Também é exibida a forma
sentencial restante, representada pelo conteúdo da pilha.

Trecho de `src/output.rs`:

```rust
pub fn format_parse_error(e: &ParseError) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "Erro sintatico: linha {}, coluna {}", e.line, e.col);
    let _ = writeln!(s, "  token da entrada: {}", token_name(e.token_code));
    if e.expected != u16::MAX {
        let _ = writeln!(s, "  esperado: {}", sym_disp(e.expected));
    }
    if let Some(&leftmost) = e.stack.iter().rev().find(|&&sym| is_nt(sym)) {
        let _ = writeln!(
            s,
            "  nao-terminal mais a esquerda: {}",
            sym_name(leftmost)
        );
    }
    s.push_str("  forma sentencial: ");
    let parts: Vec<&str> = e.stack.iter().rev().map(|&sym| sym_disp(sym)).collect();
    s.push_str(&parts.join(" "));
    s.push('\n');
    s
}
```

Esse tipo de mensagem é útil porque mostra não apenas onde o erro ocorreu, mas
também qual era o estado da análise no momento da falha.

## 8. Desempenho e escolhas de implementação

Como o trabalho também avalia desempenho, algumas escolhas foram feitas para
reduzir custo de execução:

- o arquivo fonte é lido inteiro em uma única chamada;
- o lexer trabalha diretamente sobre bytes ASCII;
- a lista de tokens usa códigos inteiros;
- a saída é acumulada em um `String` e escrita de uma vez no final;
- a tabela LL(1) é construída uma única vez antes da análise sintática;
- os conjuntos FIRST e FOLLOW usam bitsets (`u128`), permitindo uniões rápidas.

O trecho final de `main.rs` mostra a organização geral da execução:

```rust
match lexer::tokenize(&src, &mut sym) {
    Err(e) => {
        out.push_str(&format!(
            "Erro lexico: linha {}, coluna {} ({})\n",
            e.line, e.col, e.msg
        ));
    }
    Ok(tokens) => {
        output::render_tokens(&mut out, &tokens, &src);
        output::render_symtab(&mut out, &sym);

        let table = grammar::build_table();
        out.push_str("\n=== ANALISE SINTATICA ===\n");
        match parser::parse(&tokens, &table) {
            Ok(()) => {
                out.push_str(
                    "Entrada reconhecida com sucesso (pertence a LCC-2026-1).\n",
                );
            }
            Err(e) => {
                out.push_str(&output::format_parse_error(&e));
            }
        }
    }
}
```

Depois disso, a saída é enviada para `stdout` com uma única chamada de escrita:

```rust
let stdout = std::io::stdout();
let mut lock = stdout.lock();
let _ = lock.write_all(out.as_bytes());
```

Essa abordagem evita chamadas repetidas de impressão dentro dos laços do lexer e
do parser, o que é uma boa prática quando se quer reduzir o custo de entrada e
saída.

## 9. Compilação, execução e testes

O projeto pode ser compilado com `make`, que gera o binário otimizado em modo
release:

```sh
make
```

Para executar o analisador em um arquivo de exemplo:

```sh
make run FILE=samples/p1_busca.lcc
```

Também é possível chamar o binário diretamente:

```sh
./target/release/lcc-analyzer samples/p1_busca.lcc
```

O repositório contém programas de exemplo na pasta `samples/`, além do arquivo
`tests/exemplo_pdf.lcc`, usado para validar o exemplo do enunciado. Os arquivos
de exemplo sem erros devem produzir a lista de tokens, a tabela de símbolos e a
mensagem de sucesso da análise sintática.

Para testar erros léxicos, podem ser usados exemplos com caracteres inválidos,
strings sem fechamento ou comentários de bloco não terminados. Para testar erros
sintáticos, podem ser usados exemplos com ponto e vírgula faltando, parênteses
desbalanceados ou comandos fora da forma definida pela gramática.

## 10. Conclusão

A implementação desenvolvida atende ao objetivo principal do trabalho: reconhecer
programas da linguagem LCC-2026-1 por meio de análise léxica e sintática. O
analisador léxico identifica tokens, registra posições e constrói a tabela de
símbolos. O analisador sintático usa uma abordagem LL(1) dirigida por tabela,
com a tabela construída automaticamente a partir da gramática.

A divisão em módulos tornou o projeto mais organizado e facilitou a separação
entre as etapas do compilador. A implementação em Rust permitiu escrever um
programa eficiente, com controle sobre leitura de bytes, estruturas compactas e
saída em buffer. Além disso, a construção da tabela LL(1) a partir de FIRST e
FOLLOW demonstra diretamente os conceitos trabalhados na disciplina.

Assim, o trabalho serve tanto como uma implementação funcional para a linguagem
especificada quanto como uma aplicação prática dos principais conceitos
estudados em compiladores: análise léxica, tabela de símbolos, gramática livre de
contexto, conjuntos FIRST/FOLLOW, tabela preditiva e reconhecimento sintático.
