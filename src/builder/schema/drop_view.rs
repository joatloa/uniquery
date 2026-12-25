use super::shared::schemable;
use crate::node::{DropViewNode, OperationNode};

/// Builds `DROP VIEW`.
#[derive(Debug, Clone, PartialEq)]
pub struct DropView {
    node: DropViewNode,
}

impl DropView {
    /// Starts dropping a view.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: DropViewNode {
                name: schemable(name),
                if_exists: None,
                materialized: None,
                cascade: None,
            },
        }
    }

    /// Adds `IF EXISTS`.
    pub fn if_exists(mut self) -> Self {
        self.node.if_exists = Some(true);
        self
    }

    /// Marks the view materialized.
    pub fn materialized(mut self) -> Self {
        self.node.materialized = Some(true);
        self
    }

    /// Adds `CASCADE`.
    pub fn cascade(mut self) -> Self {
        self.node.cascade = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> DropViewNode {
        self.node
    }
}

impl From<DropView> for OperationNode {
    fn from(builder: DropView) -> Self {
        builder.node.into()
    }
}

schema_statement!(DropView, crate::node::DropViewNode);
