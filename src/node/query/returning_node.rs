//! Mirrors Kysely's `ReturningNode`.

use crate::node::{
    OperationNode, SelectionNode,
    visitor::{OperationNodeVisitor, OperationNodeWalk, VisitControl},
};

#[derive(Debug, Clone, PartialEq)]
pub struct ReturningNode {
    pub selections: Vec<SelectionNode>,
}

impl From<ReturningNode> for OperationNode {
    fn from(node: ReturningNode) -> Self {
        Self::ReturningNode(node)
    }
}

impl OperationNodeWalk for ReturningNode {
    fn walk<V: OperationNodeVisitor + ?Sized>(&self, visitor: &mut V) -> VisitControl {
        match visitor.visit_returning(self) {
            VisitControl::Break => return VisitControl::Break,
            VisitControl::SkipChildren => return VisitControl::Continue,
            VisitControl::Continue => {}
        }
        for child in &self.selections {
            if let VisitControl::Break = OperationNodeWalk::walk(child, visitor) {
                return VisitControl::Break;
            }
        }
        VisitControl::Continue
    }
}
