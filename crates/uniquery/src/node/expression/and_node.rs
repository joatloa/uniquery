//! Mirrors Kysely's `AndNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct AndNode {
    pub left: Box<OperationNode>,
    pub right: Box<OperationNode>,
}

impl From<AndNode> for OperationNode {
    fn from(node: AndNode) -> Self {
        Self::AndNode(node)
    }
}

pub(crate) fn walk_and<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &AndNode,
) -> VisitControl {
    match visitor.visit_and(node) {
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
