use super::shared::ident;
use crate::{
    builder::expr::table,
    node::{
        ColumnDataType, ColumnDefinitionNode, ColumnNode, CreateTableNode, DataTypeNode,
        OnCommitAction, OperationNode,
    },
};

#[derive(Debug, Clone, PartialEq)]
pub struct CreateTable {
    node: CreateTableNode,
}

impl CreateTable {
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

    /// Adds a column with a known SQL data type.
    pub fn add_column(mut self, name: impl Into<String>, data_type: ColumnDataType) -> Self {
        self.node.columns.push(ColumnDefinitionNode {
            column: ColumnNode {
                column: ident(name),
            },
            data_type: Box::new(DataTypeNode { data_type }.into()),
            references: None,
            primary_key: None,
            auto_increment: None,
            unique: None,
            not_null: None,
            default_to: None,
            check: None,
            generated: None,
            unsigned: None,
            front_modifiers: None,
            end_modifiers: None,
            nulls_not_distinct: None,
            identity: None,
            if_not_exists: None,
        });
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

    /// Returns the finished operation node.
    pub fn build(self) -> CreateTableNode {
        self.node
    }
}

impl From<CreateTable> for OperationNode {
    fn from(builder: CreateTable) -> Self {
        builder.node.into()
    }
}
