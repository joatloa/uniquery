//! Mirrors Kysely's `HavingNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct HavingNode {
    pub having: Box<OperationNode>,
}

impl From<HavingNode> for OperationNode {
    fn from(node: HavingNode) -> Self {
        Self::HavingNode(node)
    }
}

pub(crate) fn walk_having<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &HavingNode,
) -> VisitControl {
    match visitor.visit_having(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.having.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
