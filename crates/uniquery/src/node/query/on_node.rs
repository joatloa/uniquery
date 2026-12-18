//! Mirrors Kysely's `OnNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct OnNode {
    pub on: Box<OperationNode>,
}

impl From<OnNode> for OperationNode {
    fn from(node: OnNode) -> Self {
        Self::OnNode(node)
    }
}

pub(crate) fn walk_on<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OnNode,
) -> VisitControl {
    match visitor.visit_on(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.on.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
