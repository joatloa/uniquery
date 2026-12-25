use crate::{
    builder::expr::schemable_name,
    node::{IdentifierNode, SchemableIdentifierNode, SqlValue, ValueNode},
};

pub(super) fn ident(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

pub(super) fn schemable(name: impl AsRef<str>) -> SchemableIdentifierNode {
    schemable_name(name.as_ref())
}

pub(super) fn immediate(value: impl Into<String>) -> ValueNode {
    ValueNode {
        value: SqlValue::Text(value.into()),
        immediate: Some(true),
    }
}

/// `compile` and re-entry from a node, for every schema builder.
macro_rules! schema_statement {
    ($ty:ident, $node:ty) => {
        impl $ty {
            /// Compiles the statement for a dialect.
            pub fn compile<D: crate::compiler::SqlCompiler>(
                &self,
            ) -> Result<crate::compiler::CompiledQuery, crate::compiler::CompileError> {
                D::compile_query(&self.node.clone().into())
            }
        }

        impl From<$node> for $ty {
            fn from(node: $node) -> Self {
                Self { node }
            }
        }
    };
}
