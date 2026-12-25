use super::shared::schemable;
use crate::node::{DropTypeNode, OperationNode};

/// Builds `DROP TYPE`.
#[derive(Debug, Clone, PartialEq)]
pub struct DropType {
    node: DropTypeNode,
}

impl DropType {
    /// Starts dropping one or more types.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: DropTypeNode {
                name: schemable(name),
                additional_names: None,
                if_exists: None,
                cascade: None,
            },
        }
    }

    /// Adds another type name. Calls append.
    pub fn and(mut self, name: impl AsRef<str>) -> Self {
        self.node
            .additional_names
            .get_or_insert_with(Vec::new)
            .push(schemable(name));
        self
    }

    /// Adds `IF EXISTS`.
    pub fn if_exists(mut self) -> Self {
        self.node.if_exists = Some(true);
        self
    }

    /// Adds `CASCADE`.
    pub fn cascade(mut self) -> Self {
        self.node.cascade = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> DropTypeNode {
        self.node
    }
}

impl From<DropType> for OperationNode {
    fn from(builder: DropType) -> Self {
        builder.node.into()
    }
}

schema_statement!(DropType, crate::node::DropTypeNode);
