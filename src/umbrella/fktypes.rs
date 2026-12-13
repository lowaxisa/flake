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

pub enum FlakeScopeTypes {
    Global,
    Function,
    NestedFunction,
    Loop,
    TryCatch,
    Condition,
}

pub struct FlakeStackScope {
    from: FlakeScopeTypes,
    variables: HashMap<String, u64>, // guarda nome variavel -> id dela
}

pub struct FlakeAstFunction {
    // implementar depois
}