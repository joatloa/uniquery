//! Mirrors Kysely's `LimitNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct LimitNode {
    pub limit: Box<OperationNode>,
}

impl From<LimitNode> for OperationNode {
    fn from(node: LimitNode) -> Self {
        Self::LimitNode(node)
    }
}

pub(crate) fn walk_limit<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &LimitNode,
) -> VisitControl {
    match visitor.visit_limit(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.limit.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
