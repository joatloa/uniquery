//! Mirrors Kysely's `UnaryOperationNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryOperationNode {
    pub operator: Box<OperationNode>,
    pub operand: Box<OperationNode>,
}

impl From<UnaryOperationNode> for OperationNode {
    fn from(node: UnaryOperationNode) -> Self {
        Self::UnaryOperationNode(node)
    }
}

pub(crate) fn walk_unary_operation<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &UnaryOperationNode,
) -> VisitControl {
    match visitor.visit_unary_operation(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.operator.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.operand.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
