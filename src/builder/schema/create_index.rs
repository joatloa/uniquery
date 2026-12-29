use super::shared::ident;
use crate::{
    builder::{
        convert::IntoSortKeys,
        expr::{Expr, add_where, table},
    },
    node::{CreateIndexNode, OperationNode, RawNode},
};

// -------------------- Create Index --------------------

/// Builds `CREATE INDEX`.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateIndex {
    node: CreateIndexNode,
}

impl CreateIndex {
    /// Starts creating an index.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            node: CreateIndexNode {
                name: ident(name),
                table: None,
                columns: None,
                unique: None,
                using: None,
                if_not_exists: None,
                where_clause: None,
                nulls_not_distinct: None,
            },
        }
    }

    /// Sets the indexed table.
    pub fn on(mut self, name: impl AsRef<str>) -> Self {
        self.node.table = Some(table(name));
        self
    }

    /// Adds index columns. Calls append.
    pub fn columns(mut self, columns: impl IntoSortKeys) -> Self {
        self.node.columns.get_or_insert_with(Vec::new).extend(
            columns.into_sort_keys().into_iter().map(|key| {
                let item = key.0;
                if item.direction.is_none() && item.nulls.is_none() && item.collation.is_none() {
                    *item.order_by
                } else {
                    item.into()
                }
            }),
        );
        self
    }

    /// Makes the index unique.
    pub fn unique(mut self) -> Self {
        self.node.unique = Some(true);
        self
    }

    /// Adds `IF NOT EXISTS`.
    pub fn if_not_exists(mut self) -> Self {
        self.node.if_not_exists = Some(true);
        self
    }

    /// Uses an index method such as `btree` or `hash`.
    pub fn using(mut self, method: impl Into<String>) -> Self {
        self.node.using = Some(RawNode {
            sql_fragments: vec![method.into()],
            parameters: Vec::new(),
        });
        self
    }

    /// Adds `NULLS NOT DISTINCT`.
    pub fn nulls_not_distinct(mut self) -> Self {
        self.node.nulls_not_distinct = Some(true);
        self
    }

    /// Adds a filter condition. Repeated calls combine with `AND`.
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.where_clause, condition);
        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> CreateIndexNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<CreateIndex> for OperationNode {
    fn from(builder: CreateIndex) -> Self {
        builder.node.into()
    }
}

schema_statement!(CreateIndex, crate::node::CreateIndexNode);
