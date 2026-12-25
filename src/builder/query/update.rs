use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    join::Join,
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where},
    },
    compiler::{CompileError, CompiledQuery, SqlCompiler},
    node::*,
};

/// An `UPDATE` statement.
///
/// ```
/// use uniquery::builder::{Update, expr::col};
/// let query = Update::table("person")
///     .from("pet")
///     .set("first_name", col("pet.name"))
///     .where_(col("pet.owner_id").eq(col("person.id")));
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Update {
    node: UpdateQueryNode,
}

statement!(Update, UpdateQueryNode, "Update::table(\"a\")");
returning!(Update, "Update::table(\"a\")");
filtering!(Update, "Update::table(\"a\")");
end_modifier!(Update);

impl Update {
    /// Starts an `UPDATE` of a table.
    ///
    /// ```
    /// use uniquery::builder::Update;
    /// let query = Update::table("users").set("active", false);
    /// # let _ = query;
    /// ```
    pub fn table(table: impl IntoTable) -> Self {
        Self {
            node: UpdateQueryNode {
                table: Some(Box::new(table.into_table())),
                from: None,
                joins: None,
                filter: None,
                updates: None,
                returning: None,
                with: None,
                explain: None,
                end_modifiers: None,
                limit: None,
                top: None,
                output: None,
                order_by: None,
            },
        }
    }

    /// `FROM` other tables. Appends. PostgreSQL and SQLite.
    ///
    /// ```
    /// use uniquery::builder::Update;
    /// let query = Update::table("a").from("b").set("x", 1);
    /// # let _ = query;
    /// ```
    pub fn from(mut self, tables: impl IntoTables) -> Self {
        self.node
            .from
            .get_or_insert_with(|| FromNode { froms: Vec::new() })
            .froms
            .extend(tables.into_tables());
        self
    }

    /// `SET column = value`. Appends.
    ///
    /// ```
    /// use uniquery::builder::{Update, expr::col};
    /// let query = Update::table("a").set("x", 1).set("y", col("z"));
    /// # let _ = query;
    /// ```
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.node
            .updates
            .get_or_insert_with(Vec::new)
            .push(ColumnUpdateNode {
                column: Box::new(column.into_expr().into()),
                value: Box::new(value.into_value().into()),
            });
        self
    }
}
