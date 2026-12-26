//! Mirrors Kysely's `ListNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl, walk_list_at},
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

impl OperationNodeWalk for ListNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_list(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = walk_list_at(visitor, &self.items) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
