use super::shared::{immediate, schemable};
use crate::node::{CreateTypeNode, OperationNode, ValueListNode};

/// Builds `CREATE TYPE` for enum types.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateType {
    node: CreateTypeNode,
}

impl CreateType {
    /// Starts creating a type.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: CreateTypeNode {
                name: schemable(name),
                enum_values: None,
            },
        }
    }

    /// Defines the type as an enum with immediate string values.
    pub fn as_enum<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.node.enum_values = Some(ValueListNode {
            values: values.into_iter().map(immediate).map(Into::into).collect(),
        });
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> CreateTypeNode {
        self.node
    }
}

impl From<CreateType> for OperationNode {
    fn from(builder: CreateType) -> Self {
        builder.node.into()
    }
}

schema_statement!(CreateType, crate::node::CreateTypeNode);
