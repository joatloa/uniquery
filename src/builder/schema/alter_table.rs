use super::shared::ident;
use crate::{
    builder::expr::table,
    node::{
        AddColumnNode, AlterTableColumnAlterationNode, AlterTableNode, ColumnDataType,
        ColumnDefinitionNode, ColumnNode, DataTypeNode, DropColumnNode, OperationNode,
        RenameColumnNode,
    },
};

/// Builds `ALTER TABLE` operations.
#[derive(Debug, Clone, PartialEq)]
pub struct AlterTable {
    node: AlterTableNode,
}

impl AlterTable {
    /// Starts altering a table.
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: AlterTableNode {
                table: table(name),
                rename_to: None,
                set_schema: None,
                column_alterations: None,
                add_constraint: None,
                drop_constraint: None,
                rename_constraint: None,
                add_index: None,
                drop_index: None,
            },
        }
    }

    /// Renames the table.
    pub fn rename_to(mut self, name: impl AsRef<str>) -> Self {
        self.node.rename_to = Some(table(name));
        self
    }

    /// Moves the table to another schema.
    pub fn set_schema(mut self, schema: impl Into<String>) -> Self {
        self.node.set_schema = Some(ident(schema));
        self
    }

    /// Adds a column with a known SQL data type.
    pub fn add_column(mut self, name: impl Into<String>, data_type: ColumnDataType) -> Self {
        let column = ColumnDefinitionNode {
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
        };

        self.node
            .column_alterations
            .get_or_insert_with(Vec::new)
            .push(AlterTableColumnAlterationNode::AddColumn(AddColumnNode {
                column,
            }));

        self
    }

    /// Drops a column.
    pub fn drop_column(mut self, name: impl Into<String>) -> Self {
        self.node
            .column_alterations
            .get_or_insert_with(Vec::new)
            .push(AlterTableColumnAlterationNode::DropColumn(DropColumnNode {
                column: ColumnNode {
                    column: ident(name),
                },
                if_exists: None,
            }));

        self
    }

    /// Renames a column.
    pub fn rename_column(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.node
            .column_alterations
            .get_or_insert_with(Vec::new)
            .push(AlterTableColumnAlterationNode::RenameColumn(
                RenameColumnNode {
                    column: ColumnNode {
                        column: ident(from),
                    },
                    rename_to: ColumnNode { column: ident(to) },
                },
            ));

        self
    }

    /// Returns the finished operation node.
    pub fn build(self) -> AlterTableNode {
        self.node
    }
}

impl From<AlterTable> for OperationNode {
    fn from(builder: AlterTable) -> Self {
        builder.node.into()
    }
}
