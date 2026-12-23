use super::cte::{Cte, IntoCteName, empty_with, push_cte};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where},
    },
    node::*,
};

/// A `DELETE` statement.
///
/// ```
/// use uniquery::builder::{Delete, expr::col};
/// let query = Delete::from("sessions").where_(col("expired").eq(true));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Delete {
    node: DeleteQueryNode,
}

statement!(Delete, DeleteQueryNode, "Delete::from(\"a\")");
returning!(Delete, "Delete::from(\"a\")");
filtering!(Delete, "Delete::from(\"a\")");

impl Delete {
    /// Starts a `DELETE FROM` a table.
    ///
    /// ```
    /// use uniquery::builder::Delete;
    /// let query = Delete::from("users");
    /// # let _ = query;
    /// ```
    pub fn from(table: impl IntoTable) -> Self {
        Self {
            node: DeleteQueryNode {
                from: FromNode {
                    froms: vec![table.into_table().into()],
                },
                using: None,
                joins: None,
                filter: None,
                returning: None,
                with: None,
                order_by: None,
                limit: None,
                explain: None,
                end_modifiers: None,
                top: None,
                output: None,
            },
        }
    }

    /// `USING` other tables. Appends. PostgreSQL and MySQL.
    ///
    /// ```
    /// use uniquery::builder::{Delete, expr::col};
    /// let query = Delete::from("a").using("b").where_(col("a.id").eq(col("b.id")));
    /// # let _ = query;
    /// ```
    pub fn using(mut self, tables: impl IntoTables) -> Self {
        self.node
            .using
            .get_or_insert_with(|| UsingNode { tables: Vec::new() })
            .tables
            .extend(tables.into_tables().into_iter().map(OperationNode::from));
        self
    }
}
