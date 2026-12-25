use super::shared::schemable;
use crate::{
    builder::expr::table,
    node::{DropIndexNode, OperationNode},
};

/// Builds `DROP INDEX`.
#[derive(Debug, Clone, PartialEq)]
pub struct DropIndex {
    node: DropIndexNode,
}

impl DropIndex {
    /// Starts dropping an index.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: DropIndexNode {
                name: schemable(name),
                table: None,
                if_exists: None,
                cascade: None,
            },
        }
    }

    /// Specifies the table (for dialects that require it).
    pub fn on(mut self, name: impl AsRef<str>) -> Self {
        self.node.table = Some(table(name));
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
    pub fn build(self) -> DropIndexNode {
        self.node
    }
}

impl From<DropIndex> for OperationNode {
    fn from(builder: DropIndex) -> Self {
        builder.node.into()
    }
}

schema_statement!(DropIndex, crate::node::DropIndexNode);
