use super::shared::schemable;
use crate::{
    builder::{convert::IntoExprs, expr::Expr, query::Select},
    node::{CreateViewAsNode, CreateViewNode, OperationNode, RawNode},
};

// -------------------- Create View --------------------

/// Builds `CREATE VIEW`.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateView {
    node: CreateViewNode,
}

impl CreateView {
    /// Starts creating a view.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: CreateViewNode {
                name: schemable(name),
                temporary: None,
                materialized: None,
                or_replace: None,
                if_not_exists: None,
                columns: None,
                as_query: None,
            },
        }
    }

    /// Marks the view temporary.
    pub fn temporary(mut self) -> Self {
        self.node.temporary = Some(true);
        self
    }

    /// Marks the view materialized.
    pub fn materialized(mut self) -> Self {
        self.node.materialized = Some(true);
        self
    }

    /// Adds `OR REPLACE`.
    pub fn or_replace(mut self) -> Self {
        self.node.or_replace = Some(true);
        self
    }

    /// Adds `IF NOT EXISTS`.
    pub fn if_not_exists(mut self) -> Self {
        self.node.if_not_exists = Some(true);
        self
    }

    /// Sets the view's column names.
    pub fn columns(mut self, columns: impl IntoExprs) -> Self {
        self.node.columns = Some(
            columns
                .into_exprs()
                .into_iter()
                .map(Expr::into_column_name)
                .collect(),
        );
        self
    }

    /// Uses a select query as the view body.
    pub fn as_select(mut self, query: Select) -> Self {
        self.node.as_query = Some(CreateViewAsNode::SelectQuery(query.build()));
        self
    }

    /// Uses a raw SQL query as the view body.
    pub fn as_raw(mut self, query: RawNode) -> Self {
        self.node.as_query = Some(CreateViewAsNode::Raw(query));
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> CreateViewNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<CreateView> for OperationNode {
    fn from(builder: CreateView) -> Self {
        builder.node.into()
    }
}

schema_statement!(CreateView, crate::node::CreateViewNode);
