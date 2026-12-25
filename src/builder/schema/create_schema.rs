use super::shared::ident;
use crate::node::{CreateSchemaNode, OperationNode};

/// Builds a CREATE SCHEMA operation.
#[derive(Debug, Clone)]
pub struct CreateSchema {
    node: CreateSchemaNode,
}

impl CreateSchema {
    /// Creates a schema with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            node: CreateSchemaNode {
                schema: ident(name),
                if_not_exists: Some(false),
            },
        }
    }

    /// Adds IF NOT EXISTS.
    pub fn if_not_exists(mut self) -> Self {
        self.node.if_not_exists = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> CreateSchemaNode {
        self.node
    }
}

impl From<CreateSchema> for OperationNode {
    fn from(builder: CreateSchema) -> Self {
        builder.node.into()
    }
}

schema_statement!(CreateSchema, crate::node::CreateSchemaNode);
