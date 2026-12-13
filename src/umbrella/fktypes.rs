use std::collections::HashMap;

pub enum FlakeTypes {
    Null,
    Integer(i32),
    Float(f32),
    Bool(bool),
    String(String),
    Reference(String),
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
    variables: HashMap<String, String>, // guarda nome variavel -> id dela
}