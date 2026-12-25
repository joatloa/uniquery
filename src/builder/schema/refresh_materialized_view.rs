use super::shared::schemable;
use crate::node::{OperationNode, RefreshMaterializedViewNode};

/// Builds `REFRESH MATERIALIZED VIEW`.
#[derive(Debug, Clone, PartialEq)]
pub struct RefreshMaterializedView {
    node: RefreshMaterializedViewNode,
}

impl RefreshMaterializedView {
    /// Starts refreshing a materialized view.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: RefreshMaterializedViewNode {
                name: schemable(name),
                concurrently: None,
                with_no_data: None,
            },
        }
    }

    /// Adds `CONCURRENTLY`.
    pub fn concurrently(mut self) -> Self {
        self.node.concurrently = Some(true);
        self
    }

    /// Adds `WITH NO DATA`.
    pub fn with_no_data(mut self) -> Self {
        self.node.with_no_data = Some(true);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> RefreshMaterializedViewNode {
        self.node
    }
}

impl From<RefreshMaterializedView> for OperationNode {
    fn from(builder: RefreshMaterializedView) -> Self {
        builder.node.into()
    }
}

schema_statement!(
    RefreshMaterializedView,
    crate::node::RefreshMaterializedViewNode
);
