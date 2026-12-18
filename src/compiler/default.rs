#[derive(Debug, Clone, PartialEq)]
pub struct CompiledQuery {
    pub sql: String,
    pub parameters: Vec<SqlValue>,
}

pub struct DefaultQueryCompiler<D: SqlDialect> {
    dialect: D,
    sql: String,
    parameters: Vec<Value>,
}

impl DefaultQueryCompiler {
    pub fn compile(mut self, root: &OperationNode) -> CompiledQuery {}
}
