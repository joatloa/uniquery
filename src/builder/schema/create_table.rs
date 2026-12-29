use super::{column::Column, constraint::Constraint, shared::ident};
use crate::{
    builder::{convert::IntoExprs, expr::table, query::Select},
    node::{AddIndexNode, CreateTableNode, OnCommitAction, OperationNode, RawNode},
};

fn raw(sql: impl Into<String>) -> OperationNode {
    RawNode {
        sql_fragments: vec![sql.into()],
        parameters: Vec::new(),
    }
    .into()
}

// -------------------- Create Table --------------------

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTable {
    node: CreateTableNode,
}

impl CreateTable {
    // ----- Construction

    /// Starts creating a table.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: CreateTableNode {
                table: table(name),
                columns: Vec::new(),
                constraints: None,
                indexes: None,
                temporary: None,
                if_not_exists: None,
                on_commit: None,
                front_modifiers: None,
                end_modifiers: None,
                select_query: None,
            },
        }
    }

    // ----- Definitions

    pub fn column(mut self, column: Column) -> Self {
        self.node.columns.push(column.into());
        self
    }

    /// A table constraint: composite keys, checks, foreign keys.
    pub fn constraint(mut self, constraint: Constraint) -> Self {
        self.node
            .constraints
            .get_or_insert_with(Vec::new)
            .push(constraint.into());
        self
    }

    fn push_index(
        mut self,
        name: impl Into<String>,
        columns: impl IntoExprs,
        unique: bool,
    ) -> Self {
        self.node
            .indexes
            .get_or_insert_with(Vec::new)
            .push(AddIndexNode {
                name: ident(name),
                columns: Some(
                    columns
                        .into_exprs()
                        .into_iter()
                        .map(|expr| expr.into_column_name().into())
                        .collect(),
                ),
                unique: unique.then_some(true),
                using: None,
                if_not_exists: None,
            });
        self
    }

    /// An inline `INDEX` (MySQL).
    pub fn index(self, name: impl Into<String>, columns: impl IntoExprs) -> Self {
        self.push_index(name, columns, false)
    }

    /// An inline `UNIQUE INDEX` (MySQL).
    pub fn unique_index(self, name: impl Into<String>, columns: impl IntoExprs) -> Self {
        self.push_index(name, columns, true)
    }

    // ----- Table Options

    /// `CREATE TABLE ... AS SELECT`.
    pub fn as_select(mut self, query: Select) -> Self {
        self.node.select_query = Some(Box::new(query.into()));
        self
    }

    /// Raw SQL before `TABLE`, e.g. `UNLOGGED`. Never pass user input.
    pub fn front_modifier(mut self, sql: impl Into<String>) -> Self {
        self.node
            .front_modifiers
            .get_or_insert_with(Vec::new)
            .push(raw(sql));
        self
    }

    /// Raw SQL at the end, e.g. `WITHOUT ROWID`. Never pass user input.
    pub fn modifier(mut self, sql: impl Into<String>) -> Self {
        self.node
            .end_modifiers
            .get_or_insert_with(Vec::new)
            .push(raw(sql));
        self
    }

    /// Marks the table temporary.
    pub fn temporary(mut self) -> Self {
        self.node.temporary = Some(true);
        self
    }

    /// Adds `IF NOT EXISTS`.
    pub fn if_not_exists(mut self) -> Self {
        self.node.if_not_exists = Some(true);
        self
    }

    /// Sets the temporary table commit behavior.
    pub fn on_commit(mut self, action: OnCommitAction) -> Self {
        self.node.on_commit = Some(action);
        self
    }

    // ----- Build

    /// Returns the finished operation node.
    pub fn build(self) -> CreateTableNode {
        self.node
    }
}

// -------------------- Conversions --------------------

impl From<CreateTable> for OperationNode {
    fn from(builder: CreateTable) -> Self {
        builder.node.into()
    }
}

schema_statement!(CreateTable, crate::node::CreateTableNode);
