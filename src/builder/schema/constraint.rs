use super::shared::ident;
use crate::{
    builder::{
        convert::IntoExprs,
        expr::{Expr, table},
    },
    node::*,
};

fn columns(columns: impl IntoExprs) -> Vec<ColumnNode> {
    columns
        .into_exprs()
        .into_iter()
        .map(Expr::into_column_name)
        .collect()
}

// -------------------- References --------------------

/// The target of a foreign key.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    node: ReferencesNode,
}

impl Reference {
    pub fn to(name: impl AsRef<str>, target: impl IntoExprs) -> Self {
        Self {
            node: ReferencesNode {
                table: table(name),
                columns: columns(target),
                on_delete: None,
                on_update: None,
            },
        }
    }

    pub fn on_delete(mut self, action: OnModifyForeignAction) -> Self {
        self.node.on_delete = Some(action);
        self
    }

    pub fn on_update(mut self, action: OnModifyForeignAction) -> Self {
        self.node.on_update = Some(action);
        self
    }
}

impl From<Reference> for ReferencesNode {
    fn from(reference: Reference) -> Self {
        reference.node
    }
}

// -------------------- Constraints --------------------

/// A table constraint, for `CreateTable` and `AlterTable`.
///
/// ```
/// use uniquery::builder::*;
/// let unique = Constraint::unique(("org_id", "email")).name("users_org_email");
/// let table = CreateTable::new("users").constraint(unique);
/// # let _ = table;
/// ```
///
/// An option that does not apply to the kind of constraint (such as
/// `deferrable` on `CHECK`) makes the query fail to compile.
#[derive(Debug, Clone, PartialEq)]
pub struct Constraint {
    node: ConstraintNode,
}

impl Constraint {
    // ----- Construction

    pub fn primary_key(target: impl IntoExprs) -> Self {
        Self {
            node: ConstraintNode::PrimaryKey(PrimaryKeyConstraintNode {
                columns: columns(target),
                name: None,
                deferrable: None,
                initially_deferred: None,
            }),
        }
    }

    pub fn unique(target: impl IntoExprs) -> Self {
        Self {
            node: ConstraintNode::Unique(UniqueConstraintNode {
                columns: columns(target).into_iter().map(Into::into).collect(),
                name: None,
                nulls_not_distinct: None,
                deferrable: None,
                initially_deferred: None,
            }),
        }
    }

    pub fn check(condition: impl Into<Expr>) -> Self {
        Self {
            node: ConstraintNode::Check(CheckConstraintNode {
                expression: Box::new(condition.into().into()),
                name: None,
            }),
        }
    }

    pub fn foreign_key(source: impl IntoExprs, reference: Reference) -> Self {
        Self {
            node: ConstraintNode::ForeignKey(ForeignKeyConstraintNode {
                columns: columns(source),
                references: reference.into(),
                on_delete: None,
                on_update: None,
                name: None,
                deferrable: None,
                initially_deferred: None,
            }),
        }
    }

    // ----- Options

    pub fn name(mut self, name: impl Into<String>) -> Self {
        *self.name_slot() = Some(ident(name));
        self
    }

    pub fn deferrable(mut self, deferrable: bool) -> Self {
        match &mut self.node {
            ConstraintNode::PrimaryKey(node) => node.deferrable = Some(deferrable),
            ConstraintNode::Unique(node) => node.deferrable = Some(deferrable),
            ConstraintNode::ForeignKey(node) => node.deferrable = Some(deferrable),
            ConstraintNode::Check(_) => self.reject(),
        }
        self
    }

    pub fn initially_deferred(mut self, deferred: bool) -> Self {
        match &mut self.node {
            ConstraintNode::PrimaryKey(node) => node.initially_deferred = Some(deferred),
            ConstraintNode::Unique(node) => node.initially_deferred = Some(deferred),
            ConstraintNode::ForeignKey(node) => node.initially_deferred = Some(deferred),
            ConstraintNode::Check(_) => self.reject(),
        }
        self
    }

    pub fn nulls_not_distinct(mut self) -> Self {
        match &mut self.node {
            ConstraintNode::Unique(node) => node.nulls_not_distinct = Some(true),
            _ => self.reject(),
        }
        self
    }

    // ----- Internal

    fn name_slot(&mut self) -> &mut Option<IdentifierNode> {
        match &mut self.node {
            ConstraintNode::PrimaryKey(node) => &mut node.name,
            ConstraintNode::Unique(node) => &mut node.name,
            ConstraintNode::Check(node) => &mut node.name,
            ConstraintNode::ForeignKey(node) => &mut node.name,
        }
    }

    /// An empty name, which `compile_query` rejects.
    fn reject(&mut self) {
        *self.name_slot() = Some(ident(""));
    }
}

impl From<Constraint> for ConstraintNode {
    fn from(constraint: Constraint) -> Self {
        constraint.node
    }
}
