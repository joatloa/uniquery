//! Mirrors Kysely's `PrimaryKeyConstraintNode`.

use crate::node::identifier::walk_identifier;
use crate::node::reference::walk_column;
use crate::node::{ColumnNode, IdentifierNode};

use crate::node::OperationNode;

use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct PrimaryKeyConstraintNode {
    pub columns: Vec<ColumnNode>,
    pub name: Option<IdentifierNode>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<PrimaryKeyConstraintNode> for OperationNode {
    fn from(node: PrimaryKeyConstraintNode) -> Self {
        Self::PrimaryKeyConstraintNode(node)
    }
}

pub(crate) fn walk_primary_key_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &PrimaryKeyConstraintNode,
) -> VisitControl {
    match visitor.visit_primary_key_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.columns {
        if let VisitControl::Break = walk_column(visitor, child) {
            return VisitControl::Break;
        }
    }
    if let Some(child) = &node.name
        && let VisitControl::Break = walk_identifier(visitor, child)
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
