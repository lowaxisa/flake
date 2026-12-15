use std::collections::HashMap;

pub enum FlakeTypes {
    Null,
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Reference(u64),
    List(Vec<FlakeTypes>),
}

// AST
pub enum FlakeAstTypes {
    Global,
    Function(String), // nome da funcao
    NestedFunction(String), // Nome de funções aninhadas
    Loop,
    TryCatch,
    Condition,
}

pub enum FlakeAstLine {
    Block(FlakeAstBlock),
    Line(String),
}

pub struct FlakeAstBlock {
    is: FlakeAstTypes,
    src: Vec<FlakeAstLine>,
}

// PILHA DE VARIAVEIS
pub struct FlakeScopeContext {
    is_function: bool, // Se é uma função que se originou do escopo GLOBAL, as aninhadas não entram afinal elas tem que enxergar o que ta dentro da função pai
    variables: HashMap<String, u64>, // As variaveis desse contexto, obs isso é nome -> id na hash de variaveis (HashMap<u64, FlakeTypes>)
}