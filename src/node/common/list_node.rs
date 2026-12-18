//! Mirrors Kysely's `ListNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, VisitControl, walk_list_at},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ListNode {
    pub items: Vec<OperationNode>,
}

impl From<ListNode> for OperationNode {
    fn from(node: ListNode) -> Self {
        Self::ListNode(node)
    }
}

pub(crate) fn walk_list<V: OperationNodeVisitor + ?Sized>(
    visitor: &mut V,
    node: &ListNode,
) -> VisitControl {
    match visitor.visit_list(node) {
        VisitControl::Break => return VisitControl::Break,
        VisitControl::SkipChildren => return VisitControl::Continue,
        VisitControl::Continue => {}
    }
    if let VisitControl::Break = walk_list_at(visitor, &node.items) {
        return VisitControl::Break;
    }
    VisitControl::Continue
}
