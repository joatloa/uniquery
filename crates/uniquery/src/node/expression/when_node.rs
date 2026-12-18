//! Mirrors Kysely's `WhenNode`.

use crate::node::OperationNode;
use crate::node::visitor::walk_operation_node_at;
use crate::node::visitor::{OperationNodeVisitor, VisitControl};

#[derive(Debug, Clone, PartialEq)]
pub struct WhenNode {
    pub condition: Box<OperationNode>,
    pub result: Option<Box<OperationNode>>,
}

impl From<WhenNode> for OperationNode {
    fn from(node: WhenNode) -> Self {
        Self::WhenNode(node)
    }
}

pub(crate) fn walk_when<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &WhenNode,
) -> VisitControl {
    match visitor.visit_when(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.condition.as_ref()) {
        return VisitControl::Break;
    }
    if let Some(child) = &node.result
        && let VisitControl::Break = walk_operation_node_at(visitor, child.as_ref())
    {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
