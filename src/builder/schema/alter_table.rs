use super::{column::Column, constraint::Constraint, shared::ident};
use crate::{
    builder::{
        convert::{IntoExpr, IntoExprs, IntoValue},
        expr::{Expr, table},
    },
    node::*,
};

// -------------------- Alter Table --------------------

/// `ALTER TABLE`. Changes are emitted in the order they are added.
///
/// ```
/// use uniquery::builder::*;
/// use uniquery::node::ColumnDataType;
/// let query = AlterTable::new("users")
///     .add_column(Column::new("age", ColumnDataType::Integer).default(0))
///     .alter_column("age", |c| c.set_type(ColumnDataType::BigInt).set_not_null())
///     .drop_constraint(DropConstraint::new("old_fk").if_exists().cascade());
/// # let _ = query;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct AlterTable {
    node: AlterTableNode,
}

fn column(name: impl Into<String>) -> ColumnNode {
    ColumnNode {
        column: ident(name),
    }
}

fn index(name: impl Into<String>, columns: impl IntoExprs, unique: bool) -> AddIndexNode {
    AddIndexNode {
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
    }
}

impl AlterTable {
    // ----- Construction

    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            node: AlterTableNode {
                table: table(name),
                rename_to: None,
                set_schema: None,
                column_alterations: None,
                rename_constraint: None,
            },
        }
    }

    fn push(mut self, alteration: AlterTableColumnAlterationNode) -> Self {
        self.node
            .column_alterations
            .get_or_insert_with(Vec::new)
            .push(alteration);
        self
    }

    // ----- Table

    pub fn rename_to(mut self, name: impl AsRef<str>) -> Self {
        self.node.rename_to = Some(table(name));
        self
    }

    pub fn set_schema(mut self, schema: impl Into<String>) -> Self {
        self.node.set_schema = Some(ident(schema));
        self
    }

    // ----- Columns

    pub fn add_column(self, column: Column) -> Self {
        self.push(AlterTableColumnAlterationNode::AddColumn(AddColumnNode {
            column: column.into(),
        }))
    }

    /// `MODIFY COLUMN` (MySQL).
    pub fn modify_column(self, column: Column) -> Self {
        self.push(AlterTableColumnAlterationNode::ModifyColumn(
            ModifyColumnNode {
                column: column.into(),
            },
        ))
    }

    pub fn alter_column(
        self,
        name: impl Into<String>,
        build: impl FnOnce(AlterColumn) -> AlterColumn,
    ) -> Self {
        let alter = build(AlterColumn {
            node: AlterColumnNode {
                column: column(name),
                data_type: None,
                data_type_expression: None,
                set_default: None,
                drop_default: false,
                set_not_null: false,
                drop_not_null: false,
            },
        });
        self.push(AlterTableColumnAlterationNode::AlterColumn(alter.node))
    }

    fn drop_column_with(self, name: impl Into<String>, if_exists: Option<bool>) -> Self {
        self.push(AlterTableColumnAlterationNode::DropColumn(DropColumnNode {
            column: column(name),
            if_exists,
        }))
    }

    pub fn drop_column(self, name: impl Into<String>) -> Self {
        self.drop_column_with(name, None)
    }

    pub fn drop_column_if_exists(self, name: impl Into<String>) -> Self {
        self.drop_column_with(name, Some(true))
    }

    pub fn rename_column(self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.push(AlterTableColumnAlterationNode::RenameColumn(
            RenameColumnNode {
                column: column(from),
                rename_to: column(to),
            },
        ))
    }

    // ----- Constraints

    pub fn add_constraint(self, constraint: Constraint) -> Self {
        self.push(AlterTableColumnAlterationNode::AddConstraint(
            AddConstraintNode {
                constraint: constraint.into(),
            },
        ))
    }

    pub fn drop_constraint(self, constraint: impl Into<DropConstraint>) -> Self {
        self.push(AlterTableColumnAlterationNode::DropConstraint(
            constraint.into().node,
        ))
    }

    pub fn rename_constraint(mut self, from: impl Into<String>, to: impl Into<String>) -> Self {
        self.node.rename_constraint = Some(RenameConstraintNode {
            old_name: ident(from),
            new_name: ident(to),
        });
        self
    }

    // ----- Indexes

    /// `ADD INDEX` (MySQL).
    pub fn add_index(self, name: impl Into<String>, columns: impl IntoExprs) -> Self {
        self.push(AlterTableColumnAlterationNode::AddIndex(index(
            name, columns, false,
        )))
    }

    /// `ADD UNIQUE INDEX` (MySQL).
    pub fn add_unique_index(self, name: impl Into<String>, columns: impl IntoExprs) -> Self {
        self.push(AlterTableColumnAlterationNode::AddIndex(index(
            name, columns, true,
        )))
    }

    /// `DROP INDEX` (MySQL).
    pub fn drop_index(self, name: impl AsRef<str>) -> Self {
        let node = super::DropIndex::new(name).build();
        self.push(AlterTableColumnAlterationNode::DropIndex(node))
    }

    // ----- Build

    pub fn build(self) -> AlterTableNode {
        self.node
    }
}

impl From<AlterTable> for OperationNode {
    fn from(builder: AlterTable) -> Self {
        builder.node.into()
    }
}

// -------------------- Alter Column --------------------

/// The changes to one column, inside `AlterTable::alter_column`.
#[derive(Debug, Clone, PartialEq)]
pub struct AlterColumn {
    node: AlterColumnNode,
}

impl AlterColumn {
    pub fn set_type(mut self, data_type: ColumnDataType) -> Self {
        self.node.data_type = Some(Box::new(DataTypeNode { data_type }.into()));
        self
    }

    /// `USING expression`, to convert existing values after `set_type`.
    pub fn using(mut self, expression: impl IntoExpr) -> Self {
        let expression: Expr = expression.into_expr();
        self.node.data_type_expression = Some(RawNode {
            sql_fragments: vec![String::new(), String::new()],
            parameters: vec![expression.into()],
        });
        self
    }

    pub fn set_default(mut self, value: impl IntoValue) -> Self {
        self.node.set_default = Some(Box::new(value.into_value().into()));
        self
    }

    pub fn drop_default(mut self) -> Self {
        self.node.drop_default = true;
        self
    }

    pub fn set_not_null(mut self) -> Self {
        self.node.set_not_null = true;
        self
    }

    pub fn drop_not_null(mut self) -> Self {
        self.node.drop_not_null = true;
        self
    }
}

// -------------------- Drop Constraint --------------------

/// A constraint to drop. A plain name converts into one.
#[derive(Debug, Clone, PartialEq)]
pub struct DropConstraint {
    node: DropConstraintNode,
}

impl DropConstraint {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            node: DropConstraintNode {
                constraint_name: ident(name),
                if_exists: None,
                modifier: None,
            },
        }
    }

    pub fn if_exists(mut self) -> Self {
        self.node.if_exists = Some(true);
        self
    }

    pub fn cascade(mut self) -> Self {
        self.node.modifier = Some(DropConstraintModifier::Cascade);
        self
    }

    pub fn restrict(mut self) -> Self {
        self.node.modifier = Some(DropConstraintModifier::Restrict);
        self
    }
}

impl From<&str> for DropConstraint {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

schema_statement!(AlterTable, crate::node::AlterTableNode);
