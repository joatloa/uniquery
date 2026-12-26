//! Mirrors Kysely's `GroupByNode`.

use crate::node::{
    GroupByItemNode, OperationNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct GroupByNode {
    pub items: Vec<GroupByItemNode>,
}

impl From<GroupByNode> for OperationNode {
    fn from(node: GroupByNode) -> Self {
        Self::GroupByNode(node)
    }
}

impl OperationNodeWalk for GroupByNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_group_by(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.items {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
