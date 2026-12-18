//! Mirrors Kysely's `ForeignKeyConstraintNode`.

use crate::node::identifier::walk_identifier;
use crate::node::reference::walk_column;
use crate::node::schema::walk_references;
use crate::node::{ColumnNode, IdentifierNode, OnModifyForeignAction, ReferencesNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct ForeignKeyConstraintNode {
    pub columns: Vec<ColumnNode>,
    pub references: ReferencesNode,
    pub on_delete: Option<OnModifyForeignAction>,
    pub on_update: Option<OnModifyForeignAction>,
    pub name: Option<IdentifierNode>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<ForeignKeyConstraintNode> for OperationNode {
    fn from(node: ForeignKeyConstraintNode) -> Self {
        Self::ForeignKeyConstraintNode(node)
    }
}

pub(crate) fn walk_foreign_key_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ForeignKeyConstraintNode,
) -> VisitControl {
    match visitor.visit_foreign_key_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.columns {
        if let VisitControl::Break = walk_column(visitor, child) {
            return VisitControl::Break;
        }
    }
    if let VisitControl::Break = walk_references(visitor, &node.references) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.name
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
