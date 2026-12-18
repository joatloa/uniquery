//! Mirrors Kysely's `OrNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OrNode {
    pub left: Box<OperationNode>,
    pub right: Box<OperationNode>,
}

impl From<OrNode> for OperationNode {
    fn from(node: OrNode) -> Self {
        Self::OrNode(node)
    }
}

pub(crate) fn walk_or<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OrNode,
) -> VisitControl {
    match visitor.visit_or(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.left.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.right.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
