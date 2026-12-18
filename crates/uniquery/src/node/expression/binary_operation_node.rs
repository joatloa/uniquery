//! Mirrors Kysely's `BinaryOperationNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryOperationNode {
    pub left_operand: Box<OperationNode>,
    pub operator: Box<OperationNode>,
    pub right_operand: Box<OperationNode>,
}

impl From<BinaryOperationNode> for OperationNode {
    fn from(node: BinaryOperationNode) -> Self {
        Self::BinaryOperationNode(node)
    }
}

pub(crate) fn walk_binary_operation<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &BinaryOperationNode,
) -> VisitControl {
    match visitor.visit_binary_operation(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.left_operand.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.operator.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.right_operand.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
