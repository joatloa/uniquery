//! Mirrors Kysely's `CastNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct CastNode {
    pub expression: Box<OperationNode>,
    pub data_type: Box<OperationNode>,
}

impl From<CastNode> for OperationNode {
    fn from(node: CastNode) -> Self {
        Self::CastNode(node)
    }
}

pub(crate) fn walk_cast<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &CastNode,
) -> VisitControl {
    match visitor.visit_cast(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.expression.as_ref()) {
        return VisitControl::Break;
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.data_type.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
