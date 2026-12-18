//! Mirrors Kysely's `UniqueConstraintNode`.

use crate::node::IdentifierNode;
use crate::node::OperationNode;
use crate::node::identifier::walk_identifier;

use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct UniqueConstraintNode {
    pub columns: Vec<OperationNode>,
    pub name: Option<IdentifierNode>,
    pub nulls_not_distinct: Option<bool>,
    pub deferrable: Option<bool>,
    pub initially_deferred: Option<bool>,
}

impl From<UniqueConstraintNode> for OperationNode {
    fn from(node: UniqueConstraintNode) -> Self {
        Self::UniqueConstraintNode(node)
    }
}

pub(crate) fn walk_unique_constraint<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &UniqueConstraintNode,
) -> VisitControl {
    match visitor.visit_unique_constraint(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    for child in &node.columns {
        if let VisitControl::Break = walk_operation_node_at(visitor, child) {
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
