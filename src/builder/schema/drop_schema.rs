use super::shared::ident;
use crate::node::{DropSchemaNode, OperationNode};

/// Builds a DROP SCHEMA operation.
#[derive(Debug, Clone)]
pub struct DropSchema {
    node: DropSchemaNode,
}

impl DropSchema {
    /// Creates a DROP SCHEMA operation for the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            node: DropSchemaNode {
                schema: ident(name),
                if_exists: Some(false),
                cascade: Some(false),
            },
        }
    }

    /// Adds IF EXISTS.
    pub fn if_exists(mut self) -> Self {
        self.node.if_exists = Some(true);
        self
    }

    /// Adds CASCADE.
    pub fn cascade(mut self) -> Self {
        self.node.cascade = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> DropSchemaNode {
        self.node
    }
}

impl From<DropSchema> for OperationNode {
    fn from(builder: DropSchema) -> Self {
        builder.node.into()
    }
}

schema_statement!(DropSchema, crate::node::DropSchemaNode);
