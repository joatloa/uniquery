//! Mirrors Kysely's `GroupByItemNode`.

use crate::node::{
    OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupByItemNode {
    pub group_by: Box<OperationNode>,
}

impl From<GroupByItemNode> for OperationNode {
    fn from(node: GroupByItemNode) -> Self {
        Self::GroupByItemNode(node)
    }
}

impl OperationNodeWalk for GroupByItemNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_group_by_item(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        if let VisitControl::Break = OperationNodeWalk::walk(self.group_by.as_ref(), visitor) {
            return VisitControl::Break;
        }
        VisitControl::Continue
    }
}
