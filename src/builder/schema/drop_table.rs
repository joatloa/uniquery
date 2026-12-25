use crate::{
    builder::expr::table,
    node::{DropTableNode, OperationNode},
};

/// Builds `DROP TABLE`.
#[derive(Debug, Clone, PartialEq)]
pub struct DropTable {
    node: DropTableNode,
}

impl DropTable {
    /// Starts dropping a table.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: DropTableNode {
                table: table(name),
                if_exists: None,
                cascade: None,
                temporary: None,
            },
        }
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

    /// Adds the temporary-table modifier.
    pub fn temporary(mut self) -> Self {
        self.node.temporary = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> DropTableNode {
        self.node
    }
}

impl From<DropTable> for OperationNode {
    fn from(builder: DropTable) -> Self {
        builder.node.into()
    }
}

schema_statement!(DropTable, crate::node::DropTableNode);
