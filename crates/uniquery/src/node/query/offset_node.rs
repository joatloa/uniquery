//! Mirrors Kysely's `OffsetNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_operation_node_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct OffsetNode {
    pub offset: Box<OperationNode>,
}

impl From<OffsetNode> for OperationNode {
    fn from(node: OffsetNode) -> Self {
        Self::OffsetNode(node)
    }
}

pub(crate) fn walk_offset<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &OffsetNode,
) -> VisitControl {
    match visitor.visit_offset(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_operation_node_at(visitor, node.offset.as_ref()) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
