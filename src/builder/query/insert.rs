use super::{
    cte::{Cte, IntoCteName, empty_with, push_cte},
    select::Select,
};
use crate::{
    builder::{
        convert::*,
        expr::{Expr, add_where},
    },
    compiler::{CompileError, CompiledQuery, SqlCompiler},
    node::*,
};

/// An `INSERT` statement.
///
/// ```
/// use uniquery::builder::Insert;
/// let query = Insert::into("users")
///     .columns(("name", "age"))
///     .values(("Ada", 36))
///     .values(("Linus", 55))
///     .returning("id");
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Insert {
    node: InsertQueryNode,
}

statement!(Insert, InsertQueryNode, "Insert::into(\"a\")");
returning!(Insert, "Insert::into(\"a\")");
end_modifier!(Insert);

fn update(column: impl IntoExpr, value: impl IntoValue) -> ColumnUpdateNode {
    ColumnUpdateNode {
        column: Box::new(column.into_expr().into()),
        value: Box::new(value.into_value().into()),
    }
}

impl Insert {
    /// Starts an `INSERT INTO` a table.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("public.users").default_values();
    /// # let _ = query;
    /// ```
    pub fn into(table: impl Into<TableNode>) -> Self {
        Self {
            node: InsertQueryNode {
                into: Some(table.into()),
                columns: None,
                values: None,
                returning: None,
                on_conflict: None,
                on_duplicate_key: None,
                with: None,
                or_action: None,
                replace: None,
                explain: None,
                default_values: None,
                end_modifiers: None,
                top: None,
                output: None,
            },
        }
    }

    /// Names the target columns. Appends. Only unqualified column names
    /// compile.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns(["x", "y"]);
    /// # let _ = query;
    /// ```
    pub fn columns(mut self, columns: impl IntoExprs) -> Self {
        self.node
            .columns
            .get_or_insert_with(Vec::new)
            .extend(columns.into_exprs().into_iter().map(Expr::into_column_name));
        self
    }

    /// Adds one row. Appends. Replaces rows set by `from_select`.
    ///
    /// ```
    /// use uniquery::builder::{Insert, convert::null, expr::col};
    /// let query = Insert::into("a").columns(("x", "y", "z")).values((1, null(), col("w")));
    /// # let _ = query;
    /// ```
    pub fn values(mut self, row: impl IntoValues) -> Self {
        let row = ValuesItemNode::ValueList(ValueListNode {
            values: row.into_values().into_iter().map(Into::into).collect(),
        });
        match self.node.values.as_deref_mut() {
            Some(OperationNode::ValuesNode(values)) => values.values.push(row),
            _ => self.node.values = Some(Box::new(ValuesNode { values: vec![row] }.into())),
        }
        self.node.default_values = None;
        self
    }

    /// Adds many rows. Appends.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let names = vec!["Ada", "Linus"];
    /// let query = Insert::into("a").columns("name").rows(names);
    /// # let _ = query;
    /// ```
    pub fn rows(self, rows: impl IntoIterator<Item = impl IntoValues>) -> Self {
        rows.into_iter().fold(self, Self::values)
    }

    /// Inserts the result of a query. Replaces any rows.
    ///
    /// ```
    /// use uniquery::builder::{Insert, Select};
    /// let query = Insert::into("a").columns("id").from_select(Select::from("b").select("id"));
    /// # let _ = query;
    /// ```
    pub fn from_select(mut self, select: Select) -> Self {
        self.node.values = Some(Box::new(select.into()));
        self.node.default_values = None;
        self
    }

    /// `DEFAULT VALUES`. Replaces any rows. Not supported by MySQL.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").default_values();
    /// # let _ = query;
    /// ```
    pub fn default_values(mut self) -> Self {
        self.node.values = None;
        self.node.default_values = Some(true);
        self
    }

    /// `REPLACE` instead of `INSERT`. SQLite and MySQL only.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").replace().columns("id").values(1);
    /// # let _ = query;
    /// ```
    pub fn replace(mut self) -> Self {
        self.node.replace = Some(true);
        self
    }

    /// `ON CONFLICT (columns)`. Finish with `do_nothing` or `do_update`.
    /// Replaces an earlier conflict clause. PostgreSQL and SQLite.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns("id").values(1).on_conflict("id").do_nothing();
    /// # let _ = query;
    /// ```
    /// `INSERT OR IGNORE` on SQLite, `INSERT IGNORE` on MySQL. PostgreSQL
    /// uses `on_conflict(..).do_nothing()` instead.
    pub fn or_ignore(mut self) -> Self {
        self.node.or_action = Some(OrActionNode {
            action: "ignore".into(),
        });
        self
    }

    /// `INSERT OR REPLACE` (SQLite). MySQL uses `replace()`.
    pub fn or_replace(mut self) -> Self {
        self.node.or_action = Some(OrActionNode {
            action: "replace".into(),
        });
        self
    }

    /// Conflict target that is an expression index, e.g. `lower(email)`.
    pub fn on_conflict_expr(self, expression: impl IntoExpr) -> InsertConflict {
        let mut conflict = InsertConflict::new(self, None, None);
        conflict.node.index_expression = Some(Box::new(expression.into_expr().into()));
        conflict
    }

    pub fn on_conflict(self, columns: impl IntoExprs) -> InsertConflict {
        let columns = columns
            .into_exprs()
            .into_iter()
            .map(Expr::into_column_name)
            .collect();
        InsertConflict::new(self, Some(columns), None)
    }

    /// `ON CONFLICT ON CONSTRAINT name`. Replaces an earlier conflict clause.
    /// PostgreSQL only.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns("id").values(1).on_constraint("a_pkey").do_nothing();
    /// # let _ = query;
    /// ```
    pub fn on_constraint(self, name: impl Into<String>) -> InsertConflict {
        let name = IdentifierNode { name: name.into() };
        InsertConflict::new(self, None, Some(name))
    }

    /// `ON DUPLICATE KEY UPDATE column = value`. Appends. MySQL only.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns("n").values(1).on_duplicate_key_update("n", 2);
    /// # let _ = query;
    /// ```
    pub fn on_duplicate_key_update(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.node
            .on_duplicate_key
            .get_or_insert_with(|| OnDuplicateKeyNode {
                updates: Vec::new(),
            })
            .updates
            .push(update(column, value));
        self
    }
}

/// An `ON CONFLICT` clause waiting for its action.
#[derive(Debug, Clone, PartialEq)]
#[must_use = "finish with do_nothing or do_update"]
pub struct InsertConflict {
    insert: Insert,
    node: OnConflictNode,
}

impl InsertConflict {
    fn new(
        insert: Insert,
        columns: Option<Vec<ColumnNode>>,
        constraint: Option<IdentifierNode>,
    ) -> Self {
        Self {
            insert,
            node: OnConflictNode {
                columns,
                constraint,
                index_expression: None,
                index_where: None,
                updates: None,
                update_where: None,
                do_nothing: None,
            },
        }
    }

    /// The predicate of a partial index. Repeated calls join with `AND`.
    ///
    /// ```
    /// use uniquery::builder::{Insert, expr::col};
    /// let query = Insert::into("a").columns("id").values(1)
    ///     .on_conflict("id").where_(col("active").eq(true)).do_nothing();
    /// # let _ = query;
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.node.index_where, condition);
        self
    }

    /// `DO NOTHING`.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns("id").values(1).on_conflict("id").do_nothing();
    /// # let _ = query;
    /// ```
    pub fn do_nothing(mut self) -> Insert {
        self.node.do_nothing = Some(true);
        self.finish()
    }

    /// `DO UPDATE SET ...`, filled in by the closure.
    ///
    /// ```
    /// use uniquery::builder::{Insert, expr::col};
    /// let query = Insert::into("a").columns(("id", "n")).values((1, 2))
    ///     .on_conflict("id")
    ///     .do_update(|u| u.set("n", col("excluded.n")));
    /// # let _ = query;
    /// ```
    pub fn do_update(mut self, build: impl FnOnce(ConflictUpdate) -> ConflictUpdate) -> Insert {
        let update = build(ConflictUpdate {
            updates: Vec::new(),
            filter: None,
        });
        self.node.updates = Some(update.updates);
        self.node.update_where = update.filter;
        self.finish()
    }

    fn finish(mut self) -> Insert {
        self.insert.node.on_conflict = Some(self.node);
        self.insert
    }
}

/// The `DO UPDATE` action of a conflict clause.
#[derive(Debug, Clone, PartialEq)]
pub struct ConflictUpdate {
    updates: Vec<ColumnUpdateNode>,
    filter: Option<WhereNode>,
}

impl ConflictUpdate {
    /// `column = value`. Appends.
    ///
    /// ```
    /// use uniquery::builder::Insert;
    /// let query = Insert::into("a").columns("id").values(1)
    ///     .on_conflict("id").do_update(|u| u.set("x", 1).set("y", 2));
    /// # let _ = query;
    /// ```
    pub fn set(mut self, column: impl IntoExpr, value: impl IntoValue) -> Self {
        self.updates.push(update(column, value));
        self
    }

    /// Only updates matching rows. Repeated calls join with `AND`.
    ///
    /// ```
    /// use uniquery::builder::{Insert, expr::col};
    /// let query = Insert::into("a").columns("id").values(1)
    ///     .on_conflict("id").do_update(|u| u.set("x", 1).where_(col("a.x").ne(1)));
    /// # let _ = query;
    /// ```
    pub fn where_(mut self, condition: impl Into<Expr>) -> Self {
        add_where(&mut self.filter, condition);
        self
    }
}

/// The `DEFAULT` keyword in place of one inserted value. SQLite has no such
/// keyword and gets `NULL`.
pub fn default_value() -> Expr {
    Expr::from(OperationNode::from(DefaultInsertValueNode))
}
